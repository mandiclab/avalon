//! Steam's store, the way Steam shows it on a TV: in its own Big Picture.
//! avalon opens Big Picture, then the store in it; once Big Picture is up,
//! avalon hides, and when Big Picture is closed it comes back, in front.
//! Signing in, buying, the wishlist and installing are all Steam's own.

use std::{
    thread,
    time::{Duration, Instant},
};

use avalon_core::GameId;
use tauri::WebviewWindow;

use crate::{
    commands::{CommandError, CommandResult},
    front,
};

/// Big Picture is waited for this long to come up before avalon gives up hiding.
const OPEN_WAIT: Duration = Duration::from_secs(25);
const POLL: Duration = Duration::from_millis(400);
/// The store is asked for once Big Picture has had a moment to take links.
const SETTLE: Duration = Duration::from_millis(1500);

#[tauri::command]
pub fn open_store(window: WebviewWindow, id: Option<GameId>) -> CommandResult<()> {
    // Steam's own address for a game's page; anything else opens the store itself.
    let page = id
        .filter(|id| id.source() == "steam" && id.key().bytes().all(|b| b.is_ascii_digit()))
        .map_or_else(String::new, |id| format!("/{}", id.key()));
    open::that_detached("steam://open/bigpicture")
        .map_err(|e| CommandError::from(format!("could not open Steam: {e}")))?;
    thread::spawn(move || watch(window, &format!("steam://store{page}")));
    Ok(())
}

fn watch(window: WebviewWindow, address: &str) {
    let since = Instant::now();
    while !big_picture::is_open() {
        if since.elapsed() > OPEN_WAIT {
            return;
        }
        thread::sleep(POLL);
    }
    thread::sleep(SETTLE);
    let _ = open::that_detached(address);
    front::step_aside(&window);
    while big_picture::is_open() {
        thread::sleep(POLL);
    }
    front::come_back(&window);
}

/// Whether Steam's Big Picture window is up, by its title.
#[cfg(windows)]
mod big_picture {
    use std::ffi::c_void;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn FindWindowW(class: *const u16, title: *const u16) -> *mut c_void;
        fn IsWindowVisible(window: *mut c_void) -> i32;
    }

    pub fn is_open() -> bool {
        let title: Vec<u16> = "Steam Big Picture Mode\0".encode_utf16().collect();
        // SAFETY: a null-terminated wide string; a null class matches any.
        unsafe {
            let window = FindWindowW(std::ptr::null(), title.as_ptr());
            !window.is_null() && IsWindowVisible(window) != 0
        }
    }
}

#[cfg(not(windows))]
mod big_picture {
    /// Not looked for: avalon stays where it is.
    pub fn is_open() -> bool {
        false
    }
}
