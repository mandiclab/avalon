//! Going through the disk for a folder to add.

use std::{
    fs,
    path::{Path, PathBuf},
};

use serde::Serialize;

use crate::{Kind, name::comparable, scan};

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Place {
    pub path: PathBuf,
    pub name: String,
    /// What is right in it: files of the kind looked for, and folders.
    pub files: usize,
    pub folders: usize,
}

impl Place {
    pub fn new(path: PathBuf, name: String, kind: Kind) -> Self {
        let (mut files, mut folders) = (0, 0);
        for entry in fs::read_dir(&path).into_iter().flatten().flatten() {
            match entry.file_type() {
                Ok(what) if what.is_dir() => folders += usize::from(is_shown(&entry)),
                Ok(_) => files += usize::from(scan::is_of(kind, &entry.path())),
                Err(_) => {}
            }
        }
        Self {
            path,
            name,
            files,
            folders,
        }
    }
}

/// The folders in `path`, by name.
pub fn folders_in(path: &Path, kind: Kind) -> Vec<Place> {
    let mut places: Vec<_> = fs::read_dir(path)
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.file_type().is_ok_and(|what| what.is_dir()) && is_shown(entry))
        .map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            Place::new(entry.path(), name, kind)
        })
        .collect();
    places.sort_by_cached_key(|place| comparable(&place.name));
    places
}

/// Neither hidden nor the system's own.
#[cfg(windows)]
fn is_shown(entry: &fs::DirEntry) -> bool {
    use std::os::windows::fs::MetadataExt;
    const HIDDEN: u32 = 0x2;
    const SYSTEM: u32 = 0x4;
    // Known from the listing itself: no file is opened for it.
    let of_the_system = |about: fs::Metadata| about.file_attributes() & (HIDDEN | SYSTEM) != 0;
    !entry.metadata().is_ok_and(of_the_system) && !dotted(entry)
}

#[cfg(not(windows))]
fn is_shown(entry: &fs::DirEntry) -> bool {
    !dotted(entry)
}

fn dotted(entry: &fs::DirEntry) -> bool {
    entry.file_name().to_string_lossy().starts_with('.')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folders_say_what_is_in_them() {
        let root = std::env::temp_dir().join(format!("avalon-places-{}", std::process::id()));
        for file in [
            "b/film.mkv",
            "b/song.mp3",
            "b/in/x.mkv",
            "A/notes.txt",
            ".git/x.mkv",
        ] {
            let path = root.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "x").unwrap();
        }
        let told: Vec<_> = folders_in(&root, Kind::Films)
            .into_iter()
            .map(|place| (place.name, place.files, place.folders))
            .collect();
        assert_eq!(told, [("A".to_owned(), 0, 0), ("b".to_owned(), 1, 1)]);
        fs::remove_dir_all(root).unwrap();
    }
}
