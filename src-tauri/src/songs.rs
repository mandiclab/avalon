//! The user's songs: played by avalon's own engine, and what each looks like as
//! sound: its picture, made once and kept, and where its sound stops, by which a
//! FLAC made from an MP3 is known.

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
    sync::{
        Mutex, MutexGuard, OnceLock, PoisonError,
        atomic::{AtomicBool, AtomicU32, Ordering},
    },
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use avalon_audio::{
    engine::{Cue, Engine, Order},
    meters::{Reading, Watching},
    output,
    spectrum::{self, Loudness, Picture},
};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State, ipc::Channel};

use crate::{
    commands::{CommandError, CommandResult},
    remote_images::cache_file_name,
};

/// Pictures kept, of some 350 KB each; one of a song not heard for long is made again.
const MOST_PICTURES: usize = 300;
/// Found while looking through all of them, kept this many at a time.
const TOGETHER: usize = 20;
/// Between one song and the next, so the computer has room for everything else.
const REST: Duration = Duration::from_millis(150);

#[derive(Clone, Copy, Serialize, Deserialize)]
struct Known {
    /// When its file was last changed.
    modified: u64,
    /// In Hz; none: the sound fades out by itself, as music does.
    cliff: Option<u32>,
    loudness: Option<Loudness>,
}

pub struct Songs {
    /// There from the first song on.
    engine: OnceLock<Engine>,
    /// Every song is to be as loud as the others.
    level: AtomicBool,
    /// The song on now, and the one after it.
    cued: Mutex<[Option<PathBuf>; 2]>,
    /// The instruments are on the screen.
    watching: Mutex<Option<Watching>>,
    pictures: PathBuf,
    file: PathBuf,
    known: Mutex<Option<HashMap<PathBuf, Known>>>,
    /// One song at a time is looked at.
    looking: Mutex<()>,
    /// How many wait for the picture of the song they show: the rest gives way.
    asked: AtomicU32,
    /// Who looks through the rest; another number, and the one before stops.
    turn: AtomicU32,
}

#[derive(Serialize)]
pub struct Sight {
    /// Grey, the highest pitch at its top.
    picture: PathBuf,
    /// The highest pitch in it, in Hz.
    top: u32,
    cliff: Option<u32>,
}

#[derive(Clone, Serialize)]
pub struct Found {
    file: PathBuf,
    cliff: Option<u32>,
}

impl Songs {
    pub fn new(app: &AppHandle) -> tauri::Result<Self> {
        let cache = app.path().app_cache_dir()?.join("media");
        Ok(Self {
            engine: OnceLock::new(),
            level: AtomicBool::new(false),
            cued: Mutex::default(),
            watching: Mutex::default(),
            pictures: cache.join("sound"),
            file: cache.join("sound.json"),
            known: Mutex::default(),
            looking: Mutex::default(),
            asked: AtomicU32::new(0),
            turn: AtomicU32::new(0),
        })
    }

    fn known<T>(&self, with: impl FnOnce(&mut HashMap<PathBuf, Known>) -> T) -> T {
        let mut known = lock(&self.known);
        with(known.get_or_insert_with(|| {
            let text = fs::read_to_string(&self.file).unwrap_or_default();
            serde_json::from_str(&text).unwrap_or_default()
        }))
    }

    /// A failed write only costs looking again.
    fn keep(&self) {
        let Ok(text) = self.known(|known| serde_json::to_string(known)) else {
            return;
        };
        let coming = self.file.with_extension("tmp");
        let _ = fs::write(&coming, text).and_then(|()| fs::rename(coming, &self.file));
    }

    fn sight(&self, song: &Path) -> Result<Sight, String> {
        let modified = modified(song).ok_or("the song is not there")?;
        let name = cache_file_name(&format!("{}|{modified}.png", song.display()));
        let file = self.pictures.join(name);
        let kept = || Picture::open(&file).ok();
        let picture = kept().map_or_else(
            || {
                let _one = lock(&self.looking);
                // Whoever was before may have made it.
                if let Some(picture) = kept() {
                    return Ok(picture);
                }
                let picture = spectrum::look(song, || false)?.ok_or("not looked at")?;
                fs::create_dir_all(&self.pictures)
                    .and_then(|()| picture.save(&file))
                    .map_err(|cause| cause.to_string())?;
                self.let_go_of_the_oldest();
                Ok::<_, String>(picture)
            },
            Ok,
        )?;
        let found = Known::of(&picture, modified);
        let cliff = found.cliff;
        let new = self.known(|known| known.insert(song.to_owned(), found).is_none());
        if new {
            self.keep();
        }
        Ok(Sight {
            picture: file,
            top: picture.top,
            cliff,
        })
    }

    fn let_go_of_the_oldest(&self) {
        let Ok(all) = fs::read_dir(&self.pictures) else {
            return;
        };
        let mut all: Vec<_> = all
            .flatten()
            .filter_map(|one| Some((one.metadata().ok()?.modified().ok()?, one.path())))
            .collect();
        all.sort_unstable_by(|one, other| other.cmp(one));
        for (_, picture) in all.iter().skip(MOST_PICTURES) {
            let _ = fs::remove_file(picture);
        }
    }

    /// Tells the engine how loud it is: at once if that is known, or as soon as it is.
    fn weigh(&self, app: &AppHandle, engine: &Engine, song: &Path) {
        let known = self.known(|known| known.get(song).copied());
        let same = known.filter(|known| Some(known.modified) == modified(song));
        let file = song.to_owned();
        if let Some(known) = same {
            let gain = known.loudness.map_or(1.0, Loudness::gain);
            return engine.order(Order::Loudness { file, gain });
        }
        let app = app.clone();
        tauri::async_runtime::spawn_blocking(move || {
            let songs = app.state::<Songs>();
            let _ = songs.sight(&file);
            let loudness = songs.known(|known| known.get(&file)?.loudness);
            if let (Some(loudness), Some(engine)) = (loudness, songs.engine.get()) {
                let gain = loudness.gain();
                engine.order(Order::Loudness { file, gain });
            }
        });
    }

    /// Looks at those it does not know, one after another, for as long as it is its turn.
    fn look_through(&self, songs: Vec<PathBuf>, turn: u32, found: impl Fn(Vec<Found>)) {
        let unknown = |song: &PathBuf| {
            let modified = modified(song)?;
            let same =
                self.known(|known| known.get(song).is_some_and(|one| one.modified == modified));
            (!same).then_some(modified)
        };
        let enough = || self.turn.load(Ordering::Relaxed) != turn;
        let mut news = Vec::new();
        for song in songs {
            let Some(modified) = unknown(&song) else {
                continue;
            };
            let gives_way = || enough() || self.asked.load(Ordering::Relaxed) > 0;
            let known = loop {
                if enough() {
                    break None;
                }
                let _one = lock(&self.looking);
                match spectrum::look(&song, gives_way) {
                    Ok(Some(picture)) => break Some(Known::of(&picture, modified)),
                    // It gave way: again, once the other has its picture.
                    Ok(None) => {}
                    // It cannot be read: nothing is known of it, and it is not asked about again.
                    Err(_) => {
                        break Some(Known {
                            modified,
                            cliff: None,
                            loudness: None,
                        });
                    }
                }
                drop(_one);
                std::thread::sleep(REST);
            };
            let Some(one) = known else { break };
            let cliff = one.cliff;
            self.known(|known| known.insert(song.clone(), one));
            news.push(Found { file: song, cliff });
            if news.len() == TOGETHER {
                self.keep();
                found(std::mem::take(&mut news));
            }
            std::thread::sleep(REST);
        }
        if !news.is_empty() {
            self.keep();
            found(news);
        }
    }
}

impl Known {
    fn of(picture: &Picture, modified: u64) -> Self {
        Self {
            modified,
            cliff: picture.cliff(),
            loudness: Some(picture.loudness),
        }
    }
}

fn modified(song: &Path) -> Option<u64> {
    let at: SystemTime = fs::metadata(song).ok()?.modified().ok()?;
    Some(at.duration_since(UNIX_EPOCH).ok()?.as_secs())
}

fn lock<T>(one: &Mutex<T>) -> MutexGuard<'_, T> {
    one.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Tells the engine what to do; what becomes of it comes back as "song-told".
#[tauri::command]
pub fn song_order(app: AppHandle, songs: State<'_, Songs>, order: Order) {
    let engine = songs.engine.get_or_init(|| {
        let app = app.clone();
        Engine::new(output::of_this_computer(), move |told| {
            let _ = app.emit_to("main", "song-told", told);
        })
    });
    let mut cued = lock(&songs.cued);
    match &order {
        Order::Play { song, .. } => *cued = [Some(song.file.clone()), None],
        Order::Next { song } => cued[1] = song.as_ref().map(|Cue { file, .. }| file.clone()),
        Order::Want { want } => songs.level.store(want.level, Ordering::Relaxed),
        _ => {}
    }
    let named = matches!(
        order,
        Order::Play { .. } | Order::Next { .. } | Order::Want { .. }
    );
    if named && songs.level.load(Ordering::Relaxed) {
        for file in cued.iter().flatten() {
            songs.weigh(&app, engine, file);
        }
    }
    engine.order(order);
}

/// What the instruments show, so many times a second, until `song_meters_rest`.
#[tauri::command]
pub fn song_meters(songs: State<'_, Songs>, times: u32, shown: Channel<Reading>) {
    let watching = songs.engine.get().map(|engine| {
        engine.watch(times, move |reading| {
            let _ = shown.send(reading);
        })
    });
    *lock(&songs.watching) = watching;
}

#[tauri::command]
pub fn song_meters_rest(songs: State<'_, Songs>) {
    *lock(&songs.watching) = None;
}

/// The picture of a song, made now if there is none yet.
#[tauri::command]
pub async fn song_sight(app: AppHandle, file: PathBuf) -> CommandResult<Sight> {
    let task = move || {
        let songs = app.state::<Songs>();
        songs.asked.fetch_add(1, Ordering::Relaxed);
        let sight = songs.sight(&file);
        songs.asked.fetch_sub(1, Ordering::Relaxed);
        let scope = app.asset_protocol_scope();
        scope
            .allow_directory(&songs.pictures, false)
            .map_err(|cause| cause.to_string())?;
        sight
    };
    let sight = tauri::async_runtime::spawn_blocking(task).await;
    sight
        .map_err(|cause| CommandError::from(cause.to_string()))?
        .map_err(CommandError::from)
}

/// Where the sound of each of these stops: what is known at once, then the
/// others as they are looked at, until `song_cliffs_rest`.
#[tauri::command]
pub async fn song_cliffs(app: AppHandle, files: Vec<PathBuf>, found: Channel<Vec<Found>>) {
    let task = move || {
        let songs = app.state::<Songs>();
        let known = songs.known(|known| {
            let here = files.iter().filter_map(|file| {
                let cliff = known.get(file)?.cliff;
                Some(Found {
                    file: file.clone(),
                    cliff,
                })
            });
            here.collect::<Vec<_>>()
        });
        let _ = found.send(known);
        let turn = songs.turn.fetch_add(1, Ordering::Relaxed) + 1;
        songs.look_through(files, turn, |news| {
            let _ = found.send(news);
        });
    };
    let _ = tauri::async_runtime::spawn_blocking(task).await;
}

/// Nobody waits for them any more, or a game is starting.
#[tauri::command]
pub fn song_cliffs_rest(songs: State<'_, Songs>) {
    songs.turn.fetch_add(1, Ordering::Relaxed);
}
