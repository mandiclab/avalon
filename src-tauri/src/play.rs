//! Starting a game the way a console does: avalon stays in front of
//! everything (Steam's own "starting" windows and the game's launcher
//! included) for as long as the game takes to start; there is no time limit.
//! Once there is something of the game to see in its window, avalon hands it
//! the front and hides itself (hidden, it draws nothing). When the game has
//! closed, avalon comes back, in front.

use std::{
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use avalon_core::GameId;
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};

use crate::{
    AppState,
    commands::{CommandError, CommandResult},
    feed::{self, Feeds},
    front,
    game_window::{self, Found, Search},
    log, mouse, pause, stood,
};

/// How often the store is asked whether the game runs yet, while starting...
const STARTING_POLL: Duration = Duration::from_millis(200);
/// ...and whether it still runs, while it is being played.
const PLAYING_POLL: Duration = Duration::from_secs(1);
/// Once the game runs, its window is looked for this long; a game whose window
/// is not found by then (one that opens in a way avalon cannot see) is
/// stepped aside for all the same.
const WINDOW_WAIT: Duration = Duration::from_secs(30);
/// Steam saying that nothing runs for this long, with no window up: it did not start.
const GONE_AFTER: Duration = Duration::from_secs(3);
/// A launcher that has closed is given this long to have Steam say the same,
/// if nothing comes after it.
const AFTER_LAUNCHER: Duration = Duration::from_secs(2);

/// Each start gets a new number; a watcher whose number is no longer current stops.
static CURRENT: AtomicU64 = AtomicU64::new(0);

/// The game being played while avalon is hidden for it: for the overlay.
#[derive(Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Playing {
    pub id: GameId,
    /// Unix seconds when its window came up.
    pub since: u64,
    /// Its window, to hand the front back to (0: not known).
    #[serde(skip)]
    pub window: usize,
    /// It may be stopped in its place (src/pause).
    pub may_pause: bool,
    pub paused: bool,
    /// The controller is the mouse over it (src/mouse).
    pub mouse: bool,
}

static PLAYING: Mutex<Option<Playing>> = Mutex::new(None);

/// The game being played now, if avalon has stepped aside for one.
pub fn playing() -> Option<Playing> {
    let playing = PLAYING.lock().unwrap_or_else(|e| e.into_inner()).clone();
    playing.map(|playing| Playing {
        paused: pause::is_paused(),
        mouse: mouse::is_on(),
        ..playing
    })
}

/// Stops the game in its place, where that harms nothing.
pub fn pause_game() -> CommandResult<()> {
    let Some(playing) = playing().filter(|playing| playing.may_pause) else {
        return Err(CommandError::from("This game can't be paused".to_owned()));
    };
    pause::pause(&playing.id, game_window::process_of(playing.window))
        .map_err(|error| CommandError::from(format!("This game can't be paused: {error}")))
}

/// Gives the game's window the front again, going on if it was stopped: one
/// that stands still cannot take it.
pub fn back_to_game() {
    pause::resume();
    if let Some(playing) = playing().filter(|playing| playing.window != 0) {
        game_window::bring_forward(playing.window);
        stood::put_back(playing.window);
    }
}

/// The overlay is about to take the front from the game.
pub fn overlay_comes() {
    if let Some(playing) = playing().filter(|playing| playing.window != 0) {
        stood::remember(playing.window);
    }
}

/// Back into the game left running behind avalon, which steps aside again.
#[tauri::command]
pub fn resume_game(window: WebviewWindow) {
    if playing().is_none() {
        return;
    }
    back_to_game();
    front::step_aside(&window);
}

/// Asks the game being played to close, as its window's X does: it may still
/// ask to save. avalon hears of it closing as it always does.
#[tauri::command]
pub fn quit_game() -> CommandResult<()> {
    // Stopped, it would not hear of it.
    pause::resume();
    let asked = playing()
        .filter(|playing| playing.window != 0)
        .is_some_and(|playing| game_window::close(playing.window));
    if asked {
        Ok(())
    } else {
        Err(CommandError::from(
            "avalon can't close this game. Quit it from its own menu".to_owned(),
        ))
    }
}

/// Starts an installed game and watches it start (`game-running`) and close
/// again (`game-closed`). In between it may be starting again, after its
/// launcher (`game-starting`).
#[tauri::command(async)]
pub fn start_game(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, AppState>,
    id: GameId,
) -> CommandResult<()> {
    let start = CURRENT.fetch_add(1, Ordering::SeqCst) + 1;
    // The windows there are now: the game's is one that is not among them.
    let search = Search::new();
    // What Steam says runs now: a game that starts changes it.
    let running_before = state.catalog.running();
    let _ = window.set_always_on_top(true);
    log::note("game", format!("{id} is started"));
    if let Err(error) = state.catalog.launch(&id) {
        let _ = window.set_always_on_top(false);
        return Err(error.into());
    }
    thread::spawn(move || watch(app, window, id, start, search, running_before));
    Ok(())
}

/// Stops waiting in front (B while starting): avalon lets go of the front,
/// so whatever Steam is showing can be seen. It keeps watching: if the game
/// starts after all, avalon still steps aside for it and comes back after.
#[tauri::command]
pub fn stop_waiting(window: WebviewWindow) {
    let _ = window.set_always_on_top(false);
    // A window of the game may have been given the front meanwhile.
    let _ = window.set_focus();
}

/// Notes what is played now, for the overlay; the time counts from the first.
fn set_playing(id: &GameId, found: Option<Found>) {
    let mut playing = PLAYING.lock().unwrap_or_else(|e| e.into_inner());
    let since = playing.as_ref().map_or_else(feed::now, |playing| playing.since);
    let may_pause = playing.as_ref().is_some_and(|playing| playing.may_pause);
    *playing = Some(Playing {
        id: id.clone(),
        since,
        window: found.map_or(0, |found| found.window),
        may_pause,
        paused: false,
        mouse: false,
    });
    if let Some(found) = found {
        mouse::game_window(found.full);
    }
}

/// Finds out whether it may be stopped in its place, beside everything else:
/// its folder is looked through for an anti-cheat.
fn look_if_may_pause(app: &AppHandle, id: &GameId) {
    let (app, id) = (app.clone(), id.clone());
    thread::spawn(move || {
        let may_pause = app.state::<AppState>().catalog.may_pause(&id);
        let mut playing = PLAYING.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(playing) = playing.as_mut().filter(|playing| playing.id == id) {
            playing.may_pause = may_pause;
        }
    });
}

/// What a start has come to.
enum Start {
    /// There is something to see: in this window, or (none found) somewhere.
    Up(Option<Found>),
    /// It closed again before it got that far.
    Gone,
    /// Another start took over.
    Replaced,
}

fn watch(
    app: AppHandle,
    window: WebviewWindow,
    id: GameId,
    start: u64,
    mut search: Search,
    running_before: Option<GameId>,
) {
    let current = || CURRENT.load(Ordering::SeqCst) == start;
    // Steam names the game itself, or, for a game with a launcher of its own
    // (EA's, Ubisoft's...), that launcher: any new game running counts.
    let running = || {
        let now = app.state::<AppState>().catalog.running();
        now.as_ref() == Some(&id) || (now.is_some() && now != running_before)
    };
    let anything_running = || app.state::<AppState>().catalog.running().is_some();

    while !running() {
        if !current() {
            return;
        }
        thread::sleep(STARTING_POLL);
    }

    let mut after_launcher = false;
    loop {
        let found = match wait_for_game(&mut search, after_launcher, &current, &anything_running) {
            Start::Up(found) => found,
            Start::Gone => {
                log::note("game", format!("{id} was gone before it had a window"));
                let _ = window.set_always_on_top(false);
                let _ = app.emit("game-closed", &id);
                return;
            }
            Start::Replaced => return,
        };
        log::note(
            "game",
            match found {
                Some(found) if found.full => format!("{id} is up"),
                Some(_) => format!("{id} is up, in a small window"),
                None => format!("{id} runs, but its window was not found"),
            },
        );
        if let Some(found) = found {
            game_window::bring_forward(found.window);
        }
        // avalon goes last: what is seen next is the game.
        front::step_aside(&window);
        let _ = window.set_always_on_top(false);
        set_playing(&id, found);
        look_if_may_pause(&app, &id);
        let _ = app.emit("game-running", &id);

        let last = played(&id, found, &mut search, &current, &anything_running);
        let since = playing().map(|playing| playing.since);

        // Back, whether the game closed or another start took over (which then
        // decides for itself).
        *PLAYING.lock().unwrap_or_else(|e| e.into_inner()) = None;
        pause::resume();
        mouse::turn(false);
        log::note("game", format!("{id} is over"));
        crate::overlay::hide(&app);
        front::come_back(&window);
        let write_down = || {
            if let Some(since) = since {
                app.state::<Feeds>().played(&id, since);
            }
        };
        if !current() {
            write_down();
            return;
        }
        // A small window closed and Steam still says the game runs: that was
        // its launcher, and the game itself is on its way.
        if last.is_some_and(|last| !last.full) {
            thread::sleep(AFTER_LAUNCHER);
            if current() && anything_running() {
                let _ = window.set_always_on_top(true);
                let _ = app.emit("game-starting", &id);
                after_launcher = true;
                continue;
            }
        }
        write_down();
        if current() {
            let _ = app.emit("game-closed", &id);
        }
        return;
    }
}

/// Waits until there is something of the game to see. Until then avalon stays
/// in front: a game's window comes up long before the game does, and stands
/// there empty or frozen. After a launcher there may be nothing more to come
/// (Steam can go on saying that one runs): then it is over.
fn wait_for_game(
    search: &mut Search,
    after_launcher: bool,
    current: &impl Fn() -> bool,
    anything_running: &impl Fn() -> bool,
) -> Start {
    let since = Instant::now();
    let mut ran = Instant::now();
    loop {
        if !current() {
            return Start::Replaced;
        }
        if let Some(found) = search.look() {
            return Start::Up(Some(found));
        }
        if anything_running() {
            ran = Instant::now();
        } else if ran.elapsed() > GONE_AFTER {
            return Start::Gone;
        }
        if since.elapsed() > WINDOW_WAIT && !search.sees_any() {
            return if after_launcher {
                Start::Gone
            } else {
                Start::Up(None)
            };
        }
        thread::sleep(STARTING_POLL);
    }
}

/// Returns once it is no longer played: its window's program has closed (what
/// Steam says can stay on a launcher's name after the game is gone), or, with
/// no window found, Steam says nothing runs. A game that comes up after its
/// launcher, which stays open, takes its place. Gives the last window played.
fn played(
    id: &GameId,
    mut found: Option<Found>,
    search: &mut Search,
    current: &impl Fn() -> bool,
    anything_running: &impl Fn() -> bool,
) -> Option<Found> {
    let mut process = 0;
    while current() {
        if found.is_none_or(|found| !found.full)
            && let Some(game) = search.look().filter(|game| game.full)
        {
            found = Some(game);
            set_playing(id, found);
        }
        // A window may be closed for another of the same program's: the program counts.
        match found.map_or(0, |found| game_window::process_of(found.window)) {
            0 => {}
            now => process = now,
        }
        let still = if process == 0 {
            anything_running()
        } else {
            game_window::alive(process)
        };
        if !still {
            break;
        }
        thread::sleep(PLAYING_POLL);
    }
    found
}
