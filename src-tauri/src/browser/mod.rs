//! The browser: web pages in avalon, for the controller.
//!
//! Two windows, one over the other (`layers.rs`). Under: the pages, in Windows' own web
//! engine (WebView2, with uBlock Origin Lite in it), in a process and a profile
//! of their own (`pages.rs`). Nothing of avalon is within their reach: they are
//! not a part of Tauri, so none of its commands exist for them. Over them: a
//! see-through avalon window (`ui/src/lib/browser/Web.svelte`) with the bar, the
//! cursor and the keyboard. It has the focus all the while, hears the
//! controller, and passes on what the pages are to feel.
//!
//! A page can stay when the browser is left, out of sight: a site for music by
//! itself while it plays, any other when it is kept, playing or not. avalon is
//! told what plays (`browser-playing`) and of all that stay (`browser-tabs`), and
//! has them paused, brought back and closed from there.
//!
//! On other systems there is no such engine to build on: a page opens in the
//! user's own browser.

#[cfg(windows)]
mod pages;
#[cfg(not(windows))]
#[path = "elsewhere.rs"]
mod pages;
#[cfg(windows)]
mod stage;
#[cfg(windows)]
mod ublock;

use std::{
    path::PathBuf,
    sync::{Mutex, PoisonError},
};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::{
    commands::{CommandError, CommandResult},
    layers, log,
};

/// The window over the pages.
pub const LABEL: &str = "browser";

/// What was asked to be opened last: a window only just made was not there to hear it.
#[derive(Default)]
pub struct Asked(Mutex<Option<Target>>);

/// Where the browser is opened: at an address, or at a tab again as it was left.
#[derive(Clone, Deserialize, Serialize)]
pub struct Target {
    url: String,
    /// Its id. Gone meanwhile, `url` is opened anew.
    tab: Option<u32>,
}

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
    /// To the page before, or to the one this was opened over.
    can_go_back: bool,
    can_go_forward: bool,
    /// A film (or anything else) has the whole screen.
    fullscreen: bool,
    /// It is made for a television, and gone through with a remote.
    tv: bool,
}

/// What a page plays: one out of sight, or the one in front.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Playing {
    id: u32,
    /// The page: where it is, what it is called, its icon.
    url: String,
    page: String,
    icon: String,
    title: String,
    artist: String,
    /// Its picture's address; "" when it has none.
    picture: String,
    playing: bool,
    /// Seconds into it as this is told, and how long it is (0: unknown, or a broadcast).
    position: f64,
    duration: f64,
    /// How loud the page has it, 0 to 1.
    volume: f64,
    can_next: bool,
    can_previous: bool,
}

/// A page out of sight, to go back to.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Tab {
    /// It has something to play; else what is told of that says nothing.
    media: bool,
    #[serde(flatten)]
    page: Playing,
}

/// What avalon may have it do.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "camelCase", tag = "kind", content = "value")]
pub enum Order {
    Play,
    Pause,
    Next,
    Previous,
    /// To this second.
    Seek(f64),
    /// As loud as this, 0 to 1, for the page alone.
    Volume(f64),
    Close,
}

/// How the browser is left.
#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Leave {
    /// The page in front is done with. Only music plays on.
    Close,
    /// For another place in avalon: what plays, plays on.
    Away,
    /// The page in front stays as it is, for later.
    Keep,
}

/// Why it is silent for a while: it goes on by itself once no reason is left.
#[derive(Clone, Copy, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub enum Hush {
    /// avalon stepped aside, for a game or the store.
    Aside,
    /// A game is starting.
    Starting,
    Film,
}

/// Brings the window over avalon and has it open `url` anew, or go back to a tab.
#[tauri::command(async)]
pub fn browser_open(
    app: AppHandle,
    asked: State<'_, Asked>,
    url: String,
    tab: Option<u32>,
) -> CommandResult<()> {
    if pages::elsewhere(&url) {
        return Ok(());
    }
    *asked.0.lock().unwrap_or_else(PoisonError::into_inner) = Some(Target { url, tab });
    layers::bring(&app, LABEL)
        .and_then(|window| window.emit_to(LABEL, "browser-open", ()))
        .map_err(|e| CommandError::from(e.to_string()))
}

/// What the window is to open; asked by it once it hears.
#[tauri::command]
pub fn browser_asked(asked: State<'_, Asked>) -> Option<Target> {
    asked
        .0
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take()
}

/// The window covers avalon: the pages come up behind it and avalon rests.
/// Returns whether uBlock Origin is there for them.
#[tauri::command(async)]
pub fn browser_begin(app: AppHandle, target: Target, top: i32) -> CommandResult<bool> {
    let dir = folder(&app)?;
    let shield = pages::shield(&dir)
        .inspect_err(|error| log::note("browser", format!("no uBlock Origin: {error}")))
        .ok();
    let blocks = shield.is_some();
    let handle = app.clone();
    layers::on_main(&app, move || {
        pages::begin(&handle, &dir, shield, &target, top)
    })??;
    layers::rest(&app);
    Ok(blocks)
}

/// What plays out of sight, if anything does.
#[tauri::command(async)]
pub fn browser_playing(app: AppHandle) -> CommandResult<Option<Playing>> {
    layers::on_main(&app, pages::playing)
}

/// The pages out of sight, the last one left first.
#[tauri::command(async)]
pub fn browser_tabs(app: AppHandle) -> CommandResult<Vec<Tab>> {
    layers::on_main(&app, pages::tabs)
}

/// A tab is done with.
#[tauri::command]
pub fn browser_close(tab: u32) {
    pages::close(tab);
}

/// What the page in front plays.
#[tauri::command(async)]
pub fn browser_front(app: AppHandle) -> CommandResult<Option<Playing>> {
    layers::on_main(&app, pages::front)
}

#[tauri::command]
pub fn browser_order(order: Order) {
    pages::order(order);
}

/// A game is starting, or no longer.
#[tauri::command]
pub fn browser_hush(app: AppHandle, on: bool) {
    hush(&app, Hush::Starting, on);
}

/// What plays out of sight is silent for as long as something else is to be heard.
pub fn hush(app: &AppHandle, why: Hush, on: bool) {
    let _ = app.run_on_main_thread(move || pages::hush(why, on));
}

/// Which strip of the window the page has: from `top` to `bottom`.
#[tauri::command]
pub fn browser_layout(top: i32, bottom: i32) {
    pages::lay_out(top, bottom);
}

/// Another site; one that plays or is kept is not left for it, but stays under it.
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

/// The window covers the pages again: they go, but for those that stay, and
/// avalon wakes behind it. `music`: the sites that play on however they are left.
#[tauri::command(async)]
pub fn browser_end(app: AppHandle, how: Leave, music: Vec<String>) -> CommandResult<()> {
    layers::on_main(&app, move || pages::leave(how, &music))?;
    layers::wake(&app);
    Ok(())
}

/// The window has faded away: avalon has the front.
#[tauri::command(async)]
pub fn browser_hide(app: AppHandle) {
    layers::leave(&app, LABEL);
}

/// Forgets every page visited, its cookies and sign-ins. What still plays is closed first.
#[tauri::command(async)]
pub fn browser_forget(app: AppHandle) -> CommandResult<()> {
    layers::on_main(&app, pages::end)?;
    pages::forget(&folder(&app)?).map_err(CommandError::from)
}

fn folder(app: &AppHandle) -> CommandResult<PathBuf> {
    app.path()
        .app_local_data_dir()
        .map(|dir| dir.join("browser"))
        .map_err(|e| CommandError::from(e.to_string()))
}
