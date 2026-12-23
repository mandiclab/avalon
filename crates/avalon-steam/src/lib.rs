//! Steam as an Avalon [`GameSource`].
//!
//! Everything is read straight from the local Steam installation, no sign-in,
//! network or API key needed:
//! - library folders from `steamapps/libraryfolders.vdf`
//! - installed games from each folder's `appmanifest_<appid>.acf`
//! - owned games: the client keeps a `appcache/librarycache/<appid>` folder for
//!   every app in the library, named and typed by the app database there (appinfo.rs)
//! - artwork from that same cache
//! - the signed-in account (name, picture) and its collections, as shelves
//!
//! Games run through the Steam client (`steam://rungameid/`), so the overlay,
//! cloud saves, achievements and Steam Input keep working; games that are not
//! installed open Steam's install dialog (`steam://install/`).
//!
//! A game's page also shows what Steam tells everyone, without a key: how rare
//! each achievement is, the store page and the latest patch notes; the feed, the
//! player's wishlist with its prices. These are kept on disk; offline and never
//! read, avalon simply goes without.

mod account;
mod achievement_list;
mod achievements;
mod alone;
mod appinfo;
mod artwork;
mod binvdf;
mod cache;
mod collections;
mod details;
mod kept;
mod locate;
mod manifest;
mod manual;
mod playtime;
mod rarity;
mod screenshots;
mod store;
mod text;
mod vdf;
mod wishlist;

use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
    sync::Arc,
};

use appinfo::{AppInfo, Apps};
use avalon_core::{
    Achievement, Achievements, Download, Error, Game, GameDetails, GameId, GameSource, Manage,
    PatchNotes, Pictures, Profile, Result, Shelf, Storage, StorePage, Wishlist,
};
use cache::Cache;
use kept::Kept;
use manifest::Manifest;
use playtime::Played;

const SOURCE_NAME: &str = "steam";

pub struct SteamSource {
    root: PathBuf,
    /// What was read from Steam's public pages.
    cache: Cache,
    /// What was made of the files the library is read from.
    read: Read,
}

#[derive(Default)]
struct Read {
    apps: Kept<Arc<Apps>>,
    manifests: Kept<Manifest>,
    playtime: Kept<Arc<[(u32, Played)]>>,
    achievements: Kept<Option<Achievements>>,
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
            cache: Cache::default(),
            read: Read::default(),
        }
    }

    /// Keeps what is read from Steam's public pages in `dir`.
    pub fn with_cache(mut self, dir: impl Into<PathBuf>) -> Self {
        self.cache = Cache::at(dir.into());
        self
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    /// The signed-in account's 64-bit Steam id, if there is an account.
    fn steam_id(&self) -> Option<u64> {
        account::Account::current(&self.root).map(|account| account.steam_id())
    }

    /// The signed-in account's custom artwork folder, if there is an account.
    fn grid_dir(&self) -> Option<PathBuf> {
        account::Account::current(&self.root)
            .map(|account| account.userdata(&self.root).join("config").join("grid"))
    }

    /// Has the Steam client open `steam://<action>/<appid>`.
    fn open(&self, action: &str, id: &GameId) -> Result<()> {
        let app_id = app_id(id)?;
        self.open_page(&format!("steam://{action}/{app_id}"), id)
    }

    /// Has the Steam client open one of its own pages, for the sake of a game.
    fn open_page(&self, page: &str, id: &GameId) -> Result<()> {
        open::that_detached(page).map_err(|e| Error::Launch {
            id: id.to_string(),
            message: e.to_string(),
        })
    }

    fn is_installed(&self, app_id: u32) -> Result<bool> {
        let manifest = format!("appmanifest_{app_id}.acf");
        Ok(manifest::library_folders(&self.root)?
            .iter()
            .any(|folder| folder.join(&manifest).is_file()))
    }
}

/// The Steam app a game id names.
fn app_id(id: &GameId) -> Result<u32> {
    id.key()
        .parse()
        .map_err(|_| Error::InvalidGameId(id.to_string()))
}

/// Steam keeps some games twice under one name (GTA III is both 12100 and
/// 12230) and caches art for both, though only one is the game you have. A copy
/// that is not installed and was never played goes when another of the same name
/// is or was; with nothing to tell them apart, all stay.
fn without_twins(games: Vec<Game>) -> Vec<Game> {
    let used =
        |game: &Game| game.installed || game.playtime.is_some() || game.last_played.is_some();
    let names: HashSet<String> = games
        .iter()
        .filter(|game| used(game))
        .map(|game| game.title.to_lowercase())
        .collect();
    games
        .into_iter()
        .filter(|game| used(game) || !names.contains(&game.title.to_lowercase()))
        .collect()
}

impl GameSource for SteamSource {
    fn name(&self) -> &'static str {
        SOURCE_NAME
    }

    fn games(&self) -> Result<Vec<Game>> {
        let cached = artwork::Cached::list(&self.root);
        let custom = self.grid_dir().map(artwork::Custom::list);
        let playtime = playtime::read(&self.root, &self.read.playtime);
        let achievements = achievements::read(&self.root, &self.read.achievements);
        let art = |app_id| {
            let mut artwork = cached.find(app_id);
            if let Some(custom) = &custom {
                custom.dress(&mut artwork, app_id);
            }
            artwork
        };
        let game = |app_id: u32, title: String, last_played: Option<u64>, installed| Game {
            id: GameId::new(SOURCE_NAME, &app_id.to_string()),
            title,
            artwork: art(app_id),
            // The account's own record covers games that are not installed (any more).
            last_played: last_played.max(playtime.get(&app_id).and_then(|played| played.last)),
            playtime: playtime.get(&app_id).map(|played| played.minutes),
            recent: playtime.get(&app_id).map(|played| played.recent),
            achievements: achievements.get(&app_id).copied(),
            merged: Vec::new(),
            versions: Vec::new(),
            plays: None,
            installed,
        };

        // Without a readable app database, only installed apps can be named and
        // the built-in tool list is the only filter.
        let apps = appinfo::read(&self.root.join("appcache"), &self.read.apps);
        let is_game = |app_id: u32| apps.get(&app_id).is_none_or(AppInfo::is_game);

        let mut games: HashMap<u32, Game> = manifest::library_folders(&self.root)?
            .iter()
            .flat_map(|folder| manifest::installed_apps(folder, &self.read.manifests))
            .filter(|app| !app.is_tool() && is_game(app.app_id))
            .map(|app| {
                (
                    app.app_id,
                    game(app.app_id, app.name, app.last_played, true),
                )
            })
            .collect();

        for app_id in cached.app_ids() {
            if let Some(info) = apps.get(&app_id).filter(|info| info.is_game()) {
                games
                    .entry(app_id)
                    .or_insert_with(|| game(app_id, info.name.clone(), None, false));
            }
        }
        Ok(without_twins(games.into_values().collect()))
    }

    fn launch(&self, id: &GameId) -> Result<()> {
        let action = if self.is_installed(app_id(id)?)? {
            "rungameid"
        } else {
            "install"
        };
        self.open(action, id)
    }

    fn manage(&self, id: &GameId, action: Manage) -> Result<()> {
        let action = match action {
            Manage::Properties => "gameproperties",
            Manage::Verify => "validate",
            Manage::Uninstall => "uninstall",
            Manage::Downloads => return self.open_page("steam://open/downloads", id),
        };
        self.open(action, id)
    }

    fn running(&self) -> Option<GameId> {
        locate::running_app().map(|app_id| GameId::new(SOURCE_NAME, &app_id.to_string()))
    }

    fn may_pause(&self, id: &GameId) -> bool {
        let Ok(app_id) = app_id(id) else { return false };
        let apps = appinfo::read(&self.root.join("appcache"), &self.read.apps);
        apps.get(&app_id).is_some_and(|info| info.alone)
            && manifest::folder_of(&self.root, app_id)
                .is_some_and(|folder| !alone::is_guarded(&folder))
    }

    fn downloads(&self) -> Vec<Download> {
        let Ok(folders) = manifest::library_folders(&self.root) else {
            return Vec::new();
        };
        folders
            .iter()
            .flat_map(|folder| manifest::downloads(folder, &self.read.manifests))
            .map(|one| Download {
                id: GameId::new(SOURCE_NAME, &one.app_id.to_string()),
                phase: one.phase,
                progress: one.progress,
                downloaded: one.downloaded,
                size: one.size,
            })
            .collect()
    }

    fn storage(&self) -> Vec<Storage> {
        let folders = manifest::library_folders(&self.root).unwrap_or_default();
        folders
            .into_iter()
            .map(|folder| Storage {
                games: manifest::stored(&folder, &self.read.manifests)
                    .into_iter()
                    .map(|(app_id, size)| (GameId::new(SOURCE_NAME, &app_id.to_string()), size))
                    .collect(),
                folder,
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
        .chain(
            account::Account::current(&self.root)
                .map(|account| screenshots::dir(&account.userdata(&self.root))),
        )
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
        Some(details::read(
            &self.root,
            &account.userdata(&self.root),
            app_id,
        ))
    }

    fn pictures(&self) -> Vec<Pictures> {
        account::Account::current(&self.root)
            .map(|account| screenshots::all(&account.userdata(&self.root)))
            .unwrap_or_default()
            .into_iter()
            .map(|(app_id, screenshots)| Pictures {
                game: GameId::new(SOURCE_NAME, &app_id.to_string()),
                screenshots,
            })
            .collect()
    }

    fn store_page(&self, id: &GameId) -> Option<StorePage> {
        store::page(&self.cache, app_id(id).ok()?)
    }

    fn patch_notes(&self, id: &GameId) -> Option<PatchNotes> {
        store::patch_notes(&self.cache, app_id(id).ok()?)
    }

    fn manual(&self, id: &GameId) -> Option<String> {
        manual::address(&self.cache, app_id(id).ok()?)
    }

    fn achievement_list(&self, id: &GameId) -> Option<Vec<Achievement>> {
        let app_id: u32 = id.key().parse().ok()?;
        let account = account::Account::current(&self.root)?;
        achievement_list::read(
            &self.root,
            account.account_id(),
            app_id,
            &rarity::of(&self.cache, app_id),
        )
    }

    fn known_achievements(&self, id: &GameId) -> Option<Vec<Achievement>> {
        let app_id: u32 = id.key().parse().ok()?;
        let account = account::Account::current(&self.root)?;
        achievement_list::read(
            &self.root,
            account.account_id(),
            app_id,
            &rarity::known(&self.cache, app_id),
        )
    }

    fn wishlist(&self) -> Option<Wishlist> {
        wishlist::read(&self.cache, self.steam_id()?)
    }
}

#[cfg(test)]
mod tests {
    use std::fs;

    use avalon_core::Phase;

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
        fs::write(main.join("appmanifest_40.acf"), manifest(40, "New", 6, 0)).unwrap();
        fs::write(
            main.join("appmanifest_50.acf"),
            bytes(50, 1026, [300, 300, 100, 50]),
        )
        .unwrap();

        let mut downloads = SteamSource::at(&root).downloads();
        downloads.sort_by(|a, b| a.id.cmp(&b.id));
        let download = |app_id: &str, phase, progress, downloaded, size| Download {
            id: GameId::new(SOURCE_NAME, app_id),
            phase,
            progress,
            downloaded,
            size,
        };
        assert_eq!(
            downloads,
            [
                download("10", Phase::Downloading, 0.5, 150, 300),
                download("40", Phase::Waiting, 0.0, 0, 0),
                download("50", Phase::Installing, 0.875, 300, 300),
            ]
        );

        fs::remove_dir_all(root).unwrap();
    }
}
