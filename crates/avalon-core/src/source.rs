use std::path::PathBuf;

use crate::{Achievement, Download, Game, GameDetails, GameId, Profile, Result, Shelf};

/// A provider of games: a store client, an emulator collection, an addon.
///
/// Implementations must be cheap to query repeatedly; the catalog calls
/// [`games`](GameSource::games) whenever the UI asks for it.
pub trait GameSource: Send + Sync {
    /// Short, stable, lowercase name used as the [`GameId`] prefix (e.g. `steam`).
    fn name(&self) -> &'static str;

    /// Every game the user owns in this source, installed or not.
    fn games(&self) -> Result<Vec<Game>>;

    /// Starts the game, or starts installing it if it is not installed.
    /// `id` is guaranteed to belong to this source.
    fn launch(&self, id: &GameId) -> Result<()>;

    /// The game of this source running right now, if any. Polled while a game
    /// starts and runs, so it must be cheap.
    fn running(&self) -> Option<GameId> {
        None
    }

    /// Games being downloaded right now. Polled every few seconds, so it must
    /// only read what it needs.
    fn downloads(&self) -> Vec<Download> {
        Vec::new()
    }

    /// Local directories that contain this source's artwork, which the UI is
    /// allowed to read images from.
    fn artwork_dirs(&self) -> Vec<PathBuf> {
        Vec::new()
    }

    /// The user's own shelves (collections) in this source, if it has any.
    fn shelves(&self) -> Vec<Shelf> {
        Vec::new()
    }

    /// Every achievement of a game of this source, as the player stands with
    /// each, if the source knows them. May be slow (it can ask the network):
    /// only called when a game's page asks for it.
    fn achievement_list(&self, _id: &GameId) -> Option<Vec<Achievement>> {
        None
    }

    /// What the source knows about a game beyond its name (its description, who made it).
    fn details(&self, _id: &GameId) -> Option<GameDetails> {
        None
    }

    /// Who is signed in to this source, if anyone.
    fn profile(&self) -> Option<Profile> {
        None
    }
}
