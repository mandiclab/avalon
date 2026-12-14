//! Every achievement of a game, as the signed-in player stands with it, from
//! the files the Steam client keeps in `appcache/stats`:
//! - `UserGameStatsSchema_<appid>.bin`: the game's achievements (names,
//!   descriptions, pictures), as bits of its stats
//! - `UserGameStats_<account>_<appid>.bin`: the player's stats, the same
//!   bits set for what is unlocked, with the time of each.
//!
//! Read from disk: no sign-in, works offline and with a private profile.
//! How rare each is comes from Steam's public numbers ([`crate::rarity`]).

use std::{collections::HashMap, fs, path::Path};

use avalon_core::{Achievement, Image};

use crate::binvdf::{self, Tree, Value};

/// Where the achievement pictures live, by app id and file name.
const ICONS: &str = "https://shared.steamstatic.com/community_assets/images/apps";

/// The game's achievements in its own order, or none if it has none (or the
/// client has not cached them yet). `rarity` is each one's share of players, by id.
pub fn read(
    root: &Path,
    account: u64,
    app_id: u32,
    rarity: &HashMap<String, f32>,
) -> Option<Vec<Achievement>> {
    let stats = root.join("appcache").join("stats");
    let schema =
        binvdf::parse(&fs::read(stats.join(format!("UserGameStatsSchema_{app_id}.bin"))).ok()?)?;
    // A player who never played it has no stats file: everything is locked.
    let player = fs::read(stats.join(format!("UserGameStats_{account}_{app_id}.bin")))
        .ok()
        .and_then(|bytes| binvdf::parse(&bytes))
        .unwrap_or_default();
    let list = list(&schema, &player, app_id, rarity);
    (!list.is_empty()).then_some(list)
}

fn list(
    schema: &Tree,
    player: &Tree,
    app_id: u32,
    rarity: &HashMap<String, f32>,
) -> Vec<Achievement> {
    let Some(stats) = schema
        .get(&app_id.to_string())
        .and_then(Value::tree)
        .and_then(|game| game.get("stats"))
        .and_then(Value::tree)
    else {
        return Vec::new();
    };
    let cache = player.get("cache").and_then(Value::tree);
    let mut found = Vec::new();
    // Stats in their numeric order, bits too, as the game lists them.
    let mut stat_ids: Vec<(i64, &String)> = stats
        .keys()
        .filter_map(|key| Some((key.parse().ok()?, key)))
        .collect();
    stat_ids.sort();
    for (_, stat_id) in stat_ids {
        let Some(bits) = stats[stat_id]
            .tree()
            .and_then(|stat| stat.get("bits"))
            .and_then(Value::tree)
        else {
            continue;
        };
        let mine = cache
            .and_then(|cache| cache.get(stat_id))
            .and_then(Value::tree);
        let set = mine
            .and_then(|stat| stat.get("data"))
            .and_then(Value::int)
            .unwrap_or(0) as u32;
        let times = mine
            .and_then(|stat| stat.get("AchievementTimes"))
            .and_then(Value::tree);
        let mut bit_ids: Vec<(u32, &String)> = bits
            .keys()
            .filter_map(|key| Some((key.parse().ok()?, key)))
            .collect();
        bit_ids.sort();
        for (bit, key) in bit_ids {
            let Some(entry) = bits[key].tree() else {
                continue;
            };
            let Some(id) = entry.get("name").and_then(Value::text) else {
                continue;
            };
            let display = entry.get("display").and_then(Value::tree);
            let field = |name: &str| display.and_then(|display| display.get(name));
            let unlocked = bit < 32 && set & (1 << bit) != 0;
            let icon = |name: &str| {
                field(name)
                    .and_then(Value::text)
                    .filter(|file| !file.is_empty())
                    .map(|file| Image::Url(format!("{ICONS}/{app_id}/{file}")))
            };
            found.push(Achievement {
                id: id.to_owned(),
                name: english(field("name")).unwrap_or_else(|| id.to_owned()),
                description: english(field("desc")).unwrap_or_default(),
                hidden: field("hidden").and_then(Value::int) == Some(1),
                unlocked_at: unlocked.then(|| {
                    times
                        .and_then(|times| times.get(key))
                        .and_then(Value::int)
                        .filter(|&time| time > 0)
                        .map(|time| time as u64)
                        .unwrap_or(0)
                }),
                icon: icon("icon"),
                icon_locked: icon("icon_gray").or_else(|| icon("icon")),
                rarity: rarity.get(id).copied(),
            });
        }
    }
    found
}

/// A text in English: as given, or among its languages.
fn english(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::Text(text) => Some(text.clone()),
        Value::Tree(languages) => languages
            .get("english")
            .or_else(|| languages.values().find(|value| value.text().is_some()))
            .and_then(Value::text)
            .map(str::to_owned),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(value: &str) -> Value {
        Value::Text(value.to_owned())
    }

    fn tree<const N: usize>(entries: [(&str, Value); N]) -> Value {
        Value::Tree(
            entries
                .into_iter()
                .map(|(key, value)| (key.to_owned(), value))
                .collect(),
        )
    }

    #[test]
    fn joins_the_schema_with_the_players_stats() {
        let schema = match tree([(
            "10",
            tree([(
                "stats",
                tree([(
                    "21",
                    tree([(
                        "bits",
                        tree([
                            (
                                "0",
                                tree([
                                    ("name", text("FIRST")),
                                    (
                                        "display",
                                        tree([
                                            (
                                                "name",
                                                tree([
                                                    ("english", text("First")),
                                                    ("german", text("Erste")),
                                                ]),
                                            ),
                                            ("desc", tree([("english", text("Start"))])),
                                            ("hidden", Value::Int(0)),
                                            ("icon", text("a.jpg")),
                                            ("icon_gray", text("b.jpg")),
                                        ]),
                                    ),
                                ]),
                            ),
                            (
                                "1",
                                tree([
                                    ("name", text("SECRET")),
                                    ("display", tree([("hidden", text("1"))])),
                                ]),
                            ),
                        ]),
                    )]),
                )]),
            )]),
        )]) {
            Value::Tree(tree) => tree,
            _ => unreachable!(),
        };
        let player = match tree([(
            "cache",
            tree([(
                "21",
                tree([
                    ("data", Value::Int(1)),
                    ("AchievementTimes", tree([("0", Value::Int(1700000000))])),
                ]),
            )]),
        )]) {
            Value::Tree(tree) => tree,
            _ => unreachable!(),
        };
        let rarity = HashMap::from([("FIRST".to_owned(), 81.9)]);

        let list = list(&schema, &player, 10, &rarity);
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].name, "First");
        assert_eq!(list[0].description, "Start");
        assert_eq!(list[0].unlocked_at, Some(1700000000));
        assert_eq!(list[0].rarity, Some(81.9));
        assert_eq!(
            list[0].icon_locked,
            Some(Image::Url(format!("{ICONS}/10/b.jpg")))
        );
        assert_eq!(list[1].name, "SECRET");
        assert!(list[1].hidden);
        assert_eq!(list[1].unlocked_at, None);
    }
}
