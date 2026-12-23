use std::path::PathBuf;

use crate::{
    Achievement, Download, Error, Game, GameDetails, GameId, GameSource, Manage, PatchNotes,
    Pictures, Profile, Result, Shelf, Storage, StorePage, Wishlist,
};

/// Every registered [`GameSource`] behind a single interface.
#[derive(Default)]
pub struct Catalog {
    sources: Vec<Box<dyn GameSource>>,
}

impl Catalog {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, source: impl GameSource + 'static) {
        self.sources.push(Box::new(source));
    }

    /// Every owned game from all sources, sorted by title.
    pub fn games(&self) -> Result<Vec<Game>> {
        let mut games = Vec::new();
        for source in &self.sources {
            games.extend(source.games()?);
        }
        games.sort_by_cached_key(|game| game.title.to_lowercase());
        Ok(games)
    }

    pub fn launch(&self, id: &GameId) -> Result<()> {
        self.source(id.source())?.launch(id)
    }

    /// Opens the window of the game's source for `action`.
    pub fn manage(&self, id: &GameId, action: Manage) -> Result<()> {
        self.source(id.source())?.manage(id, action)
    }

    /// The game running right now, from whichever source runs it.
    pub fn running(&self) -> Option<GameId> {
        self.sources.iter().find_map(|source| source.running())
    }

    /// Whether a game may be stopped in its place for a while.
    pub fn may_pause(&self, id: &GameId) -> bool {
        self.source(id.source())
            .is_ok_and(|source| source.may_pause(id))
    }

    /// Games being downloaded right now, from all sources.
    pub fn downloads(&self) -> Vec<Download> {
        self.sources
            .iter()
            .flat_map(|source| source.downloads())
            .collect()
    }

    /// Every folder games are kept in, from all sources.
    pub fn storage(&self) -> Vec<Storage> {
        self.sources
            .iter()
            .flat_map(|source| source.storage())
            .collect()
    }

    pub fn artwork_dirs(&self) -> Vec<PathBuf> {
        self.sources
            .iter()
            .flat_map(|source| source.artwork_dirs())
            .collect()
    }

    /// Every source's shelves, each source's sorted by name.
    pub fn shelves(&self) -> Vec<Shelf> {
        self.sources
            .iter()
            .flat_map(|source| {
                let mut shelves = source.shelves();
                shelves.sort_by_cached_key(|shelf| shelf.name.to_lowercase());
                shelves
            })
            .collect()
    }

    /// Every achievement of a game, from its source (empty if it has none or it is not known).
    pub fn achievement_list(&self, id: &GameId) -> Result<Vec<Achievement>> {
        Ok(self
            .source(id.source())?
            .achievement_list(id)
            .unwrap_or_default())
    }

    /// The same from this computer only: at once, and how rare each is as it was last heard, if it was.
    pub fn known_achievements(&self, id: &GameId) -> Result<Vec<Achievement>> {
        Ok(self
            .source(id.source())?
            .known_achievements(id)
            .unwrap_or_default())
    }

    /// The wishlist of the first source that has one.
    pub fn wishlist(&self) -> Option<Wishlist> {
        self.sources.iter().find_map(|source| source.wishlist())
    }

    /// More about a game, from its source, if it knows any.
    pub fn details(&self, id: &GameId) -> Result<Option<GameDetails>> {
        Ok(self.source(id.source())?.details(id))
    }

    /// The player's own screenshots of every game that has any, from all sources.
    pub fn pictures(&self) -> Vec<Pictures> {
        self.sources
            .iter()
            .flat_map(|source| source.pictures())
            .collect()
    }

    /// What the game's public store page says, if it has one.
    pub fn store_page(&self, id: &GameId) -> Result<Option<StorePage>> {
        Ok(self.source(id.source())?.store_page(id))
    }

    /// What changed in the game's latest update, if its makers wrote it down.
    pub fn patch_notes(&self, id: &GameId) -> Result<Option<PatchNotes>> {
        Ok(self.source(id.source())?.patch_notes(id))
    }

    /// The address of the game's manual, if its source has one.
    pub fn manual(&self, id: &GameId) -> Result<Option<String>> {
        Ok(self.source(id.source())?.manual(id))
    }

    /// The player of the first source that has one signed in.
    pub fn profile(&self) -> Option<Profile> {
        self.sources.iter().find_map(|source| source.profile())
    }

    fn source(&self, name: &str) -> Result<&dyn GameSource> {
        self.sources
            .iter()
            .find(|source| source.name() == name)
            .map(Box::as_ref)
            .ok_or_else(|| Error::UnknownSource(name.to_owned()))
    }
}
