//! Steam as an Avalon [`GameSource`].
//!
//! Everything is read straight from the local Steam installation, no sign-in,
//! network or API key needed:
//! - library folders from `steamapps/libraryfolders.vdf`
//! - installed games from each folder's `appmanifest_<appid>.acf`
//! - owned games: the client keeps a `appcache/librarycache/<appid>` folder for
//!   every app in the library, named and typed by `appcache/appinfo.vdf`
//! - artwork from that same cache
//!
//! Games run through the Steam client (`steam://rungameid/`), so the overlay,
//! cloud saves, achievements and Steam Input keep working; games that are not
//! installed open Steam's install dialog (`steam://install/`).

mod appinfo;
mod artwork;
mod locate;
mod manifest;
mod store;
mod vdf;

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

use avalon_core::{Error, Game, GameId, GameSource, Image, Result};
use store::Store;

const SOURCE_NAME: &str = "steam";

pub struct SteamSource {
    root: PathBuf,
    store: Store,
}

impl SteamSource {
    /// Finds the local Steam installation, if there is one.
    pub fn discover() -> Option<Self> {
        locate::steam_root().map(Self::at)
    }

    /// Uses the Steam installation at `root`.
    pub fn at(root: impl Into<PathBuf>) -> Self {
        Self {
            root: root.into(),
            store: Store::new(),
        }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    fn is_installed(&self, app_id: u32) -> Result<bool> {
        let manifest = format!("appmanifest_{app_id}.acf");
        Ok(manifest::library_folders(&self.root)?
            .iter()
            .any(|folder| folder.join(&manifest).is_file()))
    }
}

fn parse_app_id(id: &GameId) -> Result<u32> {
    id.key()
        .parse()
        .map_err(|_| Error::InvalidGameId(id.to_string()))
}

/// App ids that have a folder in the library cache.
fn cached_app_ids(cache: &Path) -> Vec<u32> {
    let Ok(entries) = fs::read_dir(cache) else {
        return Vec::new();
    };
    entries
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().to_str()?.parse().ok())
        .collect()
}

impl GameSource for SteamSource {
    fn name(&self) -> &'static str {
        SOURCE_NAME
    }

    fn games(&self) -> Result<Vec<Game>> {
        let cache = artwork::cache_dir(&self.root);
        let game = |app_id: u32, title: String, last_played, installed| Game {
            id: GameId::new(SOURCE_NAME, &app_id.to_string()),
            title,
            artwork: artwork::find(&cache, app_id),
            last_played,
            installed,
        };

        // Without a readable app database, only installed apps can be named and
        // the built-in tool list is the only filter.
        let apps =
            appinfo::read(&self.root.join("appcache").join("appinfo.vdf")).unwrap_or_default();
        let is_game = |app_id: u32| apps.get(&app_id).is_none_or(appinfo::AppInfo::is_game);

        let mut games: HashMap<u32, Game> = manifest::library_folders(&self.root)?
            .iter()
            .flat_map(|folder| manifest::installed_apps(folder))
            .filter(|app| !app.is_tool() && is_game(app.app_id))
            .map(|app| {
                (
                    app.app_id,
                    game(app.app_id, app.name, app.last_played, true),
                )
            })
            .collect();

        for app_id in cached_app_ids(&cache) {
            if let Some(info) = apps.get(&app_id).filter(|info| info.is_game()) {
                games
                    .entry(app_id)
                    .or_insert_with(|| game(app_id, info.name.clone(), None, false));
            }
        }
        Ok(games.into_values().collect())
    }

    fn launch(&self, id: &GameId) -> Result<()> {
        let app_id = parse_app_id(id)?;
        let action = if self.is_installed(app_id)? {
            "rungameid"
        } else {
            "install"
        };
        open::that_detached(format!("steam://{action}/{app_id}")).map_err(|e| Error::Launch {
            id: id.to_string(),
            message: e.to_string(),
        })
    }

    /// Store screenshots, as gameplay backdrops after the hero art.
    fn backgrounds(&self, id: &GameId) -> Result<Vec<Image>> {
        let app_id = parse_app_id(id)?;
        Ok(self
            .store
            .screenshots(app_id)
            .into_iter()
            .map(Image::Url)
            .collect())
    }

    fn artwork_dirs(&self) -> Vec<PathBuf> {
        vec![artwork::cache_dir(&self.root)]
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    fn manifest(app_id: u32, name: &str, flags: u32, last_played: u64) -> String {
        format!(
            "\"AppState\"\n{{\n\t\"appid\"\t\t\"{app_id}\"\n\t\"name\"\t\t\"{name}\"\n\
             \t\"StateFlags\"\t\t\"{flags}\"\n\t\"LastPlayed\"\t\t\"{last_played}\"\n}}\n"
        )
    }

    #[test]
    fn reads_installed_games_from_all_library_folders() {
        let root = std::env::temp_dir().join(format!("avalon-steam-{}", std::process::id()));
        let main = root.join("steamapps");
        let second = root.join("second").join("steamapps");
        fs::create_dir_all(&main).unwrap();
        fs::create_dir_all(&second).unwrap();

        // `{:?}` quotes the path and escapes backslashes, exactly like VDF does.
        let folders = format!(
            "\"libraryfolders\"\n{{\n\t\"0\" {{ \"path\" {:?} }}\n\t\"1\" {{ \"path\" {:?} }}\n}}\n",
            root.to_str().unwrap(),
            root.join("second").to_str().unwrap(),
        );
        fs::write(main.join("libraryfolders.vdf"), folders).unwrap();
        fs::write(
            main.join("appmanifest_10.acf"),
            manifest(10, "Counter-Strike", 4, 100),
        )
        .unwrap();
        fs::write(
            main.join("appmanifest_228980.acf"),
            manifest(228980, "Steamworks Common Redistributables", 4, 0),
        )
        .unwrap();
        fs::write(
            second.join("appmanifest_70.acf"),
            manifest(70, "Half-Life", 4, 0),
        )
        .unwrap();
        fs::write(
            second.join("appmanifest_500.acf"),
            manifest(500, "Left 4 Dead", 1026, 0),
        )
        .unwrap();

        let mut games = SteamSource::at(&root).games().unwrap();
        games.sort_by(|a, b| a.title.cmp(&b.title));

        let summary: Vec<_> = games
            .iter()
            .map(|g| (g.id.as_str(), g.title.as_str(), g.last_played))
            .collect();
        assert_eq!(
            summary,
            [
                ("steam:10", "Counter-Strike", Some(100)),
                ("steam:70", "Half-Life", None)
            ]
        );

        fs::remove_dir_all(root).unwrap();
    }
}
