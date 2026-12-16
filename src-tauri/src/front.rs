//! avalon stepping aside for something else (a game, Steam's store) and coming
//! back. The page is told each time (`aside`, true or false): a window that is
//! hidden does not always hear that it has lost the front, and its music would
//! play on over the game.

use tauri::{Emitter, WebviewWindow};

const EVENT: &str = "aside";

/// Hides avalon: what it stepped aside for has the screen.
pub fn step_aside(window: &WebviewWindow) {
    let _ = window.emit(EVENT, true);
    let _ = window.hide();
}

/// Shows avalon again, in front.
pub fn come_back(window: &WebviewWindow) {
    let _ = window.show();
    let _ = window.unminimize();
    let _ = window.set_focus();
    let _ = window.emit(EVENT, false);
}
