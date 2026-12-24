//! The song on now, shown to the system: the play and skip keys of a keyboard,
//! a headset or a remote reach it, and it stands where the system shows what
//! is playing.

use std::{
    path::PathBuf,
    sync::{Mutex, PoisonError},
    time::Duration,
};

use serde::{Deserialize, Serialize};
use souvlaki::{
    MediaControlEvent, MediaControls, MediaMetadata, MediaPlayback, MediaPosition, PlatformConfig,
};
use tauri::{AppHandle, Emitter, Manager};

use crate::log;

#[derive(Default)]
pub struct Keys(Mutex<Option<Shown>>);

struct Shown {
    controls: MediaControls,
    song: Option<Song>,
}

#[derive(Clone, PartialEq, Deserialize)]
pub struct Song {
    title: String,
    artist: Option<String>,
    album: Option<String>,
    cover: Option<PathBuf>,
    /// In seconds.
    duration: Option<f64>,
}

#[derive(Deserialize)]
pub struct Going {
    song: Song,
    /// Seconds into it.
    position: f64,
    playing: bool,
}

/// What was pressed, as the interface's player takes it.
#[derive(Clone, Serialize)]
#[serde(tag = "action", rename_all = "lowercase")]
enum Pressed {
    Toggle,
    Resume,
    Pause,
    Next,
    Previous,
    Seek { position: f64 },
}

/// The user's song that is on; none: it is put away, and the keys are others'.
#[tauri::command]
pub fn song_shown(app: AppHandle, going: Option<Going>) {
    let shown = app.clone();
    // The system wants it from the thread of the window.
    let _ = app.run_on_main_thread(move || {
        if let Err(cause) = show(&shown, going) {
            log::note("media keys", cause);
        }
    });
}

fn show(app: &AppHandle, going: Option<Going>) -> Result<(), String> {
    let keys = app.state::<Keys>();
    let mut keys = keys.0.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(Going {
        song,
        position,
        playing,
    }) = going
    else {
        *keys = None;
        return Ok(());
    };
    let shown = match &mut *keys {
        Some(shown) => shown,
        none => none.insert(Shown {
            controls: begin(app)?,
            song: None,
        }),
    };
    let words = |cause: souvlaki::Error| format!("{cause:?}");
    if shown.song.as_ref() != Some(&song) {
        let cover = song
            .cover
            .as_ref()
            .map(|file| format!("file://{}", file.display()));
        let metadata = MediaMetadata {
            title: Some(&song.title),
            album: song.album.as_deref(),
            artist: song.artist.as_deref(),
            cover_url: cover.as_deref(),
            duration: seconds(song.duration),
        };
        let with_cover = shown.controls.set_metadata(metadata.clone());
        // A picture it cannot read is no reason to leave out the rest.
        with_cover
            .or_else(|_| {
                shown.controls.set_metadata(MediaMetadata {
                    cover_url: None,
                    ..metadata
                })
            })
            .map_err(words)?;
        shown.song = Some(song);
    }
    let progress = seconds(Some(position)).map(MediaPosition);
    let playback = if playing {
        MediaPlayback::Playing { progress }
    } else {
        MediaPlayback::Paused { progress }
    };
    shown.controls.set_playback(playback).map_err(words)
}

fn begin(app: &AppHandle) -> Result<MediaControls, String> {
    #[cfg(windows)]
    let hwnd = {
        let window = app.get_webview_window("main").ok_or("no window")?;
        Some(window.hwnd().map_err(|cause| cause.to_string())?.0)
    };
    #[cfg(not(windows))]
    let hwnd = None;
    let config = PlatformConfig {
        display_name: "avalon",
        dbus_name: "avalon",
        hwnd,
    };
    let mut controls = MediaControls::new(config).map_err(|cause| format!("{cause:?}"))?;
    let app = app.clone();
    controls
        .attach(move |event| {
            let pressed = match event {
                MediaControlEvent::Toggle => Pressed::Toggle,
                MediaControlEvent::Play => Pressed::Resume,
                MediaControlEvent::Pause | MediaControlEvent::Stop => Pressed::Pause,
                MediaControlEvent::Next => Pressed::Next,
                MediaControlEvent::Previous => Pressed::Previous,
                MediaControlEvent::SetPosition(MediaPosition(at)) => Pressed::Seek {
                    position: at.as_secs_f64(),
                },
                _ => return,
            };
            let _ = app.emit_to("main", "media-key", pressed);
        })
        .map_err(|cause| format!("{cause:?}"))?;
    Ok(controls)
}

fn seconds(number: Option<f64>) -> Option<Duration> {
    Duration::try_from_secs_f64(number?).ok()
}
