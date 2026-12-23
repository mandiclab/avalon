//! The user's own art for a game (Change artwork): a picture from this
//! computer for its cover, background or logo. avalon keeps a copy of its own,
//! `artwork/<game>/<kind>-<when>.<ext>` in its data folder; Steam's art is
//! never touched, and is back as soon as the copy is gone.

use std::{
    fs, io,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use avalon_core::{Game, GameId, Image};
use serde::Deserialize;
use tauri::State;

use crate::{
    AppState,
    commands::{CommandError, CommandResult},
};

/// The pictures the interface can show.
const PICTURES: [&str; 4] = ["png", "jpg", "jpeg", "webp"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Cover,
    Hero,
    Logo,
}

impl Kind {
    const ALL: [Self; 3] = [Self::Cover, Self::Hero, Self::Logo];

    fn name(self) -> &'static str {
        match self {
            Self::Cover => "cover",
            Self::Hero => "hero",
            Self::Logo => "logo",
        }
    }
}

pub struct CustomArt {
    dir: PathBuf,
}

impl CustomArt {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Puts the user's art first wherever they chose some.
    pub fn dress(&self, games: &mut [Game]) {
        // Only the games with a folder here have any: a few, out of hundreds.
        let Ok(folders) = fs::read_dir(&self.dir) else {
            return;
        };
        for folder in folders.filter_map(|entry| entry.ok()) {
            let Some(game) = games
                .iter_mut()
                .find(|game| *folder_name(&game.id) == *folder.file_name())
            else {
                continue;
            };
            for kind in Kind::ALL {
                let Some(file) = files(&folder.path(), kind).into_iter().max() else {
                    continue;
                };
                let images = match kind {
                    Kind::Cover => &mut game.artwork.cover,
                    Kind::Hero => &mut game.artwork.hero,
                    Kind::Logo => &mut game.artwork.logo,
                };
                images.insert(0, Image::File(file));
            }
            game.artwork.custom = true;
        }
    }

    /// Makes a copy of `picture` the game's art.
    fn set(&self, id: &GameId, kind: Kind, picture: &Path) -> io::Result<()> {
        let extension = picture
            .extension()
            .and_then(|extension| extension.to_str())
            .unwrap_or("png")
            .to_lowercase();
        self.put(id, kind, &extension, &fs::read(picture)?)
    }

    /// Makes a picture the game's art. Every one has a new name, so the old
    /// picture is never shown from a cache.
    pub fn put(
        &self,
        id: &GameId,
        kind: Kind,
        extension: &str,
        picture: &[u8],
    ) -> io::Result<()> {
        let folder = self.dir.join(folder_name(id));
        fs::create_dir_all(&folder)?;
        let before = files(&folder, kind);
        let when = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |time| time.as_millis());
        fs::write(
            folder.join(format!("{}-{when:015}.{extension}", kind.name())),
            picture,
        )?;
        for old in before {
            let _ = fs::remove_file(old);
        }
        Ok(())
    }

    /// The source's own art again, all of it.
    fn reset(&self, id: &GameId) -> io::Result<()> {
        match fs::remove_dir_all(self.dir.join(folder_name(id))) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
            _ => Ok(()),
        }
    }
}

/// A game's folder: its id, without the colon files cannot have in their name.
pub fn folder_name(id: &GameId) -> String {
    id.as_str()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

/// The pictures of one kind in a game's folder.
fn files(folder: &Path, kind: Kind) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(folder) else {
        return Vec::new();
    };
    let start = format!("{}-", kind.name());
    entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.starts_with(&start))
        })
        .collect()
}

/// Lets the user pick a picture and makes it the game's art. False if they cancel.
#[tauri::command(async)]
pub fn artwork_choose(state: State<'_, AppState>, id: GameId, kind: Kind) -> CommandResult<bool> {
    let title = match kind {
        Kind::Cover => "Choose a cover (2:3)",
        Kind::Hero => "Choose a background",
        Kind::Logo => "Choose a logo (transparent)",
    };
    let Some(picture) = rfd::FileDialog::new()
        .set_title(title)
        .add_filter("Pictures", &PICTURES)
        .pick_file()
    else {
        return Ok(false);
    };
    state
        .art
        .set(&id, kind, &picture)
        .map_err(|e| CommandError::from(format!("could not copy the picture: {e}")))?;
    Ok(true)
}

/// Gives the game its source's own art back.
#[tauri::command(async)]
pub fn artwork_reset(state: State<'_, AppState>, id: GameId) -> CommandResult<()> {
    state
        .art
        .reset(&id)
        .map_err(|e| CommandError::from(format!("could not remove the picture: {e}")))
}

#[cfg(test)]
mod tests {
    use avalon_core::Artwork;

    use super::*;

    fn game(key: &str) -> Game {
        Game {
            id: GameId::new("steam", key),
            title: key.to_owned(),
            artwork: Artwork::default(),
            last_played: None,
            playtime: None,
            recent: None,
            achievements: None,
            merged: Vec::new(),
            versions: Vec::new(),
            plays: None,
            installed: true,
        }
    }

    #[test]
    fn the_newest_picture_comes_first_until_reset() {
        let root = std::env::temp_dir().join(format!("avalon-art-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let picture = root.join("mine.PNG");
        fs::write(&picture, "picture").unwrap();
        let art = CustomArt::new(root.join("artwork"));

        let mut games = [game("10"), game("20")];
        art.dress(&mut games);
        assert!(!games[0].artwork.custom);

        art.set(&games[0].id, Kind::Cover, &picture).unwrap();
        art.dress(&mut games);
        assert!(games[0].artwork.custom);
        assert_eq!(games[0].artwork.cover.len(), 1);
        assert!(games[0].artwork.hero.is_empty());
        assert!(!games[1].artwork.custom);

        art.reset(&games[0].id).unwrap();
        art.reset(&games[0].id).unwrap();
        let mut again = [game("10")];
        art.dress(&mut again);
        assert!(again[0].artwork.cover.is_empty());

        fs::remove_dir_all(root).unwrap();
    }
}
