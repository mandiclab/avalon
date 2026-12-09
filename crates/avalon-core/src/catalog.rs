use std::path::PathBuf;

use crate::{Error, Game, GameId, GameSource, Image, Result};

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

    pub fn backgrounds(&self, id: &GameId) -> Result<Vec<Image>> {
        self.source(id.source())?.backgrounds(id)
    }

    pub fn artwork_dirs(&self) -> Vec<PathBuf> {
        self.sources
            .iter()
            .flat_map(|source| source.artwork_dirs())
            .collect()
    }

    fn source(&self, name: &str) -> Result<&dyn GameSource> {
        self.sources
            .iter()
            .find(|source| source.name() == name)
            .map(Box::as_ref)
            .ok_or_else(|| Error::UnknownSource(name.to_owned()))
    }
}
