//! The film on Windows: VLC's engine in a black window under avalon's. Its
//! window lives on the main thread; the engine is spoken to from any other, as
//! it waits for that window when it stops.

use std::{
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, PoisonError},
    thread,
    time::{Duration, Instant},
};

use avalon_media::{Heard, legacy_encoding};
use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};
use windows::Win32::{
    Foundation::{HWND, RECT},
    System::Power::{
        ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, SetThreadExecutionState,
    },
    UI::WindowsAndMessaging::{DestroyWindow, GetClientRect},
};

use super::{
    Control, LABEL, Start,
    vlc::{self, Doing, Film, is_here},
};
use crate::{
    commands::{CommandError, CommandResult},
    layers,
    media::Media,
};

/// How often the engine is asked how far it is.
const LOOK: Duration = Duration::from_millis(250);
/// And how often that is written down.
const NOTE: Duration = Duration::from_secs(10);
/// Less than this before where it was left, to find one's way back into it.
const REWIND_S: f64 = 4.0;

struct Show {
    id: u32,
    film: Film,
    path: PathBuf,
    volume: f64,
    /// How long it is, in seconds: once it is over the engine no longer knows.
    duration: f64,
}

/// The window the film is in: made and destroyed by the main thread only.
#[derive(Clone, Copy)]
struct Frame(HWND);

// SAFETY: a window's handle is only a number; what must be done on its own thread is.
unsafe impl Send for Frame {}

impl Frame {
    const fn window(self) -> HWND {
        self.0
    }
}

#[derive(Default)]
struct Stage {
    frame: Option<Frame>,
    show: Option<Show>,
    last_id: u32,
}

static STAGE: Mutex<Stage> = Mutex::new(Stage {
    frame: None,
    show: None,
    last_id: 0,
});

fn stage() -> MutexGuard<'static, Stage> {
    STAGE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What the window over the film is told.
#[derive(Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
struct FilmState {
    path: PathBuf,
    phase: &'static str,
    position: f64,
    duration: f64,
    audio: Tracks,
    subtitles: Tracks,
}

#[derive(Clone, PartialEq, Serialize)]
struct Tracks {
    /// -1: none.
    chosen: i32,
    all: Vec<Track>,
}

#[derive(Clone, PartialEq, Serialize)]
struct Track {
    id: i32,
    name: String,
}

impl From<(i32, Vec<(i32, String)>)> for Tracks {
    fn from((chosen, all): (i32, Vec<(i32, String)>)) -> Self {
        let all = all.into_iter().map(|(id, name)| Track { id, name });
        Self {
            chosen,
            all: all.collect(),
        }
    }
}

/// Every film plays in avalon.
pub fn elsewhere(_film: &Path) -> bool {
    false
}

/// Whether there is an engine to play it with.
pub fn ready() -> bool {
    is_here()
}

pub fn listens() -> bool {
    is_here()
}

pub fn listen(path: &Path, workshop: &Path, stop: impl Fn() -> bool) -> Heard {
    vlc::listen(path, workshop, stop)
}

pub fn begin(app: &AppHandle, path: &Path, start: Start) -> CommandResult<()> {
    stop(app);
    let current = stage().frame;
    let frame = match current {
        Some(frame) => frame,
        None => {
            let handle = app.clone();
            let frame = layers::on_main(app, move || {
                layers::make_under(&handle, LABEL).map(|under| Frame(under.window))
            })?
            .map_err(|e| CommandError::from(e.message()))?;
            stage().frame = Some(frame);
            frame
        }
    };
    let left = || {
        app.state::<Media>()
            .library()
            .watched(path)
            .filter(|_| !start.anew)
            .map_or(0.0, |watched| (watched.position - REWIND_S).max(0.0))
    };
    let from = start.from.unwrap_or_else(left);
    let film = Film::play(
        path,
        frame.window(),
        from,
        start.subtitles,
        legacy_encoding(path),
    )
    .ok_or_else(|| CommandError::from("VLC could not open this file".to_owned()))?;
    film.volume(start.volume);

    let mut stage = stage();
    stage.last_id += 1;
    let id = stage.last_id;
    stage.show = Some(Show {
        id,
        film,
        path: path.to_owned(),
        volume: start.volume,
        duration: 0.0,
    });
    drop(stage);
    let app = app.clone();
    thread::spawn(move || follow(&app, id));
    Ok(())
}

pub fn control(control: &Control) {
    let mut stage = stage();
    let screen = stage.frame.map(size).unwrap_or_default();
    let Some(show) = &mut stage.show else { return };
    match *control {
        Control::Pause(paused) => show.film.pause(paused),
        Control::Seek(to) => show.film.seek(to.max(0.0)),
        Control::Volume(level) => {
            show.volume = level;
            show.film.volume(level);
        }
        Control::Audio(track) => show.film.set_audio(track),
        Control::Subtitles(track) => show.film.set_subtitles(track),
        Control::SubtitleDelay(seconds) => show.film.subtitle_delay(seconds),
        Control::AudioDelay(seconds) => show.film.audio_delay(seconds),
        Control::Speed(times) => show.film.speed(times.clamp(0.25, 4.0)),
        Control::Picture(picture) => show.film.picture(picture, screen),
    }
}

fn size(frame: Frame) -> (i32, i32) {
    let mut area = RECT::default();
    // SAFETY: only reads how large the window is; one that is gone has no size.
    let _ = unsafe { GetClientRect(frame.window(), &mut area) };
    (area.right.max(1), area.bottom.max(1))
}

/// The film goes, and its window with it.
pub fn end(app: &AppHandle) {
    stop(app);
    let frame = stage().frame.take();
    if let Some(frame) = frame {
        let _ = layers::on_main(app, move || {
            // SAFETY: made on this thread, and the engine has let go of it.
            let _ = unsafe { DestroyWindow(frame.window()) };
        });
    }
}

fn stop(app: &AppHandle) {
    // Let go of first: the engine takes its time to stop.
    let show = stage().show.take();
    if let Some(show) = show {
        note(app, &show);
    }
}

fn note(app: &AppHandle, show: &Show) {
    let position = match show.film.doing() {
        Doing::Ended => show.duration,
        Doing::Failed | Doing::Opening => return,
        _ => show.film.position(),
    };
    if show.duration > 0.0 {
        app.state::<Media>()
            .library()
            .note(&show.path, position, show.duration);
    }
}

/// Tells the window over the film how it goes, until it is over or another one is on.
fn follow(app: &AppHandle, id: u32) {
    let mut told = None;
    let mut noted = Instant::now();
    let mut awake = false;
    loop {
        let state = {
            let mut stage = stage();
            let Some(show) = stage.show.as_mut().filter(|show| show.id == id) else {
                break;
            };
            show.duration = show.film.duration().max(show.duration);
            let doing = show.film.doing();
            if told.is_none() && doing == Doing::Playing {
                // Before there is sound, the engine may not have heard how loud it is to be.
                show.film.volume(show.volume);
            }
            if noted.elapsed() >= NOTE && doing == Doing::Playing {
                noted = Instant::now();
                note(app, show);
            }
            state_of(show, doing)
        };
        let playing = state.phase == "playing";
        if playing != awake {
            awake = playing;
            stay_awake(awake);
        }
        let over = matches!(state.phase, "ended" | "failed");
        if told.as_ref() != Some(&state) {
            let _ = app.emit_to(LABEL, "film-state", state.clone());
            if state.phase != "opening" {
                told = Some(state);
            }
        }
        if over {
            break;
        }
        thread::sleep(LOOK);
    }
    if awake {
        stay_awake(false);
    }
}

fn state_of(show: &Show, doing: Doing) -> FilmState {
    FilmState {
        path: show.path.clone(),
        phase: match doing {
            Doing::Opening => "opening",
            Doing::Playing => "playing",
            Doing::Paused => "paused",
            Doing::Ended => "ended",
            Doing::Failed => "failed",
        },
        position: show.film.position(),
        duration: show.duration,
        audio: show.film.audio().into(),
        subtitles: show.film.subtitles().into(),
    }
}

/// The screen does not go dark in the middle of a film. Holds for the thread that asks.
fn stay_awake(on: bool) {
    let needed = if on {
        ES_CONTINUOUS | ES_DISPLAY_REQUIRED | ES_SYSTEM_REQUIRED
    } else {
        ES_CONTINUOUS
    };
    // SAFETY: only says what is needed.
    unsafe { SetThreadExecutionState(needed) };
}
