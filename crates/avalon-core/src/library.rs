use std::{collections::HashMap, fs, path::PathBuf};

use serde::{Deserialize, Serialize};

use crate::{Error, Game, GameId, Result};

/// The games the user chose to show on the home screen, persisted as JSON.
pub struct Library {
    path: PathBuf,
    games: Vec<GameId>,
}

/// On-disk format. `version` leaves room for future migrations.
#[derive(Serialize, Deserialize)]
struct LibraryFile {
    version: u32,
    games: Vec<GameId>,
}

const FORMAT_VERSION: u32 = 1;

impl Library {
    /// Loads the library from `path`, or starts empty if the file does not exist yet.
    pub fn load(path: impl Into<PathBuf>) -> Result<Self> {
        let path = path.into();
        let games = match fs::read_to_string(&path) {
            Ok(text) => {
                let file: LibraryFile =
                    serde_json::from_str(&text).map_err(|e| Error::parse(&path, e))?;
                file.games
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(e) => return Err(Error::io(&path, e)),
        };
        Ok(Self { path, games })
    }

    pub fn contains(&self, id: &GameId) -> bool {
        self.games.contains(id)
    }

    pub fn add(&mut self, id: GameId) -> Result<()> {
        if !self.contains(&id) {
            self.games.push(id);
            self.save()?;
        }
        Ok(())
    }

    pub fn remove(&mut self, id: &GameId) -> Result<()> {
        let before = self.games.len();
        self.games.retain(|existing| existing != id);
        if self.games.len() != before {
            self.save()?;
        }
        Ok(())
    }

    /// Puts the library in the order of `ids`, the order the user arranged on the
    /// home screen. Ids not in the library are ignored; library games missing
    /// from `ids` (e.g. no source reports them right now) keep their place at the end.
    pub fn reorder(&mut self, ids: &[GameId]) -> Result<()> {
        let mut ordered: Vec<GameId> = Vec::with_capacity(self.games.len());
        for id in ids {
            if self.contains(id) && !ordered.contains(id) {
                ordered.push(id.clone());
            }
        }
        for id in &self.games {
            if !ordered.contains(id) {
                ordered.push(id.clone());
            }
        }
        if ordered != self.games {
            self.games = ordered;
            self.save()?;
        }
        Ok(())
    }

    /// The library's games out of `available` (what the sources report), in the
    /// user's order; new games go last. Ids no source reports any more stay in
    /// the file and reappear in place if the game comes back.
    pub fn resolve(&self, available: Vec<Game>) -> Vec<Game> {
        let mut by_id: HashMap<GameId, Game> = available
            .into_iter()
            .map(|game| (game.id.clone(), game))
            .collect();
        self.games
            .iter()
            .filter_map(|id| by_id.remove(id))
            .collect()
    }

    /// Writes atomically: a crash mid-write never leaves a corrupt library.
    fn save(&self) -> Result<()> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir).map_err(|e| Error::io(dir, e))?;
        }
        let file = LibraryFile {
            version: FORMAT_VERSION,
            games: self.games.clone(),
        };
        let json = serde_json::to_string_pretty(&file).expect("library is always serializable");
        let tmp = self.path.with_extension("json.tmp");
        fs::write(&tmp, json).map_err(|e| Error::io(&tmp, e))?;
        fs::rename(&tmp, &self.path).map_err(|e| Error::io(&self.path, e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Artwork;

    fn game(key: &str, title: &str, last_played: Option<u64>) -> Game {
        Game {
            id: GameId::new("test", key),
            title: title.into(),
            artwork: Artwork::default(),
            last_played,
            playtime: None,
            installed: true,
        }
    }

    #[test]
    fn persists_and_resolves() {
        let dir = std::env::temp_dir().join(format!("avalon-library-{}", std::process::id()));
        let path = dir.join("library.json");

        let mut library = Library::load(&path).unwrap();
        library.add(GameId::new("test", "1")).unwrap();
        library.add(GameId::new("test", "2")).unwrap();
        library.add(GameId::new("test", "2")).unwrap();

        let available = || {
            vec![
                game("1", "First", Some(10)),
                game("2", "Second", Some(20)),
                game("3", "Not added", Some(30)),
            ]
        };
        let titles = |library: &Library| -> Vec<String> {
            library
                .resolve(available())
                .into_iter()
                .map(|g| g.title)
                .collect()
        };

        let mut library = Library::load(&path).unwrap();
        assert_eq!(titles(&library), ["First", "Second"]);

        library
            .reorder(&[GameId::new("test", "2"), GameId::new("test", "9")])
            .unwrap();
        let library = Library::load(&path).unwrap();
        assert_eq!(titles(&library), ["Second", "First"]);

        fs::remove_dir_all(dir).unwrap();
    }
}
