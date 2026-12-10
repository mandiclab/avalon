//! Starting a game the way a console does: avalon stays in front of
//! everything (Steam's own "starting" windows included) until the game itself
//! is running, then steps behind it. When the game has closed, avalon comes
//! back to the front.

use std::{
    sync::atomic::{AtomicU64, Ordering},
    thread,
    time::{Duration, Instant},
};

use avalon_core::GameId;
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};

use crate::{AppState, commands::CommandResult};

/// How often the store is asked whether the game runs yet, while starting...
const STARTING_POLL: Duration = Duration::from_millis(200);
/// ...and whether it still runs, while it is being played.
const PLAYING_POLL: Duration = Duration::from_secs(1);
/// A game not running by now is given up on: avalon lets go of the front, so
/// whatever Steam is showing (an update, a question) can be seen.
const GIVE_UP: Duration = Duration::from_secs(90);

/// Each start (or cancel) gets a new number; a watcher whose number is no
/// longer current stops.
static CURRENT: AtomicU64 = AtomicU64::new(0);

/// Starts an installed game and watches it start (`game-running`), fail to
/// start in time (`game-not-started`) and close again (`game-closed`).
#[tauri::command(async)]
pub fn start_game(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, AppState>,
    id: GameId,
) -> CommandResult<()> {
    let start = CURRENT.fetch_add(1, Ordering::SeqCst) + 1;
    let _ = window.set_always_on_top(true);
    if let Err(error) = state.catalog.launch(&id) {
        let _ = window.set_always_on_top(false);
        return Err(error.into());
    }
    thread::spawn(move || watch(app, window, id, start));
    Ok(())
}

/// Stops waiting for the game to start (B while starting): avalon lets go of
/// the front. The game may still start.
#[tauri::command]
pub fn stop_waiting(window: WebviewWindow) {
    CURRENT.fetch_add(1, Ordering::SeqCst);
    let _ = window.set_always_on_top(false);
}

fn watch(app: AppHandle, window: WebviewWindow, id: GameId, start: u64) {
    let current = || CURRENT.load(Ordering::SeqCst) == start;
    let running = || app.state::<AppState>().catalog.running().as_ref() == Some(&id);

    let since = Instant::now();
    while !running() {
        if !current() {
            return;
        }
        if since.elapsed() > GIVE_UP {
            let _ = window.set_always_on_top(false);
            let _ = app.emit("game-not-started", &id);
            return;
        }
        thread::sleep(STARTING_POLL);
    }
    if !current() {
        return;
    }
    let _ = window.set_always_on_top(false);
    send_behind(&window);
    let _ = app.emit("game-running", &id);

    while running() {
        if !current() {
            return;
        }
        thread::sleep(PLAYING_POLL);
    }
    if !current() {
        return;
    }
    let _ = window.unminimize();
    let _ = window.set_focus();
    let _ = app.emit("game-closed", &id);
}

/// Puts avalon behind every other window, so the game it was covering shows.
/// (Letting go of always-on-top alone leaves it above the game.)
#[cfg(windows)]
fn send_behind(window: &WebviewWindow) {
    use std::ffi::c_void;

    const HWND_BOTTOM: isize = 1;
    const SWP_NOSIZE: u32 = 0x0001;
    const SWP_NOMOVE: u32 = 0x0002;
    const SWP_NOACTIVATE: u32 = 0x0010;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn SetWindowPos(
            window: *mut c_void,
            after: *mut c_void,
            x: i32,
            y: i32,
            width: i32,
            height: i32,
            flags: u32,
        ) -> i32;
    }

    if let Ok(handle) = window.hwnd() {
        // SAFETY: a valid window handle and flags that only change the z-order.
        unsafe {
            SetWindowPos(
                handle.0,
                HWND_BOTTOM as *mut c_void,
                0,
                0,
                0,
                0,
                SWP_NOSIZE | SWP_NOMOVE | SWP_NOACTIVATE,
            );
        }
    }
}

#[cfg(not(windows))]
fn send_behind(_window: &WebviewWindow) {}
