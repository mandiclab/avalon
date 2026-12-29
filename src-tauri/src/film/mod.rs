//! Films: played by VLC's engine, shown as everything else in avalon.
//!
//! As with the browser, one window is over another (`layers.rs`): under, VLC
//! draws the film (`player.rs`); over it, avalon's see-through window
//! (`ui/src/lib/film/Film.svelte`) has the timeline, the menu and the focus.
//!
//! The engine is the one of the VLC on this computer. avalon carries none, so
//! without VLC it says so and shows where to get it.

#[cfg(windows)]
mod player;
#[cfg(not(windows))]
#[path = "elsewhere.rs"]
mod player;
#[cfg(windows)]
mod vlc;

use std::{
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
};

use avalon_media::Heard;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State};

use crate::{
    browser,
    commands::{CommandError, CommandResult},
    layers,
};

/// The window over the film.
pub const LABEL: &str = "film";
const VLC_PAGE: &str = "https://www.videolan.org/vlc/";

/// One film, or one episode, as the window over it calls it.
#[derive(Clone, Deserialize, Serialize)]
pub struct Showing {
    path: PathBuf,
    title: String,
    /// Under the title: the year, or which episode it is.
    line: String,
}

/// What is to be shown: one after another, from the `at`th.
#[derive(Clone, Deserialize, Serialize)]
pub struct Programme {
    films: Vec<Showing>,
    at: usize,
    /// Not from where it was left.
    anew: bool,
}

/// What was asked for last: a window only just made was not there to hear it.
#[derive(Default)]
pub struct Asked(Mutex<Option<Programme>>);

#[derive(Clone, Copy, Deserialize)]
pub struct Start {
    /// From the beginning, wherever it was left.
    pub anew: bool,
    /// From this many seconds into it, instead.
    pub from: Option<f64>,
    pub subtitles: Subtitles,
    /// 0 to 1.
    pub volume: f64,
}

/// How subtitles look.
#[derive(Clone, Copy, Deserialize)]
pub struct Subtitles {
    /// In percent of the engine's own.
    pub size: u16,
    /// On a dark ground.
    pub ground: bool,
}

/// How a picture of another shape than the screen is put on it.
#[derive(Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Picture {
    /// All of it, with bars where it does not reach.
    Whole,
    /// Over the whole screen; what does not fit is cut off.
    Fill,
    /// Over the whole screen, out of its shape.
    Stretch,
}

#[derive(Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "camelCase")]
pub enum Control {
    Pause(bool),
    /// To this many seconds.
    Seek(f64),
    /// 0 to 1.
    Volume(f64),
    /// A track of the film's, by its number; -1 for none.
    Audio(i32),
    Subtitles(i32),
    /// How many seconds later the subtitles come, or the sound.
    SubtitleDelay(f64),
    AudioDelay(f64),
    /// 1 as it was made.
    Speed(f64),
    Picture(Picture),
}

/// Brings the window over avalon and has it show the film. False: there is
/// nothing on this computer to play it with.
#[tauri::command(async)]
pub fn film_open(
    app: AppHandle,
    asked: State<'_, Asked>,
    programme: Programme,
) -> CommandResult<bool> {
    let Some(film) = programme.films.get(programme.at) else {
        return Err(CommandError::from("There is nothing to play".to_owned()));
    };
    if !film.path.is_file() {
        return Err(CommandError::from(
            "The file is no longer there. Is its disk connected?".to_owned(),
        ));
    }
    if !player::ready() {
        return Ok(false);
    }
    if player::elsewhere(&film.path) {
        return Ok(true);
    }
    *asked.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(programme);
    let window = layers::bring(&app, LABEL).map_err(|e| CommandError::from(e.to_string()))?;
    window
        .emit_to(LABEL, "film-open", ())
        .map_err(|e| CommandError::from(e.to_string()))?;
    Ok(true)
}

/// Where VLC is to be had, in the user's own browser: avalon's downloads nothing.
#[tauri::command(async)]
pub fn film_get_player() -> CommandResult<()> {
    open::that_detached(VLC_PAGE).map_err(|e| CommandError::from(e.to_string()))
}

/// What the window is to show; asked by it once it hears.
#[tauri::command]
pub fn film_asked(asked: State<'_, Asked>) -> Option<Programme> {
    asked
        .0
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take()
}

/// The window covers avalon (or the film before): the film comes up behind it and avalon rests.
#[tauri::command(async)]
pub fn film_begin(app: AppHandle, path: PathBuf, start: Start) -> CommandResult<()> {
    player::begin(&app, Path::new(&path), start)?;
    browser::hush(&app, browser::Hush::Film, true);
    layers::rest(&app);
    Ok(())
}

#[tauri::command(async)]
pub fn film_control(control: Control) {
    player::control(&control);
}

/// The window covers the film again: it goes, and avalon wakes behind it.
#[tauri::command(async)]
pub fn film_end(app: AppHandle) {
    player::end(&app);
    browser::hush(&app, browser::Hush::Film, false);
    layers::wake(&app);
}

/// The sound of the beginning of an episode, for its titles to be found in it.
/// Cut short as soon as `stop` says so.
pub fn listen(path: &Path, workshop: &Path, stop: impl Fn() -> bool) -> Heard {
    player::listen(path, workshop, stop)
}

/// Whether avalon can hear what is in a film here.
pub fn listens() -> bool {
    player::listens()
}

/// The window has faded away: avalon has the front.
#[tauri::command(async)]
pub fn film_hide(app: AppHandle) {
    layers::leave(&app, LABEL);
}
