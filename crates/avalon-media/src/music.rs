//! The songs on this computer and their albums. What a song's tags say is kept,
//! with its cover as a file of its own, and read again only once the file has
//! changed.

use std::{
    collections::{BTreeMap, HashMap},
    fs,
    path::{Path, PathBuf},
    thread,
};

use serde::{Deserialize, Serialize};

use crate::{
    Format, Tags, kept,
    name::comparable,
    scan::{Found, extension},
    tags,
};

/// Files read at the same time.
const READERS: usize = 4;
/// Pictures beside the songs, where the songs carry none.
const FOLDER_COVERS: [&str; 4] = ["cover", "folder", "front", "album"];
const PICTURES: [&str; 4] = ["jpg", "jpeg", "png", "webp"];
const VARIOUS: &str = "Various artists";
/// What is read of a song has grown: those read before are read again.
const READING: u32 = 1;

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Song {
    pub path: PathBuf,
    pub title: String,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub year: Option<u32>,
    /// In seconds.
    pub duration: Option<f64>,
    pub format: Option<Format>,
    /// When its file was last changed, in seconds since 1970.
    pub added: u64,
    /// A picture on this computer.
    pub cover: Option<PathBuf>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Album {
    pub id: String,
    pub title: String,
    pub artist: String,
    pub year: Option<u32>,
    pub cover: Option<PathBuf>,
    /// In the album's order.
    pub songs: Vec<Song>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Entry {
    #[serde(default)]
    reading: u32,
    size: u64,
    modified: u64,
    tags: Tags,
    cover: Option<PathBuf>,
}

/// What every song said when it was last read.
pub struct Index {
    file: PathBuf,
    covers: PathBuf,
    songs: BTreeMap<PathBuf, Entry>,
}

impl Index {
    pub fn open(file: PathBuf, covers: PathBuf) -> Self {
        let songs = kept::read(&file).unwrap_or_default();
        Self {
            file,
            covers,
            songs,
        }
    }

    /// The files known in this folder.
    pub fn within(&self, folder: &Path) -> Vec<Found> {
        let known = self.songs.iter();
        known
            .filter(|(path, _)| path.starts_with(folder))
            .map(|(path, entry)| Found {
                path: path.clone(),
                size: entry.size,
                modified: entry.modified,
            })
            .collect()
    }

    /// Brings it in line with the files there are now.
    pub fn renew(&mut self, found: &[Found]) {
        let before = std::mem::take(&mut self.songs);
        let (same, changed): (Vec<_>, Vec<_>) = found.iter().partition(|file| {
            before.get(&file.path).is_some_and(|entry| {
                (entry.reading, entry.size, entry.modified) == (READING, file.size, file.modified)
            })
        });
        for file in &same {
            self.songs
                .insert(file.path.clone(), before[&file.path].clone());
        }
        if changed.is_empty() && before.len() == same.len() {
            return;
        }
        let covers = &self.covers;
        let each = changed.len().div_ceil(READERS).max(1);
        let read: Vec<_> = thread::scope(|scope| {
            let readers: Vec<_> = changed
                .chunks(each)
                .map(|part| {
                    scope.spawn(move || {
                        part.iter()
                            .map(|file| (file.path.clone(), read(file, covers)))
                            .collect::<Vec<_>>()
                    })
                })
                .collect();
            readers
                .into_iter()
                .flat_map(|reader| reader.join().unwrap_or_default())
                .collect()
        });
        self.songs.extend(read);
        // A failed write only costs reading them again.
        let _ = kept::write(&self.file, &self.songs);
    }

    /// Every album, A to Z.
    pub fn albums(&self) -> Vec<Album> {
        let folder = |path: &Path| path.parent().unwrap_or(Path::new("")).to_owned();
        let text = |path: &Path| path.to_string_lossy().into_owned();

        // Songs whose tags name the same album, by the same artist or in the same folder.
        let mut groups: BTreeMap<(String, String), Songs> = BTreeMap::new();
        for (path, entry) in &self.songs {
            let of = |name: &Option<String>| name.as_deref().map(comparable);
            let by = of(&entry.tags.album_artist).unwrap_or_else(|| text(&folder(path)));
            let album = of(&entry.tags.album).unwrap_or_default();
            groups.entry((album, by)).or_default().push((path, entry));
        }
        // Songs alone on their album, or on none, are the album of their folder together.
        let mut alone: BTreeMap<PathBuf, Songs> = BTreeMap::new();
        let mut albums = Vec::new();
        for ((album, by), songs) in groups {
            if !album.is_empty() && songs.len() > 1 {
                albums.push(tagged(format!("{album}/{by}"), songs));
                continue;
            }
            for (path, entry) in songs {
                alone.entry(folder(path)).or_default().push((path, entry));
            }
        }
        for (folder, mut songs) in alone {
            songs.sort_by_key(|(path, _)| *path);
            albums.push(match songs[..] {
                [(_, only)] if only.tags.album.is_some() => tagged(text(&folder), songs),
                _ => loose(&folder, songs),
            });
        }
        albums.sort_by_cached_key(|album| comparable(&album.title));
        albums
    }
}

type Songs<'a> = Vec<(&'a PathBuf, &'a Entry)>;

/// An album as its songs' tags tell it.
fn tagged(id: String, mut songs: Songs) -> Album {
    songs.sort_by_key(|(path, entry)| {
        (
            entry.tags.disc.unwrap_or(1),
            entry.tags.track.unwrap_or(u32::MAX),
            *path,
        )
    });
    let first = &songs[0].1.tags;
    Album {
        id,
        title: first.album.clone().unwrap_or_default(),
        artist: first
            .album_artist
            .clone()
            .unwrap_or_else(|| artist_of(&songs)),
        year: songs.iter().find_map(|(_, entry)| entry.tags.year),
        cover: songs.iter().find_map(|(_, entry)| entry.cover.clone()),
        songs: songs.into_iter().map(song).collect(),
    }
}

/// A folder of songs that are on no album together.
fn loose(folder: &Path, songs: Songs) -> Album {
    let name = folder.file_name().unwrap_or(folder.as_os_str());
    Album {
        id: folder.to_string_lossy().into_owned(),
        title: name.to_string_lossy().into_owned(),
        artist: artist_of(&songs),
        year: None,
        cover: songs.iter().find_map(|(_, entry)| entry.cover.clone()),
        songs: songs.into_iter().map(song).collect(),
    }
}

/// The one artist of all the songs, if there is one.
fn artist_of(songs: &Songs) -> String {
    let first = &songs[0].1.tags.artist;
    match first {
        Some(artist) if songs.iter().all(|(_, song)| &song.tags.artist == first) => artist.clone(),
        _ => VARIOUS.to_owned(),
    }
}

fn song((path, entry): (&PathBuf, &Entry)) -> Song {
    let stem = path.file_stem().unwrap_or_default().to_string_lossy();
    Song {
        path: path.clone(),
        title: entry.tags.title.clone().unwrap_or(stem.into_owned()),
        artist: entry.tags.artist.clone(),
        album: entry.tags.album.clone(),
        year: entry.tags.year,
        duration: entry.tags.duration,
        format: entry.tags.format.clone(),
        added: entry.modified,
        cover: entry.cover.clone(),
    }
}

fn read(file: &Found, covers: &Path) -> Entry {
    let (tags, picture) = tags::read_with_picture(&file.path);
    let cover = picture
        .and_then(|(bytes, kind)| keep_cover(covers, &bytes, kind))
        .or_else(|| folder_cover(file.path.parent()?));
    Entry {
        reading: READING,
        size: file.size,
        modified: file.modified,
        tags,
        cover,
    }
}

/// Keeps a song's cover. The songs of an album carry the same picture: it is one file.
pub(crate) fn keep_cover(covers: &Path, bytes: &[u8], kind: &str) -> Option<PathBuf> {
    let hash = bytes.iter().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(0x0100_0000_01b3)
    });
    let ending = kind.strip_prefix("image/").unwrap_or("jpeg");
    let path = covers.join(format!("{hash:016x}.{ending}"));
    if path.exists() {
        return Some(path);
    }
    fs::create_dir_all(covers).ok()?;
    // Of its own name for each reader: two may find the same picture at once.
    let reader = format!("{:?}", thread::current().id()).replace(['(', ')'], "");
    let tmp = path.with_extension(format!("{reader}.tmp"));
    fs::write(&tmp, bytes).ok()?;
    fs::rename(&tmp, &path).ok()?;
    Some(path)
}

fn folder_cover(folder: &Path) -> Option<PathBuf> {
    let pictures: HashMap<String, PathBuf> = fs::read_dir(folder)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| PICTURES.contains(&extension(path).as_str()))
        .filter_map(|path| Some((path.file_stem()?.to_str()?.to_lowercase(), path)))
        .collect();
    FOLDER_COVERS
        .iter()
        .find_map(|name| pictures.get(*name).cloned())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn index(songs: &[(&str, Tags)]) -> Index {
        Index {
            file: PathBuf::new(),
            covers: PathBuf::new(),
            songs: songs
                .iter()
                .map(|(path, tags)| {
                    let entry = Entry {
                        reading: READING,
                        size: 1,
                        modified: 1,
                        tags: tags.clone(),
                        cover: None,
                    };
                    (PathBuf::from(path), entry)
                })
                .collect(),
        }
    }

    fn tags(title: &str, artist: &str, album: &str, track: u32) -> Tags {
        Tags {
            title: Some(title.to_owned()),
            artist: Some(artist.to_owned()),
            album: Some(album.to_owned()),
            track: Some(track),
            ..Tags::default()
        }
    }

    #[test]
    fn albums_are_told_by_tags_and_loose_songs_by_their_folder() {
        let albums = index(&[
            ("m/x/1.mp3", tags("Second", "A", "One", 2)),
            ("m/x/2.mp3", tags("First", "A", "One", 1)),
            ("m/mix/b.mp3", tags("B", "Bee", "Z single", 1)),
            ("m/mix/c.mp3", tags("C", "Cee", "C single", 1)),
            ("m/mix/d.mp3", Tags::default()),
        ])
        .albums();
        let told: Vec<_> = albums
            .iter()
            .map(|album| {
                let songs: Vec<_> = album.songs.iter().map(|song| song.title.as_str()).collect();
                (album.title.as_str(), album.artist.as_str(), songs)
            })
            .collect();
        assert_eq!(
            told,
            [
                ("mix", VARIOUS, vec!["B", "C", "d"]),
                ("One", "A", vec!["First", "Second"]),
            ]
        );
    }
}
