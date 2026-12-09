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
    /// Ready to play. Owned games that are not installed are still listed, so
    /// they can be installed from the launcher.
    pub installed: bool,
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
