//! All of it together: the folders, what was found in them, what is known of it
//! and how far it was watched.

use std::{
    cmp::Reverse,
    collections::{BTreeMap, HashMap},
    io,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, PoisonError},
};

use avalon_core::Image;
use serde::{Deserialize, Serialize};

use crate::{
    About, Album, Watched,
    details::{Abouts, Asked, Sort},
    kept,
    music::Index,
    name::{Guess, comparable, guess},
    pictures::Pictures,
    scan::{self, Found},
    watched::Diary,
};

/// What a folder is looked through for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Music,
    Videos,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Folder {
    pub path: PathBuf,
    pub kind: Kind,
}

/// A video, as it was found.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Video {
    /// The user's folder it is in.
    root: PathBuf,
    path: PathBuf,
    size: u64,
    modified: u64,
    /// Pictures beside it, as other media centers keep them.
    poster: Option<PathBuf>,
    background: Option<PathBuf>,
}

#[derive(Debug, Serialize)]
pub struct Film {
    pub id: String,
    pub path: PathBuf,
    pub title: String,
    pub year: Option<u32>,
    pub poster: Vec<Image>,
    pub background: Vec<Image>,
    /// When the file came, in seconds since 1970.
    pub added: u64,
    pub about: Option<About>,
    pub watched: Option<Watched>,
}

#[derive(Debug, Serialize)]
pub struct Series {
    pub id: String,
    pub title: String,
    pub year: Option<u32>,
    pub poster: Vec<Image>,
    pub background: Vec<Image>,
    /// When its latest file came.
    pub added: u64,
    /// Without its episodes: what is said of them is with each of them.
    pub about: Option<About>,
    pub seasons: Vec<Season>,
}

#[derive(Debug, Serialize)]
pub struct Season {
    pub number: u32,
    pub episodes: Vec<Episode>,
}

#[derive(Debug, Serialize)]
pub struct Episode {
    pub path: PathBuf,
    pub number: u32,
    pub title: Option<String>,
    pub description: Option<String>,
    pub picture: Vec<Image>,
    pub watched: Option<Watched>,
}

/// Any other video: what the user recorded.
#[derive(Debug, Serialize)]
pub struct Clip {
    pub path: PathBuf,
    pub title: String,
    /// The folder it is in.
    pub folder: String,
    pub added: u64,
    pub watched: Option<Watched>,
}

#[derive(Debug, Serialize)]
pub struct Library {
    pub folders: Vec<Folder>,
    pub albums: Vec<Album>,
    pub films: Vec<Film>,
    pub series: Vec<Series>,
    pub clips: Vec<Clip>,
}

pub struct MediaLibrary {
    folders: Mutex<Vec<Folder>>,
    folders_file: PathBuf,
    videos: Mutex<Vec<Video>>,
    videos_file: PathBuf,
    songs: Mutex<Index>,
    covers: PathBuf,
    abouts: Abouts,
    diary: Mutex<Diary>,
    /// One look through the disk at a time.
    looking: Mutex<()>,
}

impl MediaLibrary {
    /// `data` keeps what is the user's, `cache` what can be found again. The
    /// folders are `usual` until the user changes them.
    pub fn open(data: &Path, cache: &Path, usual: Vec<Folder>) -> Self {
        let folders_file = data.join("folders.json");
        let videos_file = cache.join("videos.json");
        let covers = cache.join("covers");
        Self {
            folders: Mutex::new(kept::read(&folders_file).unwrap_or(usual)),
            folders_file,
            videos: Mutex::new(kept::read(&videos_file).unwrap_or_default()),
            videos_file,
            songs: Mutex::new(Index::open(cache.join("songs.json"), covers.clone())),
            covers,
            abouts: Abouts::open(cache.join("about.json")),
            diary: Mutex::new(Diary::open(data.join("watched.json"))),
            looking: Mutex::new(()),
        }
    }

    /// Where the covers of the songs are.
    pub fn covers(&self) -> &Path {
        &self.covers
    }

    pub fn folders(&self) -> Vec<Folder> {
        lock(&self.folders).clone()
    }

    pub fn add_folder(&self, folder: Folder) -> io::Result<()> {
        let mut folders = lock(&self.folders);
        if !folders.contains(&folder) {
            folders.push(folder);
        }
        kept::write(&self.folders_file, &*folders)
    }

    /// avalon no longer looks in it; the folder itself is not touched.
    pub fn remove_folder(&self, folder: &Folder) -> io::Result<()> {
        let mut folders = lock(&self.folders);
        folders.retain(|other| other != folder);
        kept::write(&self.folders_file, &*folders)
    }

    /// Looks through the folders for what is new and what is gone. Blocking.
    pub fn look(&self) {
        let _one = lock(&self.looking);
        let folders = self.folders();
        let of = |kind| folders.iter().filter(move |folder| folder.kind == kind);

        let mut songs: Vec<Found> = of(Kind::Music)
            .flat_map(|folder| scan::songs(&folder.path))
            .collect();
        // A folder may be within another.
        songs.sort_by(|a, b| a.path.cmp(&b.path));
        songs.dedup_by(|a, b| a.path == b.path);
        lock(&self.songs).renew(&songs);

        let mut pictures = Pictures::default();
        let mut videos = Vec::new();
        for root in of(Kind::Videos).map(|folder| &folder.path) {
            for found in scan::videos(root) {
                let (poster, background) = match guess(root, &found.path) {
                    Guess::Clip => (None, None),
                    Guess::Film { .. } => pictures.of_film(root, &found.path),
                    Guess::Episode { .. } => pictures.of_series(root, &found.path),
                };
                videos.push(Video {
                    root: root.clone(),
                    path: found.path,
                    size: found.size,
                    modified: found.modified,
                    poster,
                    background,
                });
            }
        }
        videos.sort_by(|a, b| a.path.cmp(&b.path));
        videos.dedup_by(|a, b| a.path == b.path);
        // A failed write only costs looking again.
        let _ = kept::write(&self.videos_file, &videos);
        *lock(&self.videos) = videos;
    }

    /// Asks the internet about the films and series nothing is known of yet;
    /// `news` is called when there is something new. Stops when nobody answers.
    /// Blocking.
    pub fn look_up(&self, mut news: impl FnMut()) {
        let library = self.library();
        let films = library
            .films
            .into_iter()
            .map(|film| (Sort::Film, film.title, film.year));
        let series = library
            .series
            .into_iter()
            .map(|series| (Sort::Series, series.title, series.year));
        for (sort, title, year) in films.chain(series) {
            match self.abouts.ask(&Asked { sort, title, year }) {
                Ok(true) => news(),
                // The catalogue does not take this one; the next may be fine.
                Ok(false) | Err(ureq::Error::StatusCode(_)) => {}
                Err(_) => return,
            }
        }
    }

    pub fn watched(&self, film: &Path) -> Option<Watched> {
        lock(&self.diary).of(film)
    }

    /// The film was watched up to `position`, in seconds.
    pub fn note(&self, film: &Path, position: f64, duration: f64) {
        lock(&self.diary).note(film, position, duration);
    }

    /// The user says whether they have seen them.
    pub fn mark(&self, films: &[PathBuf], seen: bool) {
        lock(&self.diary).mark(films, seen);
    }

    /// Everything as it was last found; the disk is not looked through.
    pub fn library(&self) -> Library {
        let mut films = Films::default();
        let mut series = AllSeries::default();
        let mut clips = Vec::new();
        for video in lock(&self.videos).iter() {
            match guess(&video.root, &video.path) {
                Guess::Film { title, year } => self.add_film(&mut films, video, title, year),
                Guess::Episode {
                    series: of,
                    year,
                    season,
                    number,
                    title,
                } => self.add_episode(&mut series, video, (of, year), (season, number), title),
                Guess::Clip => clips.push(Clip {
                    title: name(video.path.file_stem()),
                    folder: name(video.path.parent().and_then(Path::file_name)),
                    path: video.path.clone(),
                    added: video.modified,
                    watched: self.watched(&video.path),
                }),
            }
        }
        sort_clips(&mut clips);
        Library {
            folders: self.folders(),
            albums: lock(&self.songs).albums(),
            films: films.into_values().map(|(_, film)| film).collect(),
            series: series
                .into_values()
                .map(|(series, seasons)| whole(series, seasons))
                .collect(),
            clips,
        }
    }

    fn add_film(&self, films: &mut Films, video: &Video, title: String, year: Option<u32>) {
        let key = (comparable(&title), year);
        // Of two copies the larger one; what is small beside it is an extra.
        if films.get(&key).is_some_and(|(size, _)| *size >= video.size) {
            return;
        }
        let about = self.about(Sort::Film, &title, year);
        let film = Film {
            id: id(&key),
            path: video.path.clone(),
            poster: images(&video.poster, about.as_ref().and_then(|a| a.poster.clone())),
            background: images(
                &video.background,
                about.as_ref().and_then(|a| a.background.clone()),
            ),
            title,
            year,
            added: video.modified,
            about,
            watched: self.watched(&video.path),
        };
        films.insert(key, (video.size, film));
    }

    fn add_episode(
        &self,
        all: &mut AllSeries,
        video: &Video,
        (of, year): (String, Option<u32>),
        (season, number): (u32, u32),
        title: Option<String>,
    ) {
        let key = (comparable(&of), year);
        let (series, seasons) = all.entry(key.clone()).or_insert_with(|| {
            let about = self.about(Sort::Series, &of, year);
            let series = Series {
                id: id(&key),
                poster: images(&video.poster, about.as_ref().and_then(|a| a.poster.clone())),
                background: images(
                    &video.background,
                    about.as_ref().and_then(|a| a.background.clone()),
                ),
                title: of,
                year,
                added: 0,
                about,
                seasons: Vec::new(),
            };
            (series, Seasons::new())
        });
        series.added = series.added.max(video.modified);
        let episodes = seasons.entry(season).or_default();
        if episodes
            .get(&number)
            .is_some_and(|(size, _)| *size >= video.size)
        {
            return;
        }
        let mut about = series.about.iter().flat_map(|about| &about.episodes);
        let about = about.find(|one| (one.season, one.number) == (season, number));
        let said = |text: &String| Some(text.clone()).filter(|text| !text.is_empty());
        let episode = Episode {
            path: video.path.clone(),
            number,
            title: about.and_then(|about| said(&about.title)).or(title),
            description: about.and_then(|about| said(&about.description)),
            picture: images(&None, about.and_then(|about| about.picture.clone())),
            watched: self.watched(&video.path),
        };
        episodes.insert(number, (video.size, episode));
    }

    fn about(&self, sort: Sort, title: &str, year: Option<u32>) -> Option<About> {
        self.abouts.of(&Asked {
            sort,
            title: title.to_owned(),
            year,
        })
    }
}

/// A title to compare by, and the year.
type Key = (String, Option<u32>);
/// With the size of its file.
type Films = BTreeMap<Key, (u64, Film)>;
/// Season, episode, the size of its file.
type Seasons = BTreeMap<u32, BTreeMap<u32, (u64, Episode)>>;
type AllSeries = BTreeMap<Key, (Series, Seasons)>;

fn id((title, year): &Key) -> String {
    format!("{title}/{}", year.unwrap_or_default())
}

fn whole(mut series: Series, seasons: Seasons) -> Series {
    if let Some(about) = &mut series.about {
        about.episodes.clear();
    }
    series.seasons = seasons
        .into_iter()
        .map(|(number, episodes)| Season {
            number,
            episodes: episodes.into_values().map(|(_, one)| one).collect(),
        })
        .collect();
    series
}

/// Folder by folder, the one something was last added to first, and in each the newest first.
fn sort_clips(clips: &mut [Clip]) {
    let folder = |clip: &Clip| clip.path.parent().unwrap_or(Path::new("")).to_owned();
    let mut newest: HashMap<PathBuf, u64> = HashMap::new();
    for clip in clips.iter() {
        let at = newest.entry(folder(clip)).or_default();
        *at = clip.added.max(*at);
    }
    clips.sort_by_cached_key(|clip| {
        let folder = folder(clip);
        (Reverse(newest[&folder]), folder, Reverse(clip.added))
    });
}

/// The user's own picture before the one that is known.
fn images(own: &Option<PathBuf>, known: Option<String>) -> Vec<Image> {
    let own = own.iter().cloned().map(Image::File);
    own.chain(known.map(Image::Url)).collect()
}

fn name(of: Option<&std::ffi::OsStr>) -> String {
    of.unwrap_or_default().to_string_lossy().into_owned()
}

/// What is behind each is whole at every moment, so a poisoned lock is safe to keep using.
fn lock<T>(of: &Mutex<T>) -> MutexGuard<'_, T> {
    of.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn films_series_and_clips_are_told_apart() {
        let root = std::env::temp_dir().join(format!("avalon-media-{}", std::process::id()));
        let videos = root.join("videos");
        for (file, size) in [
            ("The Matrix (1999)/The.Matrix.1999.1080p.mkv", 9),
            ("The Matrix (1999)/The.Matrix.1999.Trailer.mkv", 2),
            ("The Matrix (1999)/The.Matrix.1999.1080p-poster.jpg", 1),
            ("Heat (1995)/Heat.mkv", 9),
            ("Heat (1995)/poster.jpg", 1),
            ("Show/poster.jpg", 1),
            ("Show/Season 1/S01E02.mkv", 3),
            ("Show/Season 1/S01E01.mkv", 3),
            ("Show/Season 2/S02E01.mkv", 3),
            ("other/20261113_074619.mp4", 3),
        ] {
            let path = videos.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, vec![0; size]).unwrap();
        }
        let folder = Folder {
            path: videos,
            kind: Kind::Videos,
        };
        let open = || {
            MediaLibrary::open(
                &root.join("data"),
                &root.join("cache"),
                vec![folder.clone()],
            )
        };
        let media = open();
        media.look();
        let library = media.library();

        let films: Vec<_> = library
            .films
            .iter()
            .map(|film| (film.title.as_str(), film.poster.len()))
            .collect();
        assert_eq!(films, [("Heat", 1), ("The Matrix", 1)]);
        assert!(library.films[1].path.ends_with("The.Matrix.1999.1080p.mkv"));
        assert_eq!(library.series.len(), 1);
        assert_eq!(library.series[0].poster.len(), 1);
        let numbers: Vec<Vec<_>> = library.series[0]
            .seasons
            .iter()
            .map(|season| season.episodes.iter().map(|one| one.number).collect())
            .collect();
        assert_eq!(numbers, [vec![1, 2], vec![1]]);
        assert_eq!(library.clips.len(), 1);

        // Known again without looking; gone with its folder.
        let again = open();
        assert_eq!(again.library().films.len(), 2);
        again.remove_folder(&folder).unwrap();
        again.look();
        assert_eq!(again.library().films.len(), 0);
        assert!(open().folders().is_empty());
        fs::remove_dir_all(root).unwrap();
    }
}
