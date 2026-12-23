use std::path::PathBuf;

use crate::{
    Achievement, Download, Game, GameDetails, GameId, Manage, PatchNotes, Pictures, Profile,
    Result, Shelf, Storage, StorePage, Wishlist,
};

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

    /// Whether nothing is harmed by a game standing still for a while: nobody
    /// plays along over a network, and no anti-cheat watches it. Not, if it
    /// cannot be told.
    fn may_pause(&self, _id: &GameId) -> bool {
        false
    }

    /// Games being downloaded right now, or waiting to be. Polled every few seconds, so it must
    /// only read what it needs.
    fn downloads(&self) -> Vec<Download> {
        Vec::new()
    }

    /// The folders this source keeps games in, and what each game takes up.
    fn storage(&self) -> Vec<Storage> {
        Vec::new()
    }

    /// Opens the source's own window for something about a game
    /// (its properties, checking its files, uninstalling it, its download).
    fn manage(&self, id: &GameId, action: Manage) -> Result<()>;

    /// Local directories that contain this source's artwork and the player's
    /// screenshots, which the UI is allowed to read images from.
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

    /// The same without asking the network: how rare each is only if it was asked before.
    fn known_achievements(&self, id: &GameId) -> Option<Vec<Achievement>> {
        self.achievement_list(id)
    }

    /// The user's wishlist with today's prices. May be slow (it can ask the
    /// network); none when it cannot be read.
    fn wishlist(&self) -> Option<Wishlist> {
        None
    }

    /// What the source knows about a game for its page, without the network.
    fn details(&self, _id: &GameId) -> Option<GameDetails> {
        None
    }

    /// The player's own screenshots of every game that has any.
    fn pictures(&self) -> Vec<Pictures> {
        Vec::new()
    }

    /// What the game's public store page says. May be slow (it can ask the network).
    fn store_page(&self, _id: &GameId) -> Option<StorePage> {
        None
    }

    /// What changed in the game's latest update. May be slow (it can ask the network).
    fn patch_notes(&self, _id: &GameId) -> Option<PatchNotes> {
        None
    }

    /// The address of the game's manual (a PDF or a picture), open to everyone.
    /// May be slow (it can ask the network).
    fn manual(&self, _id: &GameId) -> Option<String> {
        None
    }

    /// Who is signed in to this source, if anyone.
    fn profile(&self) -> Option<Profile> {
        None
    }
}
