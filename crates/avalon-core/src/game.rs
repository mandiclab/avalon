use std::{fmt, path::PathBuf};

use serde::{Deserialize, Serialize};

/// Globally unique game identifier in the form `<source>:<key>`, e.g. `steam:730`.
///
/// The source prefix lets the [`Catalog`](crate::Catalog) route a game back to the
/// provider that owns it, so ids from different sources can never collide.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct GameId(String);

impl GameId {
    pub fn new(source: &str, key: &str) -> Self {
        Self(format!("{source}:{key}"))
    }

    /// Name of the source that owns this game.
    pub fn source(&self) -> &str {
        self.parts().0
    }

    /// Source-specific key, e.g. the Steam app id.
    pub fn key(&self) -> &str {
        self.parts().1
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }

    fn parts(&self) -> (&str, &str) {
        self.0.split_once(':').unwrap_or((&self.0, ""))
    }
}

impl fmt::Display for GameId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Where an image can be loaded from.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "lowercase")]
pub enum Image {
    /// A file on the local disk (served to the UI through the asset protocol).
    File(PathBuf),
    /// A remote URL.
    Url(String),
}

/// Each kind of art lists candidate images, best first. The UI shows the first
/// one that loads, so a source can offer a sharp remote image with a local
/// fallback for when it is offline.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Artwork {
    /// Portrait box art (2:3).
    pub cover: Vec<Image>,
    /// Wide background art.
    pub hero: Vec<Image>,
    /// Transparent title logo.
    pub logo: Vec<Image>,
    /// Some of it is the user's own choice, made in avalon.
    #[serde(default)]
    pub custom: bool,
}

/// How far a player is through a game's achievements.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Achievements {
    pub unlocked: u32,
    pub total: u32,
}

/// One achievement of a game, as the player stands with it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Achievement {
    /// The game's own name for it, unique within the game.
    pub id: String,
    pub name: String,
    pub description: String,
    /// Kept secret until unlocked (its description gives the game away).
    pub hidden: bool,
    /// Unix timestamp (seconds) of when it was unlocked; none while locked.
    pub unlocked_at: Option<u64>,
    /// Its picture, and the greyed one shown while it is locked.
    pub icon: Option<Image>,
    pub icon_locked: Option<Image>,
    /// Share of all players who have it, in percent, if known.
    pub rarity: Option<f32>,
}

/// More about a game than its place in the lists needs, for its page: what its
/// source knows without asking the network, so it is there at once.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameDetails {
    /// What the game is, in a few sentences of plain text.
    pub description: Option<String>,
    pub developers: Vec<String>,
    /// Bytes it takes on this computer, if installed.
    pub size: Option<u64>,
    /// Unix timestamp (seconds) of its last update here, if installed.
    pub updated: Option<u64>,
    /// Its saves are kept in the source's cloud.
    pub cloud: bool,
    /// The player's own screenshots, the newest first.
    pub screenshots: Vec<Screenshot>,
}

/// A screenshot the player took.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Screenshot {
    pub image: Image,
    /// The same picture, small.
    pub thumbnail: Image,
    /// When it was taken, in local time (`2026-12-11T19:07:56`), if known.
    pub taken: Option<String>,
}

/// The trophy of a game with every achievement unlocked.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Trophy {
    pub game: GameId,
    /// When the last of them was unlocked, in Unix seconds, if known.
    pub won: Option<u64>,
    /// The name of that last one.
    pub last: Option<String>,
    /// The one the fewest players have, if that was ever heard.
    pub rarest: Option<Rarest>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Rarest {
    pub name: String,
    /// Share of all players who have it, in percent.
    pub percent: f32,
}

impl Trophy {
    /// The trophy these achievements make, if every one of them is unlocked.
    pub fn of(game: GameId, achievements: &[Achievement]) -> Option<Self> {
        let won: Vec<(u64, &Achievement)> = achievements
            .iter()
            .map(|one| Some((one.unlocked_at?, one)))
            .collect::<Option<_>>()?;
        let last = won.iter().max_by_key(|(at, _)| *at)?;
        let rarest = achievements
            .iter()
            .filter_map(|one| Some((one.rarity?, one)))
            .min_by(|(a, _), (b, _)| a.total_cmp(b));
        // Unlocked, but nobody knows when: 0.
        let known = last.0 > 0;
        Some(Self {
            game,
            won: known.then_some(last.0),
            last: known.then(|| last.1.name.clone()),
            rarest: rarest.map(|(percent, one)| Rarest {
                name: one.name.clone(),
                percent,
            }),
        })
    }
}

/// What a game's public store page says about it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct StorePage {
    /// What the game is, in a few sentences of plain text.
    pub description: Option<String>,
    pub developers: Vec<String>,
    /// The day it came out, as the store writes it in English (`24 Mar, 2020`).
    pub released: Option<String>,
    pub genres: Vec<String>,
    /// With an Xbox one, or any that passes for it.
    pub controller: Option<Controller>,
    /// With a PlayStation one as it is, its own buttons on the screen: that of the PS4...
    pub dualshock: Option<Reach>,
    /// ...and that of the PS5.
    pub dualsense: Option<Reach>,
}

/// How far a game can be played with a controller.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Controller {
    Full,
    Partial,
}

/// How a controller a game knows can be connected.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Reach {
    Cable,
    /// By cable too.
    Bluetooth,
}

/// What changed in a game's latest update, as its makers wrote it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PatchNotes {
    pub title: String,
    /// Unix timestamp (seconds) of when they were published.
    pub date: u64,
    /// Plain text, one paragraph or list item a line.
    pub text: String,
}

/// A game on the user's wishlist.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wished {
    pub game: GameId,
    pub title: String,
    pub artwork: Artwork,
    /// Its place on the wishlist, from 1, if the user put it in one.
    pub rank: Option<u32>,
    /// Unix timestamp (seconds) of when it came out, if it has.
    pub released: Option<u64>,
    /// It is not out yet.
    #[serde(default)]
    pub soon: Option<Soon>,
    /// What it costs, if it can be bought.
    pub price: Option<Price>,
    /// It costs nothing.
    #[serde(default)]
    pub free: bool,
    /// The subscription it comes with. One with no price that is neither free,
    /// nor in one, nor still to come is not sold (any more, or where the user lives).
    #[serde(default)]
    pub subscription: Option<String>,
}

/// When a game is to come out, as far as its makers say.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Soon {
    /// Unix timestamp (seconds) of a day in the time they say; None: they do not.
    pub at: Option<u64>,
    pub within: Within,
}

/// How closely a time to come is known.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Within {
    #[default]
    Day,
    Month,
    Quarter,
    Year,
}

/// What a game costs now, where the user lives.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Price {
    /// As the store writes it (`3,49€`), and in hundredths.
    pub now: String,
    pub cents: u64,
    /// What it costs otherwise, and the discount in percent (0: none).
    pub before: String,
    pub percent: u32,
    /// Unix timestamp (seconds) of when the discount ends, if it is known.
    pub ends: Option<u64>,
}

/// The games the user wishes for.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Wishlist {
    /// The country whose prices these are.
    pub country: String,
    /// None on it, or it is private: the two look the same from outside.
    pub games: Vec<Wished>,
}

/// Something about a game that its source does, in its own windows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Manage {
    Properties,
    /// Check its files, and mend them.
    Verify,
    Uninstall,
    /// Everything it is downloading, to be paused or put in another order.
    Downloads,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    pub id: GameId,
    pub title: String,
    /// What its source calls it, where the user gave it a name of their own.
    #[serde(default)]
    pub own_title: Option<String>,
    pub artwork: Artwork,
    /// Unix timestamp (seconds) of the last session, if known.
    pub last_played: Option<u64>,
    /// Minutes played in total, if known.
    pub playtime: Option<u64>,
    /// Minutes played in the last two weeks, if known.
    #[serde(default)]
    pub recent: Option<u64>,
    /// Achievements unlocked out of all, for games that have them, if known.
    pub achievements: Option<Achievements>,
    /// Other games whose stats were merged into this one (the same game bought
    /// again, e.g. a remaster): its hours include theirs and its achievements
    /// are the furthest along of them all.
    #[serde(default)]
    pub merged: Vec<GameId>,
    /// What can be started in its name: the game itself, then those merged
    /// into it. Empty when nothing is.
    #[serde(default)]
    pub versions: Vec<Version>,
    /// The one of `versions` the user chose to play; the game itself when none.
    #[serde(default)]
    pub plays: Option<GameId>,
    /// Ready to play. Owned games that are not installed are still listed, so
    /// they can be installed from the launcher.
    pub installed: bool,
}

impl Game {
    /// What its source calls it, whatever the user named it.
    pub fn source_title(&self) -> &str {
        self.own_title.as_deref().unwrap_or(&self.title)
    }
}

/// A to Z, as every list of games is.
pub(crate) fn sort_by_title(games: &mut [Game]) {
    games.sort_by_cached_key(|game| game.title.to_lowercase());
}

/// One of the copies of a game merged into one (an original, its remaster).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Version {
    pub id: GameId,
    pub title: String,
    pub installed: bool,
}

/// A game that is being downloaded (installed or updated) right now, or waits to be.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Download {
    pub id: GameId,
    pub phase: Phase,
    /// How much of all of it is done, from 0 to 1.
    pub progress: f32,
    /// Bytes that have come, of all that are to come.
    pub downloaded: u64,
    pub size: u64,
}

/// How far a download is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Phase {
    /// It has not begun: others are before it, or its time has not come.
    Waiting,
    Downloading,
    /// All of it is here and is being put in its place.
    Installing,
}

/// A folder games are kept in, and what each takes up there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Storage {
    pub folder: PathBuf,
    /// Bytes, by game; tools of the source among them.
    pub games: Vec<(GameId, u64)>,
}

/// A shelf the user keeps in a source (a Steam collection): a named group of games.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shelf {
    /// Unique across sources, in the form `<source>:<key>`.
    pub id: String,
    pub name: String,
    /// The games on it, in the source's order; may include games the user no
    /// longer owns or that are not games (tools), which the library drops.
    pub games: Vec<GameId>,
}

/// The player signed in to a source.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Profile {
    pub name: String,
    /// Square profile picture.
    pub avatar: Option<Image>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn game_id_round_trips_parts() {
        let id = GameId::new("steam", "730");
        assert_eq!(id.as_str(), "steam:730");
        assert_eq!(id.source(), "steam");
        assert_eq!(id.key(), "730");
    }

    #[test]
    fn a_trophy_takes_every_achievement() {
        let one = |name: &str, unlocked_at, rarity| Achievement {
            id: name.to_owned(),
            name: name.to_owned(),
            description: String::new(),
            hidden: false,
            unlocked_at,
            icon: None,
            icon_locked: None,
            rarity,
        };
        let game = || GameId::new("steam", "10");
        let all = [
            one("a", Some(5), Some(40.0)),
            one("b", Some(9), Some(0.7)),
            one("c", Some(7), None),
        ];
        let trophy = Trophy::of(game(), &all).unwrap();
        assert_eq!((trophy.won, trophy.last.as_deref()), (Some(9), Some("b")));
        assert_eq!(trophy.rarest.unwrap().percent, 0.7);

        assert!(Trophy::of(game(), &[one("a", Some(5), None), one("b", None, None)]).is_none());
        assert!(Trophy::of(game(), &[]).is_none());
        let undated = Trophy::of(game(), &[one("a", Some(0), None)]).unwrap();
        assert_eq!(
            (undated.won, undated.last, undated.rarest),
            (None, None, None)
        );
    }
}
