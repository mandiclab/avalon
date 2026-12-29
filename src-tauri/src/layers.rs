//! A see-through window of avalon's over something another engine draws: web
//! pages (`browser`) or a film (`film`). The one over has the focus all the
//! while and hears the controller; under it is a plain black window, the
//! engine's. While the two are there avalon's own page rests behind them.

use std::sync::mpsc;

use tauri::{
    AppHandle, Emitter, Manager, Webview, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
    window::Color,
};

use crate::{
    commands::{CommandError, CommandResult},
    front, pads,
};

/// Brings the window called `label` over avalon, in front; made if there is none yet.
pub fn bring(app: &AppHandle, label: &str) -> tauri::Result<WebviewWindow> {
    let main = main(app)?;
    let window = match over(app, label) {
        Some(window) => window,
        None => build(app, label)?,
    };
    window.set_position(main.outer_position()?)?;
    window.set_size(main.outer_size()?)?;
    show_pointer(app, false);
    front::show(&window);
    window.set_focus()?;
    Ok(window)
}

fn build(app: &AppHandle, label: &str) -> tauri::Result<WebviewWindow> {
    // WebView2 windows of one app must start their browser the same way.
    let args = app
        .config()
        .app
        .windows
        .first()
        .and_then(|window| window.additional_browser_args.clone())
        .unwrap_or_default();
    WebviewWindowBuilder::new(app, label, WebviewUrl::default())
        .title(format!("avalon {label}"))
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

/// The window covers avalon: its page rests.
pub fn rest(app: &AppHandle) {
    if let Ok(main) = main(app) {
        let page: &Webview = main.as_ref();
        let _ = main.emit("aside", true);
        let _ = page.hide();
        pads::leave(main.label());
    }
}

/// avalon wakes behind the window, which still covers it.
pub fn wake(app: &AppHandle) {
    if let Ok(main) = main(app) {
        let page: &Webview = main.as_ref();
        let _ = page.show();
        let _ = main.emit("aside", false);
    }
}

/// The window has faded away: avalon has the front.
pub fn leave(app: &AppHandle, label: &str) {
    if let Ok(main) = main(app) {
        let _ = main.set_focus();
    }
    if let Some(window) = over(app, label) {
        front::hide(&window);
    }
    show_pointer(app, true);
}

/// The system's own pointer. A window only just shown draws an arrow until its
/// page is there, and what is under it (a web page) one of its own, or a hand,
/// for whatever avalon's cursor comes over: so it is put away before the window
/// is seen, for as long as it is.
fn show_pointer(app: &AppHandle, shown: bool) {
    #[cfg(windows)]
    let _ = app.run_on_main_thread(move || under::show_pointer(shown));
    #[cfg(not(windows))]
    let _ = (app, shown);
}

fn main(app: &AppHandle) -> tauri::Result<WebviewWindow> {
    app.get_webview_window("main")
        .ok_or(tauri::Error::WindowNotFound)
}

pub fn over(app: &AppHandle, label: &str) -> Option<WebviewWindow> {
    app.get_webview_window(label)
}

/// Has the main thread do it, and waits.
pub fn on_main<T: Send + 'static>(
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

#[cfg(windows)]
pub use under::{Under, hide_under, make_under, show_under};

#[cfg(windows)]
mod under {
    use std::{cell::Cell, sync::OnceLock};

    use tauri::AppHandle;
    use windows::{
        Win32::{
            Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM},
            Graphics::Gdi::{BLACK_BRUSH, GetStockObject, HBRUSH},
            System::LibraryLoader::GetModuleHandleW,
            UI::WindowsAndMessaging::{
                CreateWindowExW, DefWindowProcW, GetWindowRect, RegisterClassW, SW_HIDE,
                SWP_NOACTIVATE, SWP_SHOWWINDOW, SetCursor, SetWindowPos, ShowCursor, ShowWindow,
                WNDCLASSW,
                WS_CLIPCHILDREN, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP,
            },
        },
        core::{Error, PCWSTR, Result, w},
    };

    /// The black window the engine draws in.
    pub struct Under {
        pub window: HWND,
        pub height: i32,
    }

    /// Makes it right behind the window called `label` and as large. On the main
    /// thread, which is then the one to destroy it.
    pub fn make_under(app: &AppHandle, label: &str) -> Result<Under> {
        let window = unsafe { make_frame() }?;
        let height = show_under(app, label, window)?;
        Ok(Under { window, height })
    }

    /// Puts it there, again if it was hidden. Returns its height.
    pub fn show_under(app: &AppHandle, label: &str, window: HWND) -> Result<i32> {
        let over = super::over(app, label).ok_or_else(Error::empty)?;
        let over = HWND(over.hwnd().map_err(|_| Error::empty())?.0);
        // SAFETY: both windows are there, and this is the thread they live on.
        unsafe {
            let mut rect = RECT::default();
            GetWindowRect(over, &mut rect)?;
            let (width, height) = (rect.right - rect.left, rect.bottom - rect.top);
            SetWindowPos(
                window,
                Some(over),
                rect.left,
                rect.top,
                width,
                height,
                SWP_NOACTIVATE | SWP_SHOWWINDOW,
            )?;
            Ok(height)
        }
    }

    /// Out of sight, with what is drawn in it.
    pub fn hide_under(window: HWND) {
        // SAFETY: a window that is not there is only not hidden.
        let _ = unsafe { ShowWindow(window, SW_HIDE) };
    }

    /// On the main thread: Windows counts these for the thread the windows live on,
    /// so it is put away once, however often that is asked, and shown again once.
    pub fn show_pointer(shown: bool) {
        thread_local!(static SHOWN: Cell<bool> = const { Cell::new(true) });
        if SHOWN.replace(shown) == shown {
            return;
        }
        // SAFETY: nothing is pointed at. What it was last drawn as is gone before it comes back.
        unsafe {
            if shown {
                SetCursor(None);
            }
            ShowCursor(shown);
        }
    }

    unsafe fn make_frame() -> Result<HWND> {
        const CLASS: PCWSTR = w!("avalon-under");
        static REGISTERED: OnceLock<()> = OnceLock::new();

        unsafe extern "system" fn proc(
            window: HWND,
            message: u32,
            w: WPARAM,
            l: LPARAM,
        ) -> LRESULT {
            // SAFETY: passed on just as it came.
            unsafe { DefWindowProcW(window, message, w, l) }
        }

        // SAFETY: the class and its name live as long as the program.
        unsafe {
            let instance = GetModuleHandleW(None)?.into();
            REGISTERED.get_or_init(|| {
                RegisterClassW(&WNDCLASSW {
                    lpfnWndProc: Some(proc),
                    hInstance: instance,
                    hbrBackground: HBRUSH(GetStockObject(BLACK_BRUSH).0),
                    lpszClassName: CLASS,
                    ..Default::default()
                });
            });
            CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                CLASS,
                w!("avalon under"),
                WS_POPUP | WS_CLIPCHILDREN,
                0,
                0,
                1,
                1,
                None,
                None,
                Some(instance),
                None,
            )
        }
    }
}
