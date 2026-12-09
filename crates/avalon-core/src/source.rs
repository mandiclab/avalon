use std::path::PathBuf;

use crate::{Game, GameId, Image, Result};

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

    /// More wide images for the backdrop, shown in turn after the game's hero
    /// art. May use the network; only asked for the game in focus.
    fn backgrounds(&self, _id: &GameId) -> Result<Vec<Image>> {
        Ok(Vec::new())
    }

    /// Local directories that contain this source's artwork, which the UI is
    /// allowed to read images from.
    fn artwork_dirs(&self) -> Vec<PathBuf> {
        Vec::new()
    }
}
