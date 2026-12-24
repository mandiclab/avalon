//! The user's lists of songs, each as an M3U8 file any other player reads
//! too: the Home list, and as many playlists as they make.

use std::{
    fs, io,
    path::{Path, PathBuf},
};

use serde::Serialize;

const HOME: &str = "home.m3u8";
const FOLDER: &str = "playlists";
const EXTENSION: &str = "m3u8";
const HEADER: &str = "#EXTM3U";
/// Windows allows no more than 255 with the folder's own.
const LONGEST: usize = 100;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Playlist {
    /// Its file is named by it.
    pub name: String,
    pub songs: Vec<PathBuf>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Playlists {
    pub home: Vec<PathBuf>,
    /// A to Z.
    pub playlists: Vec<Playlist>,
}

/// Every list there is in avalon's folder for media.
pub fn read(data: &Path) -> Playlists {
    let files = fs::read_dir(data.join(FOLDER)).into_iter().flatten();
    let mut playlists: Vec<_> = files
        .flatten()
        .map(|file| file.path())
        .filter(|path| path.extension().is_some_and(|kind| kind == EXTENSION))
        .filter_map(|path| {
            Some(Playlist {
                name: path.file_stem()?.to_string_lossy().into_owned(),
                songs: songs_in(&path),
            })
        })
        .collect();
    playlists.sort_by_cached_key(|list| list.name.to_lowercase());
    Playlists {
        home: songs_in(&data.join(HOME)),
        playlists,
    }
}

/// These are the songs of the list now; without a name, of the Home list.
pub fn keep(data: &Path, name: Option<&str>, songs: &[PathBuf]) -> io::Result<()> {
    let file = name.map_or_else(|| data.join(HOME), |name| file_of(data, name));
    write(&file, songs)
}

/// A new playlist; says what it is called, for there may be one of that name.
pub fn make(data: &Path, name: &str, songs: &[PathBuf]) -> io::Result<String> {
    let name = free_name(data, &allowed(name));
    write(&file_of(data, &name), songs)?;
    Ok(name)
}

/// Says what it is called now.
pub fn rename(data: &Path, from: &str, to: &str) -> io::Result<String> {
    let to = allowed(to);
    // Only its letters become large or small: that is the same file.
    let name = if to.to_lowercase() == from.to_lowercase() {
        to
    } else {
        free_name(data, &to)
    };
    fs::rename(file_of(data, from), file_of(data, &name))?;
    Ok(name)
}

pub fn remove(data: &Path, name: &str) -> io::Result<()> {
    fs::remove_file(file_of(data, name))
}

fn file_of(data: &Path, name: &str) -> PathBuf {
    data.join(FOLDER)
        .join(format!("{}.{EXTENSION}", allowed(name)))
}

fn free_name(data: &Path, name: &str) -> String {
    let taken = |name: &str| file_of(data, name).exists();
    if !taken(name) {
        return name.to_owned();
    }
    (2..)
        .map(|n| format!("{name} {n}"))
        .find(|name| !taken(name))
        .unwrap_or_default()
}

/// The name as a file on any system can have it.
fn allowed(name: &str) -> String {
    let plain: String = name
        .chars()
        .map(|c| {
            if c.is_control() || r#"<>:"/\|?*"#.contains(c) {
                ' '
            } else {
                c
            }
        })
        .take(LONGEST)
        .collect();
    let plain = plain.split_whitespace().collect::<Vec<_>>().join(" ");
    let plain = plain.trim_matches(['.', ' ']);
    let device = ["con", "prn", "aux", "nul"].contains(&plain.to_lowercase().as_str())
        || (plain.len() == 4
            && ["com", "lpt"]
                .iter()
                .any(|port| plain.to_lowercase().starts_with(port)));
    match plain {
        "" => "Playlist".to_owned(),
        _ if device => format!("{plain} -"),
        _ => plain.to_owned(),
    }
}

/// The songs a list names; those beside it by their names alone too.
fn songs_in(file: &Path) -> Vec<PathBuf> {
    let text = fs::read_to_string(file).unwrap_or_default();
    let beside = file.parent().unwrap_or(Path::new(""));
    text.trim_start_matches('\u{feff}')
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(|line| beside.join(line))
        .collect()
}

fn write(file: &Path, songs: &[PathBuf]) -> io::Result<()> {
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir)?;
    }
    let mut text = format!("{HEADER}\n");
    for song in songs {
        text.push_str(&song.to_string_lossy());
        text.push('\n');
    }
    // Never left half-written.
    let coming = file.with_extension("tmp");
    fs::write(&coming, text)?;
    fs::rename(coming, file)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn songs(names: &[&str]) -> Vec<PathBuf> {
        let root = Path::new(if cfg!(windows) { r"D:\Music" } else { "/music" });
        names.iter().map(|name| root.join(name)).collect()
    }

    #[test]
    fn lists_are_kept_renamed_and_removed() {
        let dir = std::env::temp_dir().join(format!("avalon-playlists-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let data = dir.as_path();
        assert_eq!(read(data), Playlists::default());

        let two = songs(&["Šta ima.flac", "b.mp3"]);
        keep(data, None, &two).unwrap();
        assert_eq!(make(data, "Night: drive?", &two).unwrap(), "Night drive");
        assert_eq!(make(data, "Night drive", &[]).unwrap(), "Night drive 2");
        let lists = read(data);
        assert_eq!(lists.home, two);
        assert_eq!(lists.playlists.len(), 2);
        assert_eq!(lists.playlists[0].songs, two);

        assert_eq!(
            rename(data, "Night drive 2", "night Drive 2").unwrap(),
            "night Drive 2"
        );
        assert_eq!(rename(data, "Night drive", "Gym").unwrap(), "Gym");
        remove(data, "night Drive 2").unwrap();
        let lists = read(data);
        assert_eq!(
            lists.playlists,
            [Playlist {
                name: "Gym".into(),
                songs: two
            }]
        );
        fs::remove_dir_all(data).unwrap();
    }

    #[test]
    fn a_name_never_leaves_its_folder() {
        assert_eq!(allowed(r"..\..\evil"), "evil");
        assert_eq!(allowed("../x"), "x");
        assert_eq!(allowed("  "), "Playlist");
        assert_eq!(allowed("CON"), "CON -");
    }
}
