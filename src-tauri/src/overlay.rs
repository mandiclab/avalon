//! avalon's own overlay: while a game is played, the main button (Xbox, PS)
//! brings up a see-through avalon window over it (the game's name, how long it
//! has been played, its achievements, how loud it is, a pause, the way back
//! and out), and the button or B takes it away again, handing the game the front.
//!
//! Nothing is put into the game itself (as Steam's overlay is): anti-cheat
//! has nothing to object to. So it shows over games in a window or borderless
//! full screen (most games now); over exclusive full screen it cannot.

use tauri::{
    AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder, window::Color,
};

use crate::{
    commands::CommandResult,
    front, mouse, pause,
    play::{self, Playing},
};

pub const LABEL: &str = "overlay";

/// Makes the overlay's window, hidden until it is called up. It is the same
/// interface as avalon's, which sees by its window's name that it is the overlay.
pub fn setup(app: &AppHandle) -> tauri::Result<()> {
    // WebView2 windows of one app must start their browser the same way.
    let args = app
        .config()
        .app
        .windows
        .first()
        .and_then(|window| window.additional_browser_args.clone());
    let mut builder = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::default())
        .title("avalon overlay")
        .visible(false)
        .focused(false)
        .decorations(false)
        .transparent(true)
        .background_color(Color(0, 0, 0, 0))
        .always_on_top(true)
        .skip_taskbar(true)
        .shadow(false)
        .resizable(false)
        .fullscreen(true);
    if let Some(args) = args {
        builder = builder.additional_browser_args(&args);
    }
    front::hide(&builder.build()?);
    Ok(())
}

fn window(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(LABEL)
}

/// The main button while a game is played: the overlay comes, or goes.
pub fn toggle(app: &AppHandle) {
    let Some(overlay) = window(app) else { return };
    if overlay.is_visible().unwrap_or(false) {
        overlay_close(app.clone());
    } else {
        come(&overlay);
    }
}

fn come(overlay: &WebviewWindow) {
    play::overlay_comes();
    let _ = overlay.set_focusable(true);
    front::show(overlay);
    let _ = overlay.set_focus();
    let _ = overlay.emit("overlay-shown", ());
}

/// Stops the game from elsewhere (src/phone), or has it go on. While it stands
/// still the overlay is over it: a window that answers nothing must not have the front.
pub fn pause(app: &AppHandle, on: bool) -> CommandResult<()> {
    /// It has taken the front from the game by then.
    const COMES: std::time::Duration = std::time::Duration::from_millis(250);
    if !on {
        overlay_close(app.clone());
        return Ok(());
    }
    if let Some(overlay) = window(app).filter(|overlay| !overlay.is_visible().unwrap_or(false)) {
        come(&overlay);
        std::thread::sleep(COMES);
    }
    play::pause_game()?;
    let _ = app.emit_to(LABEL, "overlay-paused", ());
    Ok(())
}

/// avalon's keyboard, over a launcher or a game that is to be written into:
/// that one keeps the focus. `whose`: the controller's buttons to be shown.
pub fn keyboard(app: &AppHandle, whose: &str) {
    let Some(overlay) = window(app) else { return };
    let _ = overlay.set_focusable(false);
    show_behind_focus(&overlay);
    front::show(&overlay);
    let _ = overlay.emit("overlay-keyboard", whose);
}

/// Windows gives the focus to a window that is shown, unless it is there
/// already or was asked for in this way.
fn show_behind_focus(window: &WebviewWindow) {
    #[cfg(windows)]
    if let Ok(handle) = window.hwnd() {
        use windows::Win32::{
            Foundation::HWND,
            UI::WindowsAndMessaging::{SW_SHOWNOACTIVATE, ShowWindow},
        };
        // SAFETY: a window of avalon's own; what it was before is of no use.
        unsafe {
            let _ = ShowWindow(HWND(handle.0), SW_SHOWNOACTIVATE);
        }
    }
    #[cfg(not(windows))]
    let _ = window;
}

/// The keyboard goes; what it wrote into has had the focus all along.
#[tauri::command]
pub fn overlay_keyboard_close(app: AppHandle) {
    hide(&app);
}

/// Hides it without touching the game (the game has closed).
pub fn hide(app: &AppHandle) {
    if let Some(overlay) = window(app) {
        front::hide(&overlay);
    }
}

/// The game the overlay is over, and since when; null when none is played.
#[tauri::command]
pub fn overlay_playing() -> Option<Playing> {
    play::playing()
}

/// Back to the game: the overlay goes and the game has the front again.
#[tauri::command]
pub fn overlay_close(app: AppHandle) {
    hide(&app);
    play::back_to_game();
}

/// Stops the game in its place, or has it go on; the overlay stays.
#[tauri::command(async)]
pub fn overlay_pause(on: bool) -> CommandResult<()> {
    if on {
        return play::pause_game();
    }
    pause::resume();
    Ok(())
}

/// The mouse and the keyboard from the controller, over the game (src/mouse);
/// back to it either way.
#[tauri::command]
pub fn overlay_mouse(app: AppHandle, on: bool) {
    mouse::turn(on);
    overlay_close(app);
}

/// Asks the game to close, and goes: it may still ask to save, in front.
#[tauri::command]
pub fn overlay_quit(app: AppHandle) -> CommandResult<()> {
    play::quit_game()?;
    overlay_close(app);
    Ok(())
}

/// To avalon, the game left running: avalon comes back over it.
#[tauri::command]
pub fn overlay_to_avalon(app: AppHandle) {
    // avalon first, under the overlay: were the overlay gone before it, the
    // game would be handed the front, and one that is stopped cannot take it.
    if let Some(main) = app.get_webview_window("main") {
        front::come_back(&main);
    }
    hide(&app);
}
