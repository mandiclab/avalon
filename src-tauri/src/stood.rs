//! A game in full screen stays there. Some of them fall out of it as the
//! overlay takes the front (they stand in a small window behind it) and do not
//! find the way back by themselves. So how the game's window stood is
//! remembered as the overlay comes, and if it is smaller once the game has the
//! front again, avalon puts it back: a window is made as large as it was, and
//! a game that had the screen in a size of its own is asked for full screen
//! with Alt+Enter, as anyone would at the keyboard. Nothing is done to a game
//! that finds its own way, or that was in a window all along.

#[cfg(windows)]
pub use windows_only::*;

#[cfg(not(windows))]
mod elsewhere {
    pub fn remember(_window: usize) {}
    pub fn put_back(_window: usize) {}
}
#[cfg(not(windows))]
pub use elsewhere::*;

#[cfg(windows)]
mod windows_only {
    use std::{
        ffi::c_void,
        sync::{
            Mutex, PoisonError,
            atomic::{AtomicU64, Ordering},
        },
        thread,
        time::{Duration, Instant},
    };

    use windows::Win32::{
        Foundation::{HWND, RECT},
        Graphics::Gdi::{
            GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
        },
        UI::WindowsAndMessaging::{
            GetForegroundWindow, GetWindowRect, IsIconic, IsWindow, SWP_ASYNCWINDOWPOS,
            SWP_NOACTIVATE, SWP_NOZORDER, SetWindowPos,
        },
    };

    use crate::{log, mouse};

    /// The game is given this long to have the front, and then this long to find its own way.
    const FRONT_WAIT: Duration = Duration::from_secs(3);
    const OWN_WAY: Duration = Duration::from_millis(900);
    /// What avalon asked for has happened by then.
    const SETTLES: Duration = Duration::from_millis(700);
    const LOOKS: Duration = Duration::from_millis(100);
    /// A window short of its screen by no more than this many pixels has all of it.
    const SLACK: i32 = 8;

    /// How a window stood, and the screen under it.
    #[derive(Clone, Copy, Debug, PartialEq)]
    struct Stood {
        window: usize,
        at: RECT,
        screen: RECT,
    }

    #[derive(Debug, PartialEq)]
    enum Need {
        Nothing,
        /// The screen is as it was, the window is not.
        Place,
        /// The game had set the screen's own size, which went with its full screen.
        FullScreen,
    }

    static STOOD: Mutex<Option<Stood>> = Mutex::new(None);
    /// Each time the overlay comes or goes: what was under way for the last one stops.
    static TURN: AtomicU64 = AtomicU64::new(0);

    fn size(rect: RECT) -> (i32, i32) {
        (rect.right - rect.left, rect.bottom - rect.top)
    }

    impl Stood {
        fn now(window: usize) -> Option<Self> {
            let handle = HWND(window as *mut c_void);
            let mut at = RECT::default();
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            // SAFETY: plain questions about a window, which fail on a stale one.
            unsafe {
                if !IsWindow(Some(handle)).as_bool() || IsIconic(handle).as_bool() {
                    return None;
                }
                GetWindowRect(handle, &mut at).ok()?;
                let screen = MonitorFromWindow(handle, MONITOR_DEFAULTTONEAREST);
                GetMonitorInfoW(screen, &mut info).ok().ok()?;
            }
            Some(Self {
                window,
                at,
                screen: info.rcMonitor,
            })
        }

        fn full(&self) -> bool {
            let (at, screen) = (self.at, self.screen);
            at.left <= screen.left + SLACK
                && at.top <= screen.top + SLACK
                && at.right >= screen.right - SLACK
                && at.bottom >= screen.bottom - SLACK
        }

        fn needs(&self, now: &Self) -> Need {
            if now.full() || !self.full() {
                Need::Nothing
            } else if size(self.screen) == size(now.screen) {
                Need::Place
            } else {
                Need::FullScreen
            }
        }
    }

    impl std::fmt::Display for Stood {
        fn fmt(&self, to: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            let ((width, height), (across, down)) = (size(self.at), size(self.screen));
            write!(to, "{width}x{height} on a screen of {across}x{down}")
        }
    }

    /// The overlay is about to come over this window.
    pub fn remember(window: usize) {
        TURN.fetch_add(1, Ordering::SeqCst);
        let now = Stood::now(window);
        let mut stood = STOOD.lock().unwrap_or_else(PoisonError::into_inner);
        // Called up again before the game was put back: how it stood at first still holds.
        if stood.is_some_and(|before| before.window == window) {
            return;
        }
        *stood = now.filter(Stood::full);
    }

    /// The game has been given the front again.
    pub fn put_back(window: usize) {
        let turn = TURN.fetch_add(1, Ordering::SeqCst) + 1;
        let stood = *STOOD.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(stood) = stood.filter(|stood| stood.window == window) else {
            return;
        };
        thread::spawn(move || {
            let current = || TURN.load(Ordering::SeqCst) == turn;
            help(&stood, &current);
            let mut kept = STOOD.lock().unwrap_or_else(PoisonError::into_inner);
            if current() {
                *kept = None;
            }
        });
    }

    fn in_front(window: usize) -> bool {
        // SAFETY: a plain question.
        unsafe { GetForegroundWindow().0 as usize == window }
    }

    fn help(stood: &Stood, current: &impl Fn() -> bool) {
        let since = Instant::now();
        while !in_front(stood.window) && since.elapsed() < FRONT_WAIT {
            thread::sleep(LOOKS);
        }
        thread::sleep(OWN_WAY);
        let need = || {
            if !current() {
                return Need::Nothing;
            }
            Stood::now(stood.window).map_or(Need::Nothing, |now| stood.needs(&now))
        };
        let first = need();
        if first == Need::Nothing {
            return;
        }
        if let Some(now) = Stood::now(stood.window) {
            log::note("game", format!("it stood {stood}, and came back {now}"));
        }
        if first == Need::Place {
            let ((width, height), at) = (size(stood.at), stood.at);
            // SAFETY: a plain call on a window; a stale one only makes it fail.
            let _ = unsafe {
                SetWindowPos(
                    HWND(stood.window as *mut c_void),
                    None,
                    at.left,
                    at.top,
                    width,
                    height,
                    SWP_ASYNCWINDOWPOS | SWP_NOACTIVATE | SWP_NOZORDER,
                )
            };
            thread::sleep(SETTLES);
        }
        // The keys go to whatever has the front: only while that is the game.
        if need() != Need::Nothing && in_front(stood.window) {
            mouse::alt_enter();
            thread::sleep(SETTLES);
        }
        if let Some(now) = Stood::now(stood.window) {
            log::note("game", format!("put back, it stands {now}"));
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn stood(width: i32, height: i32, across: i32, down: i32) -> Stood {
            let rect = |right, bottom| RECT {
                left: 0,
                top: 0,
                right,
                bottom,
            };
            Stood {
                window: 1,
                at: rect(width, height),
                screen: rect(across, down),
            }
        }

        #[test]
        fn only_a_game_that_fell_out_of_full_screen_is_put_back() {
            let borderless = stood(3840, 2160, 3840, 2160);
            let own_size = stood(1920, 1080, 1920, 1080);
            let fallen = stood(1920, 1080, 3840, 2160);
            assert_eq!(borderless.needs(&borderless), Need::Nothing);
            assert_eq!(borderless.needs(&fallen), Need::Place);
            assert_eq!(own_size.needs(&fallen), Need::FullScreen);
            assert_eq!(own_size.needs(&own_size), Need::Nothing);
            // It was in a window all along.
            assert_eq!(fallen.needs(&stood(1280, 720, 3840, 2160)), Need::Nothing);
        }
    }
}
