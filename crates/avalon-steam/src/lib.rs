//! Steam as an Avalon [`GameSource`].
//!
//! Everything is read straight from the local Steam installation, no sign-in,
//! network or API key needed:
//! - library folders from `steamapps/libraryfolders.vdf`
//! - installed games from each folder's `appmanifest_<appid>.acf`
//! - owned games: the client keeps a `appcache/librarycache/<appid>` folder for
//!   every app in the library, named and typed by `appcache/appinfo.vdf`
//! - artwork from that same cache
//! - the signed-in account (name, picture) and its collections, as shelves
//!
//! Games run through the Steam client (`steam://rungameid/`), so the overlay,
//! cloud saves, achievements and Steam Input keep working; games that are not
//! installed open Steam's install dialog (`steam://install/`).
//!
//! The one thing asked of the network is how rare each achievement is (public
//! numbers, no key); without it a game's page simply shows no rarity.

mod account;
mod achievement_list;
mod achievements;
mod appinfo;
mod artwork;
mod binvdf;
mod collections;
mod details;
pub mod friends;
mod locate;
mod manifest;
mod playtime;
mod rarity;
mod vdf;

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

use avalon_core::{
    Achievement, Download, Error, Game, GameDetails, GameId, GameSource, Profile, Result, Shelf,
};

const SOURCE_NAME: &str = "steam";

pub struct SteamSource {
    root: PathBuf,
}

impl SteamSource {
    /// Finds the local Steam installation, if there is one.
    pub fn discover() -> Option<Self> {
        locate::steam_root().map(Self::at)
    }

    /// Uses the Steam installation at `root`.
    pub fn at(root: impl Into<PathBuf>) -> Self {
        Self { root: root.into() }
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The signed-in account's 64-bit Steam id, if there is an account.
    pub fn steam_id(&self) -> Option<u64> {
        account::Account::current(&self.root).map(|account| account.steam_id())
    }

    /// The signed-in account's custom artwork folder, if there is an account.
    fn grid_dir(&self) -> Option<PathBuf> {
        account::Account::current(&self.root)
            .map(|account| account.userdata(&self.root).join("config").join("grid"))
    }

    fn is_installed(&self, app_id: u32) -> Result<bool> {
        let manifest = format!("appmanifest_{app_id}.acf");
        Ok(manifest::library_folders(&self.root)?
            .iter()
            .any(|folder| folder.join(&manifest).is_file()))
    }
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
        let grid = self.grid_dir();
        let playtime = playtime::read(&self.root);
        let achievements = achievements::read(&self.root);
        let game = |app_id: u32, title: String, last_played, installed| Game {
            id: GameId::new(SOURCE_NAME, &app_id.to_string()),
            title,
            artwork: match &grid {
                Some(grid) => artwork::with_custom(artwork::find(&cache, app_id), grid, app_id),
                None => artwork::find(&cache, app_id),
            },
            last_played,
            playtime: playtime.get(&app_id).copied(),
            achievements: achievements.get(&app_id).copied(),
            merged: Vec::new(),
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
        let app_id: u32 = id
            .key()
            .parse()
            .map_err(|_| Error::InvalidGameId(id.to_string()))?;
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

    fn running(&self) -> Option<GameId> {
        locate::running_app().map(|app_id| GameId::new(SOURCE_NAME, &app_id.to_string()))
    }

    fn downloads(&self) -> Vec<Download> {
        let Ok(folders) = manifest::library_folders(&self.root) else {
            return Vec::new();
        };
        folders
            .iter()
            .flat_map(|folder| manifest::downloads(folder))
            .map(|(app_id, progress)| Download {
                id: GameId::new(SOURCE_NAME, &app_id.to_string()),
                progress,
            })
            .collect()
    }

    fn artwork_dirs(&self) -> Vec<PathBuf> {
        vec![
            artwork::cache_dir(&self.root),
            account::avatar_dir(&self.root),
        ]
        .into_iter()
        .chain(self.grid_dir())
        .collect()
    }

    fn shelves(&self) -> Vec<Shelf> {
        account::Account::current(&self.root)
            .map(|account| collections::read(&account.userdata(&self.root)))
            .unwrap_or_default()
    }

    fn profile(&self) -> Option<Profile> {
        account::Account::current(&self.root).map(|account| account.profile(&self.root))
    }

    fn details(&self, id: &GameId) -> Option<GameDetails> {
        let app_id: u32 = id.key().parse().ok()?;
        let account = account::Account::current(&self.root)?;
        details::read(&account.userdata(&self.root), app_id)
    }

    fn achievement_list(&self, id: &GameId) -> Option<Vec<Achievement>> {
        let app_id: u32 = id.key().parse().ok()?;
        let account = account::Account::current(&self.root)?;
        achievement_list::read(
            &self.root,
            account.account_id(),
            app_id,
            &rarity::of(app_id),
        )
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

    #[test]
    fn reads_download_progress() {
        let root = std::env::temp_dir().join(format!("avalon-steam-dl-{}", std::process::id()));
        let main = root.join("steamapps");
        fs::create_dir_all(&main).unwrap();
        fs::write(
            main.join("libraryfolders.vdf"),
            "\"libraryfolders\"
{
}
",
        )
        .unwrap();
        let bytes =
            |app_id: u32, flags: u32, [to_download, downloaded, to_stage, staged]: [u64; 4]| {
                format!(
                    "\"AppState\"\n{{\n\t\"appid\"\t\t\"{app_id}\"\n\t\"name\"\t\t\"Game\"\n\
                 \t\"StateFlags\"\t\t\"{flags}\"\n\t\"BytesToDownload\"\t\t\"{to_download}\"\n\
                 \t\"BytesDownloaded\"\t\t\"{downloaded}\"\n\t\"BytesToStage\"\t\t\"{to_stage}\"\n\
                 \t\"BytesStaged\"\t\t\"{staged}\"\n}}\n"
                )
            };
        fs::write(
            main.join("appmanifest_10.acf"),
            bytes(10, 1026, [300, 150, 100, 50]),
        )
        .unwrap();
        fs::write(
            main.join("appmanifest_20.acf"),
            bytes(20, 4, [300, 300, 100, 100]),
        )
        .unwrap();
        fs::write(main.join("appmanifest_30.acf"), manifest(30, "Old", 4, 0)).unwrap();

        let downloads = SteamSource::at(&root).downloads();
        assert_eq!(
            downloads,
            [Download {
                id: GameId::new(SOURCE_NAME, "10"),
                progress: 0.5
            }]
        );

        fs::remove_dir_all(root).unwrap();
    }
}
