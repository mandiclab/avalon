//! A page nobody sees sleeps: nothing in it runs, and the memory it can do
//! without goes back to the computer, for the game that has the screen. It
//! falls asleep a little after it was hidden and wakes as it is shown, as it
//! was, with whatever it was told meanwhile.
//!
//! Windows' engine can do just that. A Mac's does it by itself with a page out
//! of sight. On Linux there is no such thing: there avalon's page is let go of
//! altogether, and made anew when the game is left (`?back`: without the
//! greeting, straight to Home).
//!
//! Run from the sources (`npm run dev`) nothing sleeps: asleep, a page loses its
//! line to the server it comes from, and makes itself anew as it wakes. avalon
//! would start again after every game, on Home, and the browser come up empty.

use std::{
    collections::HashMap,
    sync::{Mutex, PoisonError},
    thread,
    time::Duration,
};

use tauri::{Manager, WebviewWindow};

/// Hidden for this long, it sleeps: it has done by then what it does on being hidden.
const AFTER: Duration = Duration::from_secs(4);

/// How many times each window was hidden or shown: one shown meanwhile does not fall asleep.
static TURNS: Mutex<Option<HashMap<String, u64>>> = Mutex::new(None);

fn turn(window: &WebviewWindow, on: bool) -> u64 {
    let mut turns = TURNS.lock().unwrap_or_else(PoisonError::into_inner);
    let turn = turns
        .get_or_insert_default()
        .entry(window.label().to_owned())
        .or_default();
    *turn += u64::from(on);
    *turn
}

/// The window has just been hidden.
pub fn hidden(window: &WebviewWindow) {
    if tauri::is_dev() {
        return;
    }
    let hidden = turn(window, true);
    let window = window.clone();
    thread::spawn(move || {
        thread::sleep(AFTER);
        let app = window.app_handle().clone();
        // Where windows are shown and hidden, so nothing comes in between.
        let _ = app.run_on_main_thread(move || {
            if turn(&window, false) == hidden {
                page::sleep(&window);
            }
        });
    });
}

/// The window is being shown.
pub fn shown(window: &WebviewWindow) {
    turn(window, true);
    page::wake(window);
}

#[cfg(windows)]
mod page {
    use tauri::WebviewWindow;
    use webview2_com::{
        Microsoft::Web::WebView2::Win32::{
            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL, ICoreWebView2_3, ICoreWebView2_19,
        },
        TrySuspendCompletedHandler,
    };
    use windows::core::Interface;

    pub fn sleep(window: &WebviewWindow) {
        spare(window, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW);
        let _ = window.with_webview(|webview| {
            let asleep = TrySuspendCompletedHandler::create(Box::new(|_, _| Ok(())));
            // SAFETY: this runs on the thread the window lives on. One that is not
            // ready for it (still loading) stays awake: no harm.
            let _ = unsafe {
                webview
                    .controller()
                    .CoreWebView2()
                    .and_then(|view| view.cast::<ICoreWebView2_3>())
                    .and_then(|view| view.TrySuspend(&asleep))
            };
        });
    }

    /// Shown, it wakes by itself; it may only have its memory again.
    pub fn wake(window: &WebviewWindow) {
        spare(window, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL);
    }

    fn spare(window: &WebviewWindow, level: COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL) {
        let _ = window.with_webview(move |webview| {
            // SAFETY: as above.
            let _ = unsafe {
                webview
                    .controller()
                    .CoreWebView2()
                    .and_then(|view| view.cast::<ICoreWebView2_19>())
                    .and_then(|view| view.SetMemoryUsageTargetLevel(level))
            };
        });
    }
}

#[cfg(target_os = "linux")]
mod page {
    use std::sync::atomic::{AtomicBool, Ordering};

    use tauri::WebviewWindow;
    use webkit2gtk::WebViewExt;

    static GONE: AtomicBool = AtomicBool::new(false);

    /// Only avalon's own page: the others are small, and hold what they show.
    pub fn sleep(window: &WebviewWindow) {
        if window.label() == "main" && !GONE.swap(true, Ordering::Relaxed) {
            let _ = window.with_webview(|webview| webview.inner().terminate_web_process());
        }
    }

    pub fn wake(window: &WebviewWindow) {
        if window.label() != "main" || !GONE.swap(false, Ordering::Relaxed) {
            return;
        }
        if let Ok(mut address) = window.url() {
            address.set_query(Some("back"));
            let _ = window.navigate(address);
        }
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
mod page {
    use tauri::WebviewWindow;

    pub fn sleep(_window: &WebviewWindow) {}
    pub fn wake(_window: &WebviewWindow) {}
}
