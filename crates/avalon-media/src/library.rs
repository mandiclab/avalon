//! All of it together: the folders, what was found in them, what is known of it
//! and how far it was watched.

use std::{
    cmp::Reverse,
    collections::{BTreeMap, HashMap},
    io,
    ops::Range,
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, PoisonError},
};

use avalon_core::Image;
use serde::{Deserialize, Serialize};

use crate::{
    About, Album, Watched,
    details::{Abouts, Asked, Sort},
    intros::Sight,
    kept,
    music::Index,
    name::{Guess, comparable, either_in, episode_in, film_in},
    pictures::Pictures,
    scan::{self, Found},
    tickets::{Ticket, Tickets},
    watched::{Diary, now},
};

/// A part of Media, and what the user says is in the folders they added to it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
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

/// The folders of each part: its own, so what is in one shows only there.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Folders {
    films: Vec<PathBuf>,
    series: Vec<PathBuf>,
    music: Vec<PathBuf>,
    videos: Vec<PathBuf>,
}

impl Folders {
    fn of(&mut self, kind: Kind) -> &mut Vec<PathBuf> {
        match kind {
            Kind::Films => &mut self.films,
            Kind::Series => &mut self.series,
            Kind::Music => &mut self.music,
            Kind::Videos => &mut self.videos,
        }
    }

    fn add(&mut self, Folder { path, kind }: Folder) {
        let own = self.of(kind);
        if !own.contains(&path) {
            own.push(path);
        }
    }

    fn all(&self) -> Vec<Folder> {
        let folders = |kind, paths: &[PathBuf]| {
            let folder = |path: &PathBuf| Folder {
                path: path.clone(),
                kind,
            };
            paths.iter().map(folder).collect::<Vec<_>>()
        };
        [
            folders(Kind::Films, &self.films),
            folders(Kind::Series, &self.series),
            folders(Kind::Music, &self.music),
            folders(Kind::Videos, &self.videos),
        ]
        .concat()
    }

    /// Films and series are together in it, and each part takes its own.
    fn is_mixed(&self, root: &PathBuf) -> bool {
        self.films.contains(root) && self.series.contains(root)
    }

    /// What a video is; none for what only comes with a film (its trailer, a sample).
    fn tell(
        &self,
        Video {
            kind, root, path, ..
        }: &Video,
    ) -> Option<Guess> {
        self.tell_in(*kind, root, path)
    }

    fn tell_in(&self, kind: Kind, root: &PathBuf, path: &Path) -> Option<Guess> {
        match kind {
            Kind::Films | Kind::Series if self.is_mixed(root) => either_in(root, path),
            Kind::Films => film_in(root, path),
            Kind::Series => episode_in(root, path),
            Kind::Videos | Kind::Music => Some(Guess::Clip),
        }
    }

    /// Until 3.0.0-beta they were one list, and the episodes in a folder of
    /// films were shown among the series, as were the films in one of series.
    /// So that those are not gone, such a folder is now in both parts.
    fn from_one_list(list: Vec<Folder>, videos: &mut Vec<Video>) -> Self {
        let mut folders = Self::default();
        for folder in list {
            folders.add(folder);
        }
        let elsewhere: Vec<Video> = videos
            .iter()
            .filter_map(|video| {
                let kind = part_of(&folders.tell(video)?);
                (kind != video.kind && kind != Kind::Videos).then(|| Video {
                    kind,
                    ..video.clone()
                })
            })
            .collect();
        for Video { root, kind, .. } in &elsewhere {
            folders.add(Folder {
                path: root.clone(),
                kind: *kind,
            });
        }
        videos.extend(elsewhere);
        folders
    }
}

/// A folder of the user's, and how it is with it.
#[derive(Debug, Serialize)]
pub struct Source {
    #[serde(flatten)]
    pub folder: Folder,
    /// It can be reached; otherwise its disk is not connected.
    pub here: bool,
    /// Files found in it that its part shows.
    pub files: usize,
    /// Those that are not for its part, and so are not shown: episodes among
    /// films, or what is no episode among series.
    pub others: usize,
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

/// A video, as it was found for one part; there is one for each its folder is in.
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

impl Video {
    fn is_in(&self, folder: &Folder) -> bool {
        self.kind == folder.kind && self.root == folder.path
    }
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
    folders: Mutex<Folders>,
    folders_file: PathBuf,
    hidden: Mutex<Vec<Hidden>>,
    hidden_file: PathBuf,
    videos: Mutex<Vec<Video>>,
    videos_file: PathBuf,
    songs: Mutex<Index>,
    covers: PathBuf,
    abouts: Abouts,
    diary: Mutex<Diary>,
    tickets: Mutex<Tickets>,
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
        let mut videos = kept::read(&videos_file).unwrap_or_default();
        let folders = kept::read(&folders_file).unwrap_or_else(|| {
            let Some(list) = kept::read(&folders_file) else {
                return Folders::default();
            };
            let folders = Folders::from_one_list(list, &mut videos);
            // The videos first, for it is told by them; a failed write only costs doing this again.
            let _ = kept::write(&videos_file, &videos)
                .and_then(|()| kept::write(&folders_file, &folders));
            folders
        });
        Self {
            folders: Mutex::new(folders),
            folders_file,
            hidden: Mutex::new(kept::read(&hidden_file).unwrap_or_default()),
            hidden_file,
            videos: Mutex::new(videos),
            videos_file,
            songs: Mutex::new(Index::open(cache.join("songs.json"), covers.clone())),
            covers,
            abouts: Abouts::open(cache.join("about.json")),
            diary: Mutex::new(Diary::open(data.join("watched.json"))),
            tickets: Mutex::new(Tickets::open(data.join("tickets.json"))),
            looking: Mutex::new(()),
        }
    }

    /// Where the covers of the songs are.
    pub fn covers(&self) -> &Path {
        &self.covers
    }

    pub fn folders(&self) -> Vec<Folder> {
        lock(&self.folders).all()
    }

    /// One folder can be in several parts; each shows of it what is its own.
    pub fn add_folders(&self, added: Vec<Folder>) -> io::Result<()> {
        let mut folders = lock(&self.folders);
        for folder in added {
            folders.add(folder);
        }
        kept::write(&self.folders_file, &*folders)
    }

    /// That part no longer looks in it; the folder itself is not touched.
    pub fn remove_folder(&self, folder: &Folder) -> io::Result<()> {
        let mut folders = lock(&self.folders);
        folders.of(folder.kind).retain(|path| *path != folder.path);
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
        let folders = lock(&self.folders).clone();
        let (music, films): (Vec<_>, Vec<_>) = folders
            .all()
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
                find_videos(&folders, folder, &mut pictures, &mut videos);
            } else {
                let before = lock(&self.videos);
                videos.extend(before.iter().filter(|one| one.is_in(folder)).cloned());
            }
        }
        innermost(&mut videos);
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
        if lock(&self.diary).note(film, position, duration) {
            self.give_ticket(film);
        }
    }

    /// Of a film only: an episode, or a video of the user's own, has none.
    fn give_ticket(&self, path: &Path) {
        let films = self.library().films;
        let Some(film) = films.into_iter().find(|film| film.path == path) else {
            return;
        };
        let title = (film.about.map(|about| about.title)).filter(|title| !title.is_empty());
        lock(&self.tickets).give(Ticket {
            number: 0,
            film: film.path,
            title: title.unwrap_or(film.title),
            year: film.year,
            poster: film.poster,
            at: now(),
        });
    }

    pub fn tickets(&self) -> Vec<Ticket> {
        lock(&self.tickets).all()
    }

    pub fn throw_ticket_away(&self, number: u32) {
        lock(&self.tickets).throw_away(number);
    }

    /// The user says whether they have seen them.
    pub fn mark(&self, films: &[PathBuf], seen: bool) {
        lock(&self.diary).mark(films, seen);
    }

    /// The episodes whose titles are to be looked for, a season each: of every
    /// series being watched those around the last one seen, the series watched
    /// last first. The rest of the disk is left in peace.
    pub fn being_watched(&self) -> Vec<Vec<Sight>> {
        let watched = |episode: &Episode| episode.watched.map_or(0, |watched| watched.at);
        let last = |season: &Season| season.episodes.iter().map(watched).max().unwrap_or(0);
        let mut seasons: Vec<Season> = (self.library().series.into_iter())
            .filter_map(|one| one.seasons.into_iter().max_by_key(last))
            .filter(|season| last(season) > 0)
            .collect();
        seasons.sort_by_key(|season| Reverse(last(season)));
        let files: HashMap<PathBuf, (u64, u64)> = lock(&self.videos)
            .iter()
            .map(|video| (video.path.clone(), (video.size, video.modified)))
            .collect();
        let sight = |episode: &Episode| {
            let &(size, modified) = files.get(&episode.path)?;
            episode.path.is_file().then(|| Sight {
                path: episode.path.clone(),
                size,
                modified,
            })
        };
        seasons
            .iter()
            .map(|Season { episodes, .. }| {
                let when: Vec<u64> = episodes.iter().map(watched).collect();
                episodes[around_last(&when)]
                    .iter()
                    .filter_map(sight)
                    .collect()
            })
            .collect()
    }

    /// Everything as it was last found; the disk is not looked through.
    pub fn library(&self) -> Library {
        let mut films = Films::default();
        let mut series = AllSeries::default();
        let mut clips = Vec::new();
        let folders = lock(&self.folders).clone();
        for video in lock(&self.videos).iter() {
            // What is not for this part shows only where its folder was added for it.
            let Some(told) = folders
                .tell(video)
                .filter(|told| part_of(told) == video.kind)
            else {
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
        let folders = lock(&self.folders).clone();
        let files = |folder: &Folder| {
            if folder.kind == Kind::Music {
                return (lock(&self.songs).within(&folder.path).len(), 0);
            }
            let videos = lock(&self.videos);
            let (own, others): (Vec<_>, Vec<_>) = videos
                .iter()
                .filter(|video| video.is_in(folder))
                .filter_map(|video| folders.tell(video))
                .partition(|told| part_of(told) == folder.kind);
            // In a mixed one the others are in their own part.
            let left_out = !folders.is_mixed(&folder.path);
            (own.len(), if left_out { others.len() } else { 0 })
        };
        let source = |folder: Folder| {
            let (files, others) = files(&folder);
            Source {
                here: folder.path.is_dir(),
                files,
                others,
                folder,
            }
        };
        folders.all().into_iter().map(source).collect()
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

fn find_videos(
    folders: &Folders,
    folder: &Folder,
    pictures: &mut Pictures,
    videos: &mut Vec<Video>,
) {
    let Folder { path: root, kind } = folder;
    for found in scan::videos(root) {
        let (poster, background) = match folders.tell_in(*kind, root, &found.path) {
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

/// One in a folder that is within another is only in the parts the inner of them is in.
fn innermost(videos: &mut Vec<Video>) {
    let length = |video: &Video| video.root.as_os_str().len();
    let mut inner: HashMap<PathBuf, usize> = HashMap::new();
    for video in videos.iter() {
        let longest = inner.entry(video.path.clone()).or_default();
        *longest = length(video).max(*longest);
    }
    videos.retain(|video| length(video) == inner[&video.path]);
    videos.sort_by(|a, b| (&a.path, a.kind).cmp(&(&b.path, b.kind)));
}

/// The part of Media that shows it.
fn part_of(told: &Guess) -> Kind {
    match told {
        Guess::Film { .. } => Kind::Films,
        Guess::Episode { .. } => Kind::Series,
        Guess::Clip => Kind::Videos,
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

/// Of a season's episodes, by when each was watched (0: never), the one watched
/// last with the one before it and the two to come.
fn around_last(when: &[u64]) -> Range<usize> {
    let last = (0..when.len()).max_by_key(|&at| when[at]).unwrap_or(0);
    last.saturating_sub(1)..(last + 3).min(when.len())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn titles_are_looked_for_around_the_last_episode_seen() {
        assert_eq!(around_last(&[0, 5, 9, 0, 0, 0]), 1..5);
        assert_eq!(around_last(&[9, 0, 0, 0]), 0..3);
        assert_eq!(around_last(&[1, 2, 3]), 1..3);
        assert_eq!(around_last(&[]), 0..0);
    }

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
        media.add_folders(vec![folder.clone()]).unwrap();
        // Within the other, and told apart from it.
        let recorded = Folder {
            path: videos.join("recorded"),
            kind: Kind::Videos,
        };
        media.add_folders(vec![recorded.clone()]).unwrap();
        media.look();
        let library = media.library();

        let films: Vec<_> = library
            .films
            .iter()
            .map(|film| (film.title.as_str(), film.poster.len()))
            .collect();
        assert_eq!(films, [("Heat", 1), ("Klopka", 0), ("The Matrix", 1)]);
        assert!(library.films[2].path.ends_with("The.Matrix.1999.1080p.mkv"));
        // What is no film is only said of the folder, until it is a folder of series too.
        assert!(library.series.is_empty());
        let counts = |library: &Library| -> Vec<_> {
            let sources = library.sources.iter();
            sources.map(|one| (one.files, one.others)).collect()
        };
        assert_eq!(counts(&library), [(3, 3), (2, 0)]);
        let series = Folder {
            path: videos.clone(),
            kind: Kind::Series,
        };
        media.add_folders(vec![series.clone()]).unwrap();
        media.look();
        let library = media.library();
        assert_eq!(counts(&library), [(3, 0), (3, 0), (2, 0)]);
        assert_eq!(library.films.len(), 3);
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
        assert_eq!(again.library().series.len(), 1);
        assert_eq!(open().folders(), [series, recorded]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn one_list_of_folders_becomes_a_list_for_each_part() {
        let root = std::env::temp_dir().join(format!("avalon-one-list-{}", std::process::id()));
        let (data, cache) = (root.join("data"), root.join("cache"));
        let video = |root: &str, kind, path: &str| Video {
            root: root.into(),
            kind,
            path: Path::new(root).join(path),
            size: 1,
            modified: 1,
            poster: None,
            background: None,
        };
        let videos = [
            video("films", Kind::Films, "Heat (1995).mkv"),
            video("films", Kind::Films, "Dark S01E01.mkv"),
            video("series", Kind::Series, "Naruto/05.mkv"),
            video("series", Kind::Series, "Naruto/on the set.mkv"),
        ];
        kept::write(&cache.join("videos.json"), &videos).unwrap();
        let folder = |path: &str, kind| Folder {
            path: path.into(),
            kind,
        };
        let list = [
            folder("songs", Kind::Music),
            folder("films", Kind::Films),
            folder("series", Kind::Series),
        ];
        kept::write(&data.join("sources.json"), &list).unwrap();

        // The second time from what the first one wrote.
        for _ in 0..2 {
            let media = MediaLibrary::open(&data, &cache);
            assert_eq!(
                media.folders(),
                [
                    folder("films", Kind::Films),
                    folder("series", Kind::Series),
                    folder("films", Kind::Series),
                    folder("songs", Kind::Music),
                ]
            );
        }
        let media = MediaLibrary::open(&data, &cache);
        media.look();
        let library = media.library();
        assert_eq!((library.films.len(), library.series.len()), (1, 2));
        assert!(library.clips.is_empty());
        fs::remove_dir_all(root).unwrap();
    }
}
