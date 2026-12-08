use std::path::PathBuf;

use crate::{Game, GameId, Result};

/// A provider of games: a store client, an emulator collection, an addon.
///
/// Implementations must be cheap to query repeatedly; the catalog calls
/// [`installed_games`](GameSource::installed_games) whenever the UI asks for it.
pub trait GameSource: Send + Sync {
    /// Short, stable, lowercase name used as the [`GameId`] prefix (e.g. `steam`).
    fn name(&self) -> &'static str;

    /// All games from this source that are installed and ready to launch.
    fn installed_games(&self) -> Result<Vec<Game>>;

    /// Starts the game. `id` is guaranteed to belong to this source.
    fn launch(&self, id: &GameId) -> Result<()>;

    /// Local directories that contain this source's artwork, which the UI is
    /// allowed to read images from.
    fn artwork_dirs(&self) -> Vec<PathBuf> {
        Vec::new()
    }
}
