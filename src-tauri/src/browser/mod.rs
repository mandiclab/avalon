//! The browser: web pages in avalon, for the controller.
//!
//! Two windows, one over the other. Under: the pages, in Windows' own web
//! engine (WebView2, with uBlock Origin Lite in it), in a process and a profile
//! of their own (`pages.rs`). Nothing of avalon is within their reach: they are
//! not a part of Tauri, so none of its commands exist for them. Over them: a
//! see-through avalon window (`ui/src/lib/browser/Web.svelte`) with the bar, the
//! cursor and the keyboard. It has the focus all the while, hears the
//! controller, and passes on what the pages are to feel.
//!
//! On other systems there is no such engine to build on: a page opens in the
//! user's own browser.

#[cfg(windows)]
mod pages;
#[cfg(not(windows))]
#[path = "elsewhere.rs"]
mod pages;
#[cfg(windows)]
mod ublock;

use std::{
    path::PathBuf,
    sync::{Mutex, PoisonError, mpsc},
};

use serde::{Deserialize, Serialize};
use tauri::{
    AppHandle, Emitter, Manager, State, Webview, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    window::Color,
};

use crate::{
    commands::{CommandError, CommandResult},
    front,
};

/// The window over the pages.
const LABEL: &str = "browser";

/// What was asked to be opened last: a window only just made was not there to hear it.
#[derive(Default)]
pub struct Asked(Mutex<Option<String>>);

/// Something done with the mouse, in the window's own pixels.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Mouse {
    kind: MouseKind,
    x: f64,
    y: f64,
    /// The button is held down.
    #[serde(default)]
    held: bool,
    /// Which click in a row this is (2: a double click).
    #[serde(default)]
    clicks: u32,
    #[serde(default)]
    scroll_x: f64,
    #[serde(default)]
    scroll_y: f64,
}

#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
enum MouseKind {
    Move,
    Press,
    Release,
    Scroll,
}

/// A key, named as the browser names it (`KeyboardEvent`).
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Key {
    key: String,
    code: String,
    key_code: u32,
    /// What it writes, if anything.
    text: Option<String>,
    /// Alt 1, Ctrl 2, Shift 8.
    #[serde(default)]
    modifiers: u32,
    down: bool,
}

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Go {
    Back,
    Forward,
    Reload,
}

/// What the window over the pages shows of the one on top.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct PageState {
    url: String,
    title: String,
    icon: String,
    loading: bool,
    /// It could not be reached.
    failed: bool,
    can_go_forward: bool,
    /// A film (or anything else) has the whole screen.
    fullscreen: bool,
}

/// Brings the window over avalon and has it open `url`.
#[tauri::command(async)]
pub fn browser_open(app: AppHandle, asked: State<'_, Asked>, url: String) -> CommandResult<()> {
    if pages::elsewhere(&url) {
        return Ok(());
    }
    *asked.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(url);
    bring(&app).map_err(|e| CommandError::from(e.to_string()))
}

fn bring(app: &AppHandle) -> tauri::Result<()> {
    let main = main(app)?;
    let window = match over(app) {
        Some(window) => window,
        None => build(app)?,
    };
    window.set_position(main.outer_position()?)?;
    window.set_size(main.outer_size()?)?;
    front::show(&window);
    window.set_focus()?;
    window.emit_to(LABEL, "browser-open", ())
}

/// What the window is to open; asked by it once it hears.
#[tauri::command]
pub fn browser_asked(asked: State<'_, Asked>) -> Option<String> {
    asked
        .0
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take()
}

fn build(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    // WebView2 windows of one app must start their browser the same way.
    let args = app
        .config()
        .app
        .windows
        .first()
        .and_then(|window| window.additional_browser_args.clone())
        .unwrap_or_default();
    WebviewWindowBuilder::new(app, LABEL, WebviewUrl::default())
        .title("avalon browser")
        .visible(false)
        .decorations(false)
        .transparent(true)
        .background_color(Color(0, 0, 0, 0))
        .skip_taskbar(true)
        .shadow(false)
        .resizable(false)
        .additional_browser_args(&args)
        .build()
}

/// The window covers avalon: the pages come up behind it and avalon rests.
/// Returns whether uBlock Origin is there for them.
#[tauri::command(async)]
pub fn browser_begin(app: AppHandle, url: String, top: i32) -> CommandResult<bool> {
    let dir = folder(&app)?;
    let shield = pages::shield(&dir).ok();
    let blocks = shield.is_some();
    let handle = app.clone();
    on_main(&app, move || pages::begin(&handle, &dir, shield, &url, top))??;
    if let Ok(main) = main(&app) {
        let page: &Webview = main.as_ref();
        let _ = main.emit("aside", true);
        let _ = page.hide();
    }
    Ok(blocks)
}

/// Which strip of the window the page has: from `top` to `bottom`.
#[tauri::command]
pub fn browser_layout(top: i32, bottom: i32) {
    pages::lay_out(top, bottom);
}

#[tauri::command]
pub fn browser_visit(url: String) {
    pages::visit(&url);
}

/// Returns false when there is nowhere to go.
#[tauri::command]
pub fn browser_go(to: Go) -> bool {
    pages::go(to)
}

#[tauri::command]
pub fn browser_mouse(mouse: Mouse) {
    pages::mouse(&mouse);
}

#[tauri::command]
pub fn browser_key(key: Key) {
    pages::key(&key);
}

/// A task for the script in the page (page.js).
#[tauri::command]
pub fn browser_tell(task: serde_json::Value) {
    pages::tell(&task);
}

#[tauri::command]
pub fn browser_zoom(factor: f64) {
    pages::zoom(factor);
}

/// The answer to what a page asked ("Leave without saving?").
#[tauri::command]
pub fn browser_answer(yes: bool) {
    pages::answer(yes);
}

/// The window covers the pages again: they go, and avalon wakes behind it.
#[tauri::command(async)]
pub fn browser_end(app: AppHandle) -> CommandResult<()> {
    on_main(&app, pages::end)?;
    if let Ok(main) = main(&app) {
        let page: &Webview = main.as_ref();
        let _ = page.show();
        let _ = main.emit("aside", false);
    }
    Ok(())
}

/// The window has faded away: avalon has the front.
#[tauri::command(async)]
pub fn browser_hide(app: AppHandle) {
    if let Ok(main) = main(&app) {
        let _ = main.set_focus();
    }
    if let Some(window) = over(&app) {
        front::hide(&window);
    }
}

/// Forgets every page visited, its cookies and sign-ins. Only while no page is open.
#[tauri::command(async)]
pub fn browser_forget(app: AppHandle) -> CommandResult<()> {
    pages::forget(&folder(&app)?).map_err(CommandError::from)
}

fn main(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    app.get_webview_window("main")
        .ok_or(tauri::Error::WindowNotFound)
}

fn over(app: &AppHandle) -> Option<WebviewWindow> {
    app.get_webview_window(LABEL)
}

fn folder(app: &AppHandle) -> CommandResult<PathBuf> {
    app.path()
        .app_local_data_dir()
        .map(|dir| dir.join("browser"))
        .map_err(|e| CommandError::from(e.to_string()))
}

/// Has the main thread do it, and waits.
fn on_main<T: Send + 'static>(
    app: &AppHandle,
    task: impl FnOnce() -> T + Send + 'static,
) -> CommandResult<T> {
    let (done, result) = mpsc::channel();
    app.run_on_main_thread(move || {
        let _ = done.send(task());
    })
    .map_err(|e| CommandError::from(e.to_string()))?;
    result
        .recv()
        .map_err(|_| CommandError::from("avalon is closing".to_owned()))
}
