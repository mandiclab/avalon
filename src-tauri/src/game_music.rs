//! Game Music: where the songs of the user's games are, and the commands for
//! them. The interface plays them (ui/src/lib/gameMusic).
//!
//! They are in `game-music` in avalon's data folder. Up to 5.0 all this was an
//! addon, Needle: whoever had it keeps the songs, the folder and the settings
//! (`take_over`).

use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
};

use avalon_media::{
    Tags,
    game_music::{self, GameSongs},
};
use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use tauri::{AppHandle, Manager, State};

use crate::{
    AppState,
    commands::{CommandError, CommandResult, visible_games},
    log,
};

const FOLDER: &str = "game-music";
const FILE: &str = "game-music.json";

/// What is kept of the time it was an addon.
#[derive(Default, Serialize, Deserialize)]
struct Kept {
    /// The songs are here, not in avalon's own folder: where their owner had them.
    #[serde(skip_serializing_if = "Option::is_none")]
    folder: Option<PathBuf>,
    /// How it was set; the interface takes that over once.
    #[serde(skip_serializing_if = "Option::is_none")]
    before: Option<Before>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Before {
    enabled: bool,
    /// Only what the user had changed.
    #[serde(default)]
    settings: Map<String, Value>,
}

pub struct GameMusic {
    data: PathBuf,
    covers: PathBuf,
    kept: Mutex<Kept>,
}

impl GameMusic {
    /// Call before the addons are read: the one it was leaves them here.
    pub fn open(data: &Path, cache: &Path) -> Self {
        if let Err(error) = take_over(data) {
            log::note(
                "game music",
                format!("Needle could not be taken over: {error}"),
            );
        }
        Self {
            data: data.to_owned(),
            covers: cache.join(FOLDER),
            kept: Mutex::new(read(data).unwrap_or_default()),
        }
    }

    /// The folder of the songs. One of the user's own that is not there now
    /// (its disk is not connected) is not made again.
    fn folder(&self) -> PathBuf {
        let kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        let own = kept.folder.clone().filter(|folder| folder.is_dir());
        own.unwrap_or_else(|| self.data.join(FOLDER))
    }

    fn take_before(&self) -> Option<Before> {
        let mut kept = self.kept.lock().unwrap_or_else(PoisonError::into_inner);
        let before = kept.before.take()?;
        if let Err(error) = write(&self.data.join(FILE), &*kept) {
            log::note("game music", format!("could not be saved: {error}"));
        }
        Some(before)
    }
}

/// What the interface plays from.
#[derive(Serialize)]
pub struct Music {
    folder: PathBuf,
    games: Vec<GameSongs>,
}

/// A song's tags, and its cover as a file.
#[derive(Serialize)]
pub struct Song {
    #[serde(flatten)]
    tags: Tags,
    cover: Option<PathBuf>,
}

/// How the user had it set while it was an addon: told once, then forgotten.
#[tauri::command(async)]
pub fn game_music_before(music: State<'_, GameMusic>) -> Option<Before> {
    music.take_before()
}

/// The songs there are now, by game.
#[tauri::command(async)]
pub fn game_music_songs(
    app: AppHandle,
    state: State<'_, AppState>,
    music: State<'_, GameMusic>,
) -> CommandResult<Music> {
    let folder = music.folder();
    let games = visible_games(&state)?;
    // Only a folder that is there can be opened to the interface.
    let scope = app.asset_protocol_scope();
    for dir in [&folder, &music.covers] {
        fs::create_dir_all(dir).map_err(no_folder)?;
        scope
            .allow_directory(dir, true)
            .map_err(|e| CommandError::from(e.to_string()))?;
    }
    let games = game_music::songs(&folder, &games);
    Ok(Music { folder, games })
}

/// What a song says about itself (`file` as `game_music_songs` names it).
#[tauri::command(async)]
pub fn game_music_song(music: State<'_, GameMusic>, file: PathBuf) -> Song {
    let (tags, cover) = game_music::read_song(&music.folder().join(file), &music.covers);
    Song { tags, cover }
}

/// Every installed game gets its folder.
#[tauri::command(async)]
pub fn game_music_make_folders(
    state: State<'_, AppState>,
    music: State<'_, GameMusic>,
) -> CommandResult<()> {
    game_music::make_folders(&music.folder(), &visible_games(&state)?).map_err(no_folder)
}

/// Opens the folder of the songs in the file manager, to put some in it.
#[tauri::command(async)]
pub fn game_music_open_folder(
    state: State<'_, AppState>,
    music: State<'_, GameMusic>,
) -> CommandResult<()> {
    let folder = music.folder();
    fs::create_dir_all(&folder).map_err(no_folder)?;
    game_music::make_folders(&folder, &visible_games(&state)?).map_err(no_folder)?;
    open::that_detached(&folder).map_err(|e| CommandError::from(e.to_string()))
}

fn no_folder(cause: io::Error) -> CommandError {
    CommandError::from(format!("could not make the folders for the songs: {cause}"))
}

fn read(data: &Path) -> Option<Kept> {
    serde_json::from_str(&fs::read_to_string(data.join(FILE)).ok()?).ok()
}

/// Writes atomically, so a file is never left half-written.
fn write(file: &Path, value: &impl Serialize) -> io::Result<()> {
    let coming = file.with_extension("json.tmp");
    fs::write(&coming, serde_json::to_string_pretty(value)?)?;
    fs::rename(coming, file)
}

/// The addon it was, and what avalon had laid out of it.
const NEEDLE: &str = "needle";
const NEEDLES: [&str; 10] = [
    "README.md",
    "addon.json",
    "banner.svg",
    "icon.svg",
    "main.js",
    "icons/corner.svg",
    "icons/shuffle.svg",
    "icons/soundtrack.svg",
    "icons/theme.svg",
    "icons/user.svg",
];

/// Takes Needle off the addons. Its songs come along: those in avalon's data
/// folder are moved to their new place there, and those of someone who ran it
/// from a folder of their own stay where they are. Not one is deleted.
fn take_over(data: &Path) -> io::Result<()> {
    let list = data.join("addons.json");
    let text = match fs::read_to_string(&list) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        text => text?,
    };
    let mut addons: Value = serde_json::from_str(&text)?;
    let Some(entries) = addons["addons"].as_array_mut() else {
        return Ok(());
    };
    let Some(at) = entries.iter().position(|entry| entry["id"] == NEEDLE) else {
        return Ok(());
    };
    let needle = entries.remove(at);

    // An older avalon, run once more, may have brought it again: what was taken over stays.
    if read(data).is_none() {
        let linked = needle["linked"].as_str().map(PathBuf::from);
        let folder = match &linked {
            Some(folder) => Some(folder.join("music")),
            None => bring_songs(data),
        };
        let before = Before {
            enabled: needle["enabled"] != false,
            settings: needle["settings"].as_object().cloned().unwrap_or_default(),
        };
        let before = Some(before);
        write(&data.join(FILE), &Kept { folder, before })?;
        if linked.is_none() {
            clear(&data.join("addons").join(NEEDLE));
        }
    }
    write(&list, &addons)
}

/// Moves the songs to their new place; where they are, if they cannot be moved.
fn bring_songs(data: &Path) -> Option<PathBuf> {
    let old = data.join("addons").join(NEEDLE).join("music");
    if !old.is_dir() {
        return None;
    }
    match fs::rename(&old, data.join(FOLDER)) {
        Ok(()) => None,
        Err(error) => {
            log::note(
                "game music",
                format!("the songs stay where they are: {error}"),
            );
            Some(old)
        }
    }
}

/// Removes what avalon had laid out, and the folders that leaves empty.
fn clear(needle: &Path) {
    for file in NEEDLES {
        let _ = fs::remove_file(needle.join(file));
    }
    for folder in [needle.join("icons"), needle.to_owned()] {
        let _ = fs::remove_dir(folder);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data(name: &str, addons: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("avalon-needle-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        put(&dir.join("addons.json"), addons);
        dir
    }

    fn put(file: &Path, text: &str) {
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    fn text(file: PathBuf) -> String {
        fs::read_to_string(file).unwrap()
    }

    #[test]
    fn the_songs_move_and_the_settings_come_along_once() {
        let data = data(
            "own",
            r#"{ "version": 1, "addons": [
                { "id": "needle", "enabled": false, "settings": { "shuffle": true } },
                { "id": "other", "enabled": true, "linked": "C:/other" } ] }"#,
        );
        let needle = data.join("addons/needle");
        put(&needle.join("main.js"), "");
        put(&needle.join("icons/user.svg"), "");
        put(&needle.join("music/Game/theme/song.mp3"), "la");
        put(&needle.join("theirs.txt"), "kept");

        let music = GameMusic::open(&data, &data);
        assert_eq!(music.folder(), data.join(FOLDER));
        assert_eq!(text(music.folder().join("Game/theme/song.mp3")), "la");
        assert!(!needle.join("main.js").exists() && !needle.join("icons").exists());
        assert_eq!(text(needle.join("theirs.txt")), "kept");
        let addons: Value = serde_json::from_str(&text(data.join("addons.json"))).unwrap();
        assert_eq!(addons["version"], 1);
        assert_eq!(addons["addons"].as_array().unwrap().len(), 1);
        assert_eq!(addons["addons"][0]["linked"], "C:/other");

        let before = music.take_before().unwrap();
        assert!(!before.enabled);
        assert_eq!(before.settings["shuffle"], true);
        assert_eq!(music.take_before(), None);
        assert_eq!(GameMusic::open(&data, &data).take_before(), None);
        fs::remove_dir_all(data).unwrap();
    }

    #[test]
    fn a_folder_of_their_own_stays_where_it_is() {
        let theirs =
            std::env::temp_dir().join(format!("avalon-needle-theirs-{}", std::process::id()));
        put(&theirs.join("music/Game/theme/song.mp3"), "la");
        put(&theirs.join("main.js"), "");
        let entry = serde_json::json!({ "id": "needle", "enabled": true, "linked": theirs });
        let list = serde_json::json!({ "version": 1, "addons": [entry] }).to_string();
        let data = data("linked", &list);

        let music = GameMusic::open(&data, &data);
        assert_eq!(music.folder(), theirs.join("music"));
        assert!(theirs.join("main.js").exists() && !data.join(FOLDER).exists());

        // An older avalon brought it again: the folder is still theirs.
        put(
            &data.join("addons.json"),
            r#"{ "version": 1, "addons": [{ "id": "needle", "enabled": true }] }"#,
        );
        let music = GameMusic::open(&data, &data);
        assert_eq!(music.folder(), theirs.join("music"));
        assert!(!text(data.join("addons.json")).contains(NEEDLE));

        // Gone for now: avalon's own until it is back.
        fs::rename(&theirs, theirs.with_extension("away")).unwrap();
        assert_eq!(music.folder(), data.join(FOLDER));
        fs::remove_dir_all(theirs.with_extension("away")).unwrap();
        fs::remove_dir_all(data).unwrap();
    }

    #[test]
    fn without_it_nothing_is_touched() {
        let list = r#"{"version":1,"addons":[]}"#;
        let data = data("none", list);
        let music = GameMusic::open(&data, &data);
        assert_eq!(music.folder(), data.join(FOLDER));
        assert_eq!(text(data.join("addons.json")), list);
        assert!(!data.join(FILE).exists());
        fs::remove_dir_all(data).unwrap();
    }
}
