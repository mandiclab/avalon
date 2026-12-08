//! Steam as an Avalon [`GameSource`].
//!
//! Everything is read straight from the local Steam installation, no network
//! or API key needed:
//! - library folders from `steamapps/libraryfolders.vdf`
//! - installed games from each folder's `appmanifest_<appid>.acf`
//! - artwork from Steam's own cache in `appcache/librarycache`
//!
//! Games are launched through the Steam client (`steam://rungameid/`), so the
//! overlay, cloud saves, achievements and Steam Input keep working.

mod artwork;
mod locate;
mod manifest;
mod vdf;

use std::path::{Path, PathBuf};

use avalon_core::{Error, Game, GameId, GameSource, Result};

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
}

impl GameSource for SteamSource {
    fn name(&self) -> &'static str {
        SOURCE_NAME
    }

    fn installed_games(&self) -> Result<Vec<Game>> {
        let library_cache = artwork::cache_dir(&self.root);
        let games = manifest::library_folders(&self.root)?
            .iter()
            .flat_map(|folder| manifest::installed_apps(folder))
            .filter(|app| !app.is_tool())
            .map(|app| Game {
                id: GameId::new(SOURCE_NAME, &app.app_id.to_string()),
                artwork: artwork::find(&library_cache, app.app_id),
                title: app.name,
                last_played: app.last_played,
            })
            .collect();
        Ok(games)
    }

    fn launch(&self, id: &GameId) -> Result<()> {
        let app_id: u32 = id
            .key()
            .parse()
            .map_err(|_| Error::InvalidGameId(id.to_string()))?;
        open::that_detached(format!("steam://rungameid/{app_id}")).map_err(|e| Error::Launch {
            id: id.to_string(),
            message: e.to_string(),
        })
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

        let mut games = SteamSource::at(&root).installed_games().unwrap();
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
