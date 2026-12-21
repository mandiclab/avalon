//! Goes through folders for files of a kind.

use std::{
    fs,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

use crate::Kind;

const SONGS: [&str; 9] = [
    "mp3", "flac", "m4a", "ogg", "oga", "opus", "wav", "aac", "webm",
];
const VIDEOS: [&str; 14] = [
    "mkv", "mp4", "m4v", "avi", "mov", "wmv", "webm", "ts", "m2ts", "mpg", "mpeg", "flv", "ogv",
    "vob",
];
/// What programs keep among the user's films for themselves (DaVinci Resolve, Windows).
const NOT_THE_USERS: [&str; 6] = [
    "cacheclip",
    "proxymedia",
    "optimizedmedia",
    "resolve project backups",
    "$recycle.bin",
    "system volume information",
];
/// Folders within folders are followed this far; links that go in circles end here too.
const DEEPEST: usize = 12;

#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub path: PathBuf,
    pub size: u64,
    /// Seconds since 1970.
    pub modified: u64,
}

pub fn songs(folder: &Path) -> Vec<Found> {
    files(folder, &SONGS)
}

pub fn videos(folder: &Path) -> Vec<Found> {
    /// `.ts` is also the ending of program code, which is never this large.
    const SMALLEST_TS: u64 = 5 * 1024 * 1024;
    let mut found = files(folder, &VIDEOS);
    found.retain(|file| extension(&file.path) != "ts" || file.size >= SMALLEST_TS);
    found
}

fn files(folder: &Path, endings: &[&str]) -> Vec<Found> {
    let mut found = Vec::new();
    walk(folder, endings, 0, &mut found);
    found.sort_by(|a, b| a.path.cmp(&b.path));
    found
}

fn walk(folder: &Path, endings: &[&str], depth: usize, found: &mut Vec<Found>) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if name.starts_with('.') {
            continue;
        }
        let path = entry.path();
        if kind.is_dir() {
            if depth < DEEPEST && !NOT_THE_USERS.contains(&name.to_lowercase().as_str()) {
                walk(&path, endings, depth + 1, found);
            }
        } else if endings.contains(&extension(&path).as_str())
            && let Ok(about) = entry.metadata()
            && about.len() > 0
        {
            found.push(Found {
                size: about.len(),
                modified: about
                    .modified()
                    .ok()
                    .and_then(|at| at.duration_since(UNIX_EPOCH).ok())
                    .map_or(0, |since| since.as_secs()),
                path,
            });
        }
    }
}

/// By its name alone.
pub fn is_of(kind: Kind, path: &Path) -> bool {
    let endings: &[&str] = match kind {
        Kind::Music => &SONGS,
        Kind::Films | Kind::Series | Kind::Videos => &VIDEOS,
    };
    endings.contains(&extension(path).as_str())
}

pub fn is_video(ending: &str) -> bool {
    VIDEOS.contains(&ending)
}

pub fn extension(path: &Path) -> String {
    path.extension()
        .and_then(|ending| ending.to_str())
        .unwrap_or_default()
        .to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_users_own_files_are_found() {
        let root = std::env::temp_dir().join(format!("avalon-scan-{}", std::process::id()));
        for (file, text) in [
            ("a.MKV", "film"),
            ("in/side/b.mp4", "film"),
            ("CacheClip/c.mp4", "film"),
            (".gallery/d.mp4", "film"),
            ("empty.mp4", ""),
            ("code.ts", "let x;"),
            ("notes.txt", "film"),
        ] {
            let path = root.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, text).unwrap();
        }
        let names: Vec<_> = videos(&root)
            .iter()
            .map(|file| {
                file.path
                    .file_name()
                    .unwrap()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        assert_eq!(names, ["a.MKV", "b.mp4"]);
        fs::remove_dir_all(root).unwrap();
    }
}
