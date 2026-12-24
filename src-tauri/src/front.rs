//! avalon stepping aside for something else (a game, Steam's store) and coming
//! back. The page is told each time (`aside`, true or false): a window that is
//! hidden does not always hear that it has lost the front, and its music would
//! play on over the game.
//!
//! Its page is hidden with it, not only the window: to a page that is still
//! shown the browser keeps reading the controllers, all the while a game plays.

use tauri::{Emitter, Manager, Webview, WebviewWindow};

use crate::{browser, pads, sleep};

const EVENT: &str = "aside";

/// Hides avalon: what it stepped aside for has the screen.
pub fn step_aside(window: &WebviewWindow) {
    let _ = window.emit(EVENT, true);
    browser::hush(window.app_handle(), browser::Hush::Aside, true);
    hide(window);
}

/// Hides a window and the page in it, which rests, and soon sleeps, until it is shown.
pub fn hide(window: &WebviewWindow) {
    let page: &Webview = window.as_ref();
    let _ = window.hide();
    let _ = page.hide();
    pads::leave(window.label());
    sleep::hidden(window);
}

/// Shows a window, its page first.
pub fn show(window: &WebviewWindow) {
    let page: &Webview = window.as_ref();
    sleep::shown(window);
    let _ = page.show();
    let _ = window.show();
}

/// Shows avalon again, in front.
pub fn come_back(window: &WebviewWindow) {
    show(window);
    let _ = window.unminimize();
    let _ = window.set_focus();
    browser::hush(window.app_handle(), browser::Hush::Aside, false);
    let _ = window.emit(EVENT, false);
}
