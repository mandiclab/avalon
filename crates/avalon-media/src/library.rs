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
    name::{Guess, comparable, episode_in, film_in},
    pictures::Pictures,
    scan::{self, Found},
    watched::Diary,
};

/// What the user says is in a folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Films,
    Series,
    Music,
    /// What they recorded: shown as it is, nothing is made of its names.
    Videos,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Folder {
    pub path: PathBuf,
    pub kind: Kind,
}

/// A folder of the user's, and how it is with it.
#[derive(Debug, Serialize)]
pub struct Source {
    #[serde(flatten)]
    pub folder: Folder,
    /// It can be reached; otherwise its disk is not connected.
    pub here: bool,
    /// Files found in it.
    pub files: usize,
}

/// What the user does not want to see: a film, a series or an album by its id,
/// a video by its path, or all of a folder's videos by the folder's.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hidden {
    pub kind: Kind,
    pub key: String,
    /// As it was called when it was hidden.
    pub name: String,
}

/// A video, as it was found.
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Video {
    /// The user's folder it is in, and what they said is there.
    root: PathBuf,
    kind: Kind,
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
    pub sources: Vec<Source>,
    pub hidden: Vec<Hidden>,
    pub albums: Vec<Album>,
    pub films: Vec<Film>,
    pub series: Vec<Series>,
    pub clips: Vec<Clip>,
}

pub struct MediaLibrary {
    folders: Mutex<Vec<Folder>>,
    folders_file: PathBuf,
    hidden: Mutex<Vec<Hidden>>,
    hidden_file: PathBuf,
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
    /// `data` keeps what is the user's, `cache` what can be found again. There
    /// is nothing in it until the user adds a folder.
    pub fn open(data: &Path, cache: &Path) -> Self {
        let folders_file = data.join("sources.json");
        let hidden_file = data.join("hidden.json");
        let videos_file = cache.join("videos.json");
        let covers = cache.join("covers");
        Self {
            folders: Mutex::new(kept::read(&folders_file).unwrap_or_default()),
            folders_file,
            hidden: Mutex::new(kept::read(&hidden_file).unwrap_or_default()),
            hidden_file,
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

    /// The same folder added as another kind of videos is that kind from now on.
    pub fn add_folder(&self, folder: Folder) -> io::Result<()> {
        let mut folders = lock(&self.folders);
        let music = |kind| kind == Kind::Music;
        let same = folders
            .iter_mut()
            .find(|other| other.path == folder.path && music(other.kind) == music(folder.kind));
        match same {
            Some(same) => *same = folder,
            None => folders.push(folder),
        }
        kept::write(&self.folders_file, &*folders)
    }

    /// avalon no longer looks in it; the folder itself is not touched.
    pub fn remove_folder(&self, folder: &Folder) -> io::Result<()> {
        let mut folders = lock(&self.folders);
        folders.retain(|other| other != folder);
        kept::write(&self.folders_file, &*folders)
    }

    pub fn hide(&self, one: Hidden) -> io::Result<()> {
        let mut hidden = lock(&self.hidden);
        if !hidden.contains(&one) {
            hidden.push(one);
        }
        kept::write(&self.hidden_file, &*hidden)
    }

    /// It is shown again.
    pub fn unhide(&self, one: &Hidden) -> io::Result<()> {
        let mut hidden = lock(&self.hidden);
        hidden.retain(|other| (other.kind, &other.key) != (one.kind, &one.key));
        kept::write(&self.hidden_file, &*hidden)
    }

    /// Looks through the folders for what is new and what is gone. What was in
    /// a folder that cannot be reached now stays: its disk may be back. Blocking.
    pub fn look(&self) {
        let _one = lock(&self.looking);
        let (music, films): (Vec<_>, Vec<_>) = self
            .folders()
            .into_iter()
            .partition(|folder| folder.kind == Kind::Music);

        let mut songs: Vec<Found> = music
            .iter()
            .flat_map(|Folder { path, .. }| {
                if path.is_dir() {
                    scan::songs(path)
                } else {
                    lock(&self.songs).within(path)
                }
            })
            .collect();
        // A folder may be within another.
        songs.sort_by(|a, b| a.path.cmp(&b.path));
        songs.dedup_by(|a, b| a.path == b.path);
        lock(&self.songs).renew(&songs);

        let mut pictures = Pictures::default();
        let mut videos = Vec::new();
        for folder in &films {
            if folder.path.is_dir() {
                find_videos(folder, &mut pictures, &mut videos);
            } else {
                let before = lock(&self.videos);
                videos.extend(before.iter().filter(|one| one.root == folder.path).cloned());
            }
        }
        // One in two of the folders is what the inner of them says it is.
        videos.sort_by(|a, b| {
            let inner = |video: &Video| Reverse(video.root.as_os_str().len());
            (&a.path, inner(a)).cmp(&(&b.path, inner(b)))
        });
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
            let Some(told) = tell(video.kind, &video.root, &video.path) else {
                continue;
            };
            match told {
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
        let hidden = lock(&self.hidden).clone();
        let shown =
            |kind: Kind, id: &str| !hidden.iter().any(|one| one.kind == kind && one.key == id);
        clips.retain(|clip| {
            let within = |one: &Hidden| one.kind == Kind::Videos && clip.path.starts_with(&one.key);
            !hidden.iter().any(within)
        });
        sort_clips(&mut clips);
        let films = films.into_values().map(|(_, film)| film);
        let series = series
            .into_values()
            .map(|(series, seasons)| whole(series, seasons));
        let mut albums = lock(&self.songs).albums();
        albums.retain(|album| shown(Kind::Music, &album.id));
        Library {
            sources: self.sources(),
            albums,
            films: films.filter(|film| shown(Kind::Films, &film.id)).collect(),
            series: series.filter(|one| shown(Kind::Series, &one.id)).collect(),
            clips,
            hidden,
        }
    }

    /// The user's folders, and how it is with each.
    pub fn sources(&self) -> Vec<Source> {
        let files = |folder: &Folder| match folder.kind {
            Kind::Music => lock(&self.songs).within(&folder.path).len(),
            _ => {
                let videos = lock(&self.videos);
                videos
                    .iter()
                    .filter(|video| video.root == folder.path)
                    .count()
            }
        };
        self.folders()
            .into_iter()
            .map(|folder| Source {
                here: folder.path.is_dir(),
                files: files(&folder),
                folder,
            })
            .collect()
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

fn find_videos(folder: &Folder, pictures: &mut Pictures, videos: &mut Vec<Video>) {
    let Folder { path: root, kind } = folder;
    for found in scan::videos(root) {
        let (poster, background) = match tell(*kind, root, &found.path) {
            None => continue,
            Some(Guess::Clip) => (None, None),
            Some(Guess::Film { .. }) => pictures.of_film(root, &found.path),
            Some(Guess::Episode { .. }) => pictures.of_series(root, &found.path),
        };
        videos.push(Video {
            root: root.clone(),
            kind: *kind,
            path: found.path,
            size: found.size,
            modified: found.modified,
            poster,
            background,
        });
    }
}

/// What a video is, in a folder the user said has this `kind` of them; none for
/// what only comes with a film (its trailer, a sample).
fn tell(kind: Kind, root: &Path, path: &Path) -> Option<Guess> {
    match kind {
        Kind::Films => film_in(root, path),
        Kind::Series => episode_in(root, path),
        Kind::Videos | Kind::Music => Some(Guess::Clip),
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
            ("The Matrix (1999)/Extras/Making of.mkv", 3),
            ("Klopka.avi", 3),
            ("recorded/20261113_074619.mp4", 3),
            ("recorded/2/20261113_074620.mp4", 3),
        ] {
            let path = videos.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, vec![0; size]).unwrap();
        }
        let open = || MediaLibrary::open(&root.join("data"), &root.join("cache"));
        let media = open();
        media.look();
        assert!(media.library().sources.is_empty());

        let folder = Folder {
            path: videos.clone(),
            kind: Kind::Films,
        };
        media.add_folder(folder.clone()).unwrap();
        // Within the other, and told apart from it.
        let recorded = Folder {
            path: videos.join("recorded"),
            kind: Kind::Videos,
        };
        media.add_folder(recorded.clone()).unwrap();
        media.look();
        let library = media.library();

        let films: Vec<_> = library
            .films
            .iter()
            .map(|film| (film.title.as_str(), film.poster.len()))
            .collect();
        assert_eq!(films, [("Heat", 1), ("Klopka", 0), ("The Matrix", 1)]);
        assert!(library.films[2].path.ends_with("The.Matrix.1999.1080p.mkv"));
        assert_eq!(library.series.len(), 1);
        assert_eq!(library.series[0].poster.len(), 1);
        let numbers: Vec<Vec<_>> = library.series[0]
            .seasons
            .iter()
            .map(|season| season.episodes.iter().map(|one| one.number).collect())
            .collect();
        assert_eq!(numbers, [vec![1, 2], vec![1]]);
        assert_eq!(library.clips.len(), 2);

        // Hidden, one by one and by the folder, and shown again.
        let heat = Hidden {
            kind: Kind::Films,
            key: library.films[0].id.clone(),
            name: "Heat".to_owned(),
        };
        let inner = Hidden {
            kind: Kind::Videos,
            key: videos.join("recorded/2").to_string_lossy().into_owned(),
            name: "2".to_owned(),
        };
        media.hide(heat.clone()).unwrap();
        media.hide(inner).unwrap();
        let fewer = open().library();
        assert_eq!((fewer.films.len(), fewer.clips.len()), (2, 1));
        media.unhide(&heat).unwrap();
        assert_eq!(media.library().films.len(), 3);

        // Known again without looking; still known while its disk is away; gone with its folder.
        let again = open();
        assert_eq!(again.library().films.len(), 3);
        let away = root.join("away");
        fs::rename(&videos, &away).unwrap();
        again.look();
        let library = again.library();
        assert_eq!(library.films.len(), 3);
        assert!(!library.sources[0].here && library.sources[0].files > 0);
        fs::rename(&away, &videos).unwrap();
        again.remove_folder(&folder).unwrap();
        again.look();
        assert_eq!(again.library().films.len(), 0);
        assert_eq!(open().folders(), [recorded]);
        fs::remove_dir_all(root).unwrap();
    }
}
