//! Time played per game, from each account's
//! `userdata/<account>/config/localconfig.vdf`
//! (`UserLocalConfigStore > Software > Valve > Steam > apps > <appid>`: `Playtime`
//! and `Playtime2wks` in minutes, `LastPlayed`). Read from disk like
//! everything else: no sign-in needed.

use std::{
    collections::HashMap,
    fs,
    path::Path,
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

use keyvalues_parser::{Obj, Value};

use crate::{kept::Kept, vdf};

/// How much and how lately a game was played.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Played {
    /// Minutes in total.
    pub minutes: u64,
    /// Minutes in the last two weeks.
    pub recent: u64,
    /// Unix timestamp (seconds) of the last session, if there was one.
    pub last: Option<u64>,
}

const TWO_WEEKS: u64 = 14 * 24 * 60 * 60;

/// What was played, per app id. With several Steam accounts on the computer an
/// app keeps the account that played it most, so a game is as bright as its
/// most played copy. Unreadable files are skipped: playtime only decorates, it
/// never blocks.
pub fn read(root: &Path, kept: &Kept<Arc<[(u32, Played)]>>) -> HashMap<u32, Played> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs());
    let mut found: HashMap<u32, Played> = HashMap::new();
    let Ok(accounts) = fs::read_dir(root.join("userdata")) else {
        return found;
    };
    for account in accounts.filter_map(|entry| entry.ok()) {
        let path = account.path().join("config").join("localconfig.vdf");
        let apps = kept.get(&path, |path| {
            vdf::with_file(path, |store| Some(app_playtimes(store).into())).ok()
        });
        let Some(apps) = apps else {
            continue;
        };
        for &(app_id, mut played) in apps.iter() {
            // Steam leaves the number standing in a game not opened since.
            if played.last.is_some_and(|last| last + TWO_WEEKS < now) {
                played.recent = 0;
            }
            let best = found.entry(app_id).or_default();
            if played.minutes >= best.minutes {
                *best = played;
            }
        }
    }
    found
}

fn app_playtimes(store: &Obj) -> Vec<(u32, Played)> {
    let apps = ["Software", "Valve", "Steam", "apps"]
        .iter()
        .try_fold(store, |obj, key| child(obj, key));
    let Some(apps) = apps else {
        return Vec::new();
    };
    apps.iter()
        .filter_map(|(key, values)| {
            let app_id = key.parse().ok()?;
            let app = values.first()?.get_obj()?;
            let number = |key| vdf::str(app, key)?.parse::<u64>().ok();
            let played = Played {
                minutes: number("Playtime")?,
                recent: number("Playtime2wks").unwrap_or(0),
                last: number("LastPlayed").filter(|&time| time > 0),
            };
            Some((app_id, played))
        })
        .collect()
}

/// Nested object under `key`; Steam is not consistent about the case of these keys.
fn child<'a>(obj: &'a Obj, key: &str) -> Option<&'a Obj<'a>> {
    obj.iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(key))
        .and_then(|(_, values)| values.first())
        .and_then(Value::get_obj)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_highest_playtime_across_accounts() {
        let root = std::env::temp_dir().join(format!("avalon-playtime-{}", std::process::id()));
        let config = |account: &str, apps: &str| {
            let dir = root.join("userdata").join(account).join("config");
            fs::create_dir_all(&dir).unwrap();
            let text = format!(
                "\"UserLocalConfigStore\"\n{{\n\"software\" {{ \"Valve\" {{ \"Steam\" {{ \"apps\" {{ {apps} }} }} }} }}\n}}\n"
            );
            fs::write(dir.join("localconfig.vdf"), text).unwrap();
        };
        config(
            "1",
            r#""10" { "Playtime" "120" "Playtime2wks" "60" "LastPlayed" "5" } "70" { "LastPlayed" "5" }"#,
        );
        config(
            "2",
            r#""10" { "Playtime" "30" } "80" { "Playtime" "7" "Playtime2wks" "7" "LastPlayed" "99999999999" }"#,
        );

        let played = read(&root, &Kept::default());
        // Not opened for longer than two weeks: what Steam left standing does not count.
        assert_eq!(
            played[&10],
            Played {
                minutes: 120,
                recent: 0,
                last: Some(5)
            }
        );
        assert_eq!(
            played[&80],
            Played {
                minutes: 7,
                recent: 7,
                last: Some(99_999_999_999)
            }
        );
        assert_eq!(played.get(&70), None);

        fs::remove_dir_all(root).unwrap();
    }
}
