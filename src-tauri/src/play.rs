//! Starting a game the way a console does: avalon stays in front of
//! everything (Steam's own "starting" windows included) for as long as the
//! game takes to start; there is no time limit. Once Steam says the game runs
//! and its window has come up, avalon hands that window the front and hides
//! itself (hidden, it draws nothing). When the game has closed, avalon comes
//! back, in front.

use std::{
    sync::{
        Mutex,
        atomic::{AtomicU64, Ordering},
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use avalon_core::GameId;
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};

use crate::{
    AppState,
    commands::{CommandError, CommandResult},
};

/// How often the store is asked whether the game runs yet, while starting...
const STARTING_POLL: Duration = Duration::from_millis(200);
/// ...and whether it still runs, while it is being played.
const PLAYING_POLL: Duration = Duration::from_secs(1);
/// Once the game runs, its window is looked for this long; a game whose window
/// is not found by then (one that opens in a way avalon cannot see) is
/// stepped aside for all the same.
const WINDOW_WAIT: Duration = Duration::from_secs(30);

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
}

static PLAYING: Mutex<Option<Playing>> = Mutex::new(None);

/// The game being played now, if avalon has stepped aside for one.
pub fn playing() -> Option<Playing> {
    PLAYING.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Gives the game's window the front again.
pub fn back_to_game() {
    if let Some(playing) = playing().filter(|playing| playing.window != 0) {
        windows::bring_forward(playing.window);
    }
}

/// Back into the game left running behind avalon, which steps aside again.
#[tauri::command]
pub fn resume_game(window: WebviewWindow) {
    if playing().is_none() {
        return;
    }
    back_to_game();
    let _ = window.hide();
}

/// Asks the game being played to close, as its window's X does: it may still
/// ask to save. avalon hears of it closing as it always does.
#[tauri::command]
pub fn quit_game() -> CommandResult<()> {
    let asked = playing()
        .filter(|playing| playing.window != 0)
        .is_some_and(|playing| windows::close(playing.window));
    if asked {
        Ok(())
    } else {
        Err(CommandError::from(
            "avalon can't close this game. Quit it from its own menu".to_owned(),
        ))
    }
}

/// Starts an installed game and watches it start (`game-running`) and close
/// again (`game-closed`).
#[tauri::command(async)]
pub fn start_game(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, AppState>,
    id: GameId,
) -> CommandResult<()> {
    let start = CURRENT.fetch_add(1, Ordering::SeqCst) + 1;
    // The windows there are now: the game's is one that is not among them.
    let before = windows::snapshot();
    // What Steam says runs now: a game that starts changes it.
    let running_before = state.catalog.running();
    let _ = window.set_always_on_top(true);
    if let Err(error) = state.catalog.launch(&id) {
        let _ = window.set_always_on_top(false);
        return Err(error.into());
    }
    thread::spawn(move || watch(app, window, id, start, before, running_before));
    Ok(())
}

/// Stops waiting in front (B while starting): avalon lets go of the front,
/// so whatever Steam is showing can be seen. It keeps watching: if the game
/// starts after all, avalon still steps aside for it and comes back after.
#[tauri::command]
pub fn stop_waiting(window: WebviewWindow) {
    let _ = window.set_always_on_top(false);
}

fn watch(
    app: AppHandle,
    window: WebviewWindow,
    id: GameId,
    start: u64,
    before: windows::Snapshot,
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

    // Steam says it runs; its window may take a while longer to appear.
    let since = Instant::now();
    let game = loop {
        if !current() || !anything_running() {
            break None;
        }
        if let Some(game) = windows::new_window(&before) {
            break Some(game);
        }
        if since.elapsed() > WINDOW_WAIT {
            break None;
        }
        thread::sleep(STARTING_POLL);
    };
    if !current() {
        return;
    }
    let _ = window.set_always_on_top(false);
    if let Some(game) = game {
        windows::bring_forward(game);
    }
    let _ = window.hide();
    let since = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs());
    *PLAYING.lock().unwrap_or_else(|e| e.into_inner()) = Some(Playing {
        id: id.clone(),
        since,
        window: game.unwrap_or(0),
    });
    let _ = app.emit("game-running", &id);

    // Played until its window's program has closed (what Steam says can stay
    // on a launcher's name after the game is gone), or, with no window found,
    // until Steam says nothing runs.
    let process = game
        .map(windows::process_of)
        .filter(|&process| process != 0);
    let still_playing = || match process {
        Some(process) => windows::alive(process),
        None => anything_running(),
    };
    while still_playing() {
        if !current() {
            break;
        }
        thread::sleep(PLAYING_POLL);
    }
    // Back, whether the game closed or another start took over (which then
    // decides for itself).
    *PLAYING.lock().unwrap_or_else(|e| e.into_inner()) = None;
    crate::overlay::hide(&app);
    let _ = window.show();
    let _ = window.unminimize();
    let _ = window.set_focus();
    if current() {
        let _ = app.emit("game-closed", &id);
    }
}

/// Finding the game's window among the desktop's, on Windows. Elsewhere
/// there is nothing to find, and avalon steps aside as soon as the game runs.
#[cfg(windows)]
mod windows {
    use std::{collections::HashSet, ffi::c_void};

    type Hwnd = *mut c_void;

    /// The windows there were before the game was started.
    pub type Snapshot = HashSet<usize>;

    /// A window too small to be a game's (a splash or a notification) is passed over.
    const MIN_SIDE: i32 = 300;
    /// Steam's own processes, avalon's and the publishers' launchers (which
    /// some games open first): their windows are never the game's.
    const NOT_THE_GAME: [&str; 12] = [
        "steam.exe",
        "steamwebhelper.exe",
        "gameoverlayui.exe",
        "gameoverlayui64.exe",
        "avalon.exe",
        "eadesktop.exe",
        "origin.exe",
        "upc.exe",
        "ubisoftconnect.exe",
        "epicgameslauncher.exe",
        "battle.net.exe",
        "rockstarservice.exe",
    ];

    #[repr(C)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }

    const GW_OWNER: u32 = 4;
    const GWL_EXSTYLE: i32 = -20;
    const WS_EX_TOOLWINDOW: i32 = 0x80;
    const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn EnumWindows(callback: extern "system" fn(Hwnd, isize) -> i32, param: isize) -> i32;
        fn IsWindowVisible(window: Hwnd) -> i32;
        fn GetWindow(window: Hwnd, command: u32) -> Hwnd;
        fn GetWindowLongW(window: Hwnd, index: i32) -> i32;
        fn GetWindowRect(window: Hwnd, rect: *mut Rect) -> i32;
        fn GetWindowThreadProcessId(window: Hwnd, process: *mut u32) -> u32;
        fn SetForegroundWindow(window: Hwnd) -> i32;
        fn PostMessageW(window: Hwnd, message: u32, wide: usize, long: isize) -> i32;
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn WaitForSingleObject(handle: *mut c_void, milliseconds: u32) -> u32;
        fn OpenProcess(access: u32, inherit: i32, id: u32) -> *mut c_void;
        fn QueryFullProcessImageNameW(
            process: *mut c_void,
            flags: u32,
            name: *mut u16,
            size: *mut u32,
        ) -> i32;
        fn CloseHandle(handle: *mut c_void) -> i32;
    }

    extern "system" fn collect(window: Hwnd, list: isize) -> i32 {
        // SAFETY: `list` is the Vec passed to EnumWindows below, alive for the whole call.
        let list = unsafe { &mut *(list as *mut Vec<usize>) };
        list.push(window as usize);
        1
    }

    fn all() -> Vec<usize> {
        let mut list: Vec<usize> = Vec::new();
        // SAFETY: the callback only pushes into `list`, which outlives the call.
        unsafe { EnumWindows(collect, &mut list as *mut Vec<usize> as isize) };
        list
    }

    pub fn snapshot() -> Snapshot {
        all().into_iter().collect()
    }

    /// A window that came up since `before`: shown, on its own (no owner, not a
    /// tool window), big enough, and not Steam's or avalon's.
    pub fn new_window(before: &Snapshot) -> Option<usize> {
        all()
            .into_iter()
            .find(|&handle| !before.contains(&handle) && looks_like_a_game(handle as Hwnd))
    }

    fn looks_like_a_game(window: Hwnd) -> bool {
        // SAFETY: plain queries on a window handle; a stale handle only makes them fail.
        unsafe {
            if IsWindowVisible(window) == 0 || !GetWindow(window, GW_OWNER).is_null() {
                return false;
            }
            if GetWindowLongW(window, GWL_EXSTYLE) & WS_EX_TOOLWINDOW != 0 {
                return false;
            }
            let mut rect = Rect {
                left: 0,
                top: 0,
                right: 0,
                bottom: 0,
            };
            if GetWindowRect(window, &mut rect) == 0
                || rect.right - rect.left < MIN_SIDE
                || rect.bottom - rect.top < MIN_SIDE
            {
                return false;
            }
            let mut process = 0;
            GetWindowThreadProcessId(window, &mut process);
            match process_name(process) {
                Some(name) => !NOT_THE_GAME
                    .iter()
                    .any(|not| name.eq_ignore_ascii_case(not)),
                None => true,
            }
        }
    }

    /// The file name of a process's program, if it can be asked.
    fn process_name(id: u32) -> Option<String> {
        // SAFETY: the handle is checked before use and closed after it.
        unsafe {
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, id);
            if process.is_null() {
                return None;
            }
            let mut buffer = [0u16; 1024];
            let mut size = buffer.len() as u32;
            let read = QueryFullProcessImageNameW(process, 0, buffer.as_mut_ptr(), &mut size);
            CloseHandle(process);
            if read == 0 {
                return None;
            }
            let path = String::from_utf16_lossy(&buffer[..size as usize]);
            path.rsplit(['\\', '/']).next().map(str::to_owned)
        }
    }

    /// The process a window belongs to (0 if it cannot be told).
    pub fn process_of(window: usize) -> u32 {
        let mut process = 0;
        // SAFETY: a plain query on a window handle; a stale one only makes it fail.
        unsafe { GetWindowThreadProcessId(window as Hwnd, &mut process) };
        process
    }

    /// Whether a process is still running.
    pub fn alive(process: u32) -> bool {
        const SYNCHRONIZE: u32 = 0x0010_0000;
        const WAIT_TIMEOUT: u32 = 0x102;
        // SAFETY: the handle is checked before use and closed after it.
        unsafe {
            let handle = OpenProcess(SYNCHRONIZE, 0, process);
            if handle.is_null() {
                return false;
            }
            let running = WaitForSingleObject(handle, 0) == WAIT_TIMEOUT;
            CloseHandle(handle);
            running
        }
    }

    /// Asks a window to close; false if it is not there (any more).
    pub fn close(window: usize) -> bool {
        const WM_CLOSE: u32 = 0x0010;
        // SAFETY: a window handle found above; a stale one only makes the call fail.
        unsafe { PostMessageW(window as Hwnd, WM_CLOSE, 0, 0) != 0 }
    }

    /// Gives the game's window the front. avalon is in front when this is
    /// asked, so Windows lets it pass the front on.
    pub fn bring_forward(window: usize) {
        // SAFETY: a window handle found above; a stale one only makes the call fail.
        unsafe { SetForegroundWindow(window as Hwnd) };
    }
}

#[cfg(not(windows))]
mod windows {
    pub type Snapshot = ();

    pub fn snapshot() -> Snapshot {}

    /// Nothing to look for: the game counts as up at once.
    pub fn new_window(_before: &Snapshot) -> Option<usize> {
        Some(0)
    }

    pub fn bring_forward(_window: usize) {}

    pub fn close(_window: usize) -> bool {
        false
    }

    pub fn process_of(_window: usize) -> u32 {
        0
    }

    pub fn alive(_process: u32) -> bool {
        false
    }
}
