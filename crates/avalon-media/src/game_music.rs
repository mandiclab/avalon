//! Game Music: the songs the user has for their games, each game with a folder
//! named after it, and three inside:
//!
//! ```text
//! Grand Theft Auto San Andreas/theme/         the game's theme songs
//! Grand Theft Auto San Andreas/soundtrack/    the rest of its music
//! Grand Theft Auto San Andreas/user tracks/   the user's own songs for it
//! ```
//!
//! avalon makes the folders and brings no songs. Case, spaces and punctuation
//! in a folder's name do not matter. The name is the source's: a game renamed
//! in avalon keeps its folder.

use std::{
    collections::HashMap,
    fs, io,
    path::{Path, PathBuf},
};

use avalon_core::Game;
use serde::Serialize;

use crate::{Tags, music::keep_cover, scan::extension, tags};

const THEME: &str = "theme";
const SOUNDTRACK: &str = "soundtrack";
const USER_TRACKS: &str = "user tracks";

/// What the interface can play.
const SONGS: [&str; 9] = [
    "mp3", "flac", "ogg", "oga", "opus", "wav", "m4a", "aac", "webm",
];

/// The songs of one game, by name, as paths from the folder of them all ("Game/theme/song.mp3").
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameSongs {
    pub game: String,
    /// Its folder: two games of one name share it.
    pub folder: String,
    pub theme: Vec<String>,
    pub soundtrack: Vec<String>,
    pub user_tracks: Vec<String>,
}

/// The games that have songs in `root`.
pub fn songs(root: &Path, games: &[Game]) -> Vec<GameSongs> {
    let folders = folders(root);
    let of = |game: &Game| {
        let folder = folders.get(&simplified(game.source_title()))?;
        let songs = GameSongs {
            game: game.id.to_string(),
            folder: folder.clone(),
            theme: songs_in(root, folder, THEME),
            soundtrack: songs_in(root, folder, SOUNDTRACK),
            user_tracks: songs_in(root, folder, USER_TRACKS),
        };
        let any = [&songs.theme, &songs.soundtrack, &songs.user_tracks]
            .iter()
            .any(|songs| !songs.is_empty());
        any.then_some(songs)
    };
    games.iter().filter_map(of).collect()
}

/// Every installed game gets its folder with the three inside, ready to be
/// filled. One that has a folder already, however it is written, keeps it.
pub fn make_folders(root: &Path, games: &[Game]) -> io::Result<()> {
    let there = folders(root);
    for game in games.iter().filter(|game| game.installed) {
        let simple = simplified(game.source_title());
        if simple.is_empty() {
            continue;
        }
        let folder = root.join(
            there
                .get(&simple)
                .cloned()
                .unwrap_or_else(|| folder_name(game.source_title())),
        );
        for part in [THEME, SOUNDTRACK, USER_TRACKS] {
            fs::create_dir_all(folder.join(part))?;
        }
    }
    Ok(())
}

/// What a song says about itself, and its cover, kept in `covers`.
pub fn read_song(path: &Path, covers: &Path) -> (Tags, Option<PathBuf>) {
    let (tags, picture) = tags::read_with_picture(path);
    let cover = picture.and_then(|(bytes, kind)| keep_cover(covers, &bytes, kind));
    (tags, cover)
}

/// The folders in `root`, by their simplified names.
fn folders(root: &Path) -> HashMap<String, String> {
    names(root, |path| path.is_dir())
        .into_iter()
        .map(|name| (simplified(&name), name))
        .collect()
}

fn songs_in(root: &Path, folder: &str, part: &str) -> Vec<String> {
    let is_song = |path: &Path| SONGS.contains(&extension(path).as_str()) && path.is_file();
    names(&root.join(folder).join(part), is_song)
        .into_iter()
        .map(|song| format!("{folder}/{part}/{song}"))
        .collect()
}

/// The names of what is in `dir` and passes `keep`, sorted; none if it is not there.
fn names(dir: &Path, keep: impl Fn(&Path) -> bool) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| keep(&entry.path()))
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect();
    names.sort();
    names
}

/// Lowercase letters and digits only: what is left of a name for matching.
fn simplified(name: &str) -> String {
    name.to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

/// A game's title as a folder's name: without what Windows does not allow in one.
fn folder_name(title: &str) -> String {
    let allowed = |c: &char| !c.is_control() && !r#"<>:"/\|?*"#.contains(*c);
    let name: String = title.chars().filter(allowed).collect();
    name.trim_end_matches(['.', ' ']).trim_start().to_owned()
}

#[cfg(test)]
mod tests {
    use std::mem;

    use super::*;

    fn game(id: &str, title: &str, installed: bool) -> Game {
        serde_json::from_value(serde_json::json!({
            "id": id, "title": title, "artwork": { "cover": [], "hero": [], "logo": [] }, "installed": installed,
        }))
        .unwrap()
    }

    fn root(name: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("avalon-game-music-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn installed_games_get_folders_and_those_there_are_kept() {
        let root = root("folders");
        fs::create_dir_all(root.join("mafia 2/theme")).unwrap();
        fs::write(root.join("mafia 2/theme/song.mp3"), "la").unwrap();
        let games = [
            game("steam:1", "Mafia: 2", true),
            game("steam:2", "Half-Life: What?.", true),
            game("steam:3", "Not here", false),
            game("steam:4", "???", true),
        ];
        make_folders(&root, &games).unwrap();
        make_folders(&root, &games).unwrap();
        assert_eq!(
            names(&root, |path| path.is_dir()),
            ["Half-Life What", "mafia 2"]
        );
        assert!(root.join("mafia 2/user tracks").is_dir());
        assert!(root.join("Half-Life What/soundtrack").is_dir());
        assert_eq!(
            fs::read_to_string(root.join("mafia 2/theme/song.mp3")).unwrap(),
            "la"
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn songs_are_found_by_the_name_of_their_game() {
        let root = root("songs");
        for file in [
            "GTA  III/theme/b.MP3",
            "GTA  III/theme/a.flac",
            "GTA  III/theme/cover.jpg",
            "GTA  III/user tracks/mine.ogg",
            "Empty/theme/notes.txt",
        ] {
            let path = root.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "").unwrap();
        }
        let games = [
            game("steam:1", "GTA III", false),
            game("steam:2", "Empty", true),
            game("steam:3", "None", true),
        ];
        // Renamed by the user, it is still found by its own name.
        let mut games = games;
        games[0].own_title = Some(mem::replace(&mut games[0].title, "GTA 3".into()));
        let found = songs(&root, &games);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].game, "steam:1");
        assert_eq!(
            found[0].theme,
            ["GTA  III/theme/a.flac", "GTA  III/theme/b.MP3"]
        );
        assert!(found[0].soundtrack.is_empty());
        assert_eq!(found[0].user_tracks, ["GTA  III/user tracks/mine.ogg"]);
        fs::remove_dir_all(root).unwrap();
    }
}
