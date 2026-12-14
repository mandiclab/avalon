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

/// More about a game, for the lower part of its page.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameDetails {
    /// What the game is, in plain text (paragraphs split by blank lines).
    pub description: Option<String>,
    pub developers: Vec<String>,
    pub publishers: Vec<String>,
    pub franchise: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Game {
    pub id: GameId,
    pub title: String,
    pub artwork: Artwork,
    /// Unix timestamp (seconds) of the last session, if known.
    pub last_played: Option<u64>,
    /// Minutes played in total, if known.
    pub playtime: Option<u64>,
    /// Achievements unlocked out of all, for games that have them, if known.
    pub achievements: Option<Achievements>,
    /// Other games whose stats were merged into this one (the same game bought
    /// again, e.g. a remaster): its hours include theirs and its achievements
    /// are the furthest along of them all.
    #[serde(default)]
    pub merged: Vec<GameId>,
    /// Ready to play. Owned games that are not installed are still listed, so
    /// they can be installed from the launcher.
    pub installed: bool,
}

/// A game that is being downloaded (installed or updated) right now.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Download {
    pub id: GameId,
    /// How much is done, from 0 to 1.
    pub progress: f32,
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
}
