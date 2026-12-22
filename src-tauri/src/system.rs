//! The console-style system menu: the controller's main button (Xbox, PS, ...)
//! and what the menu can do (leave avalon, put the computer to sleep, restart
//! it or shut it down).

use std::process::Command;

use tauri::{AppHandle, WebviewWindow};

use crate::commands::{CommandError, CommandResult};

/// Closes avalon.
#[tauri::command]
pub fn exit_app(app: AppHandle) {
    app.exit(0);
}

/// Shuts the computer down right away, like a console's power option.
#[tauri::command(async)]
pub fn shut_down() -> CommandResult<()> {
    ask(
        &["shutdown", "/s", "/t", "0"],
        "shut down",
        &["systemctl", "poweroff"],
        "shut down",
    )
}

/// Turns it off and on again, right away.
#[tauri::command(async)]
pub fn restart() -> CommandResult<()> {
    ask(
        &["shutdown", "/r", "/t", "0"],
        "restart",
        &["systemctl", "reboot"],
        "restart",
    )
}

/// Puts the computer to sleep: it wakes with avalon (and a game behind it) as it was left.
#[tauri::command(async)]
pub fn sleep(window: WebviewWindow) -> CommandResult<()> {
    #[cfg(windows)]
    return sleeping::sleep(&window)
        .map_err(|e| CommandError::from(format!("the computer could not go to sleep: {e}")));
    #[cfg(not(windows))]
    {
        let _ = window;
        ask(&[], "sleep", &["systemctl", "suspend"], "go to sleep")
    }
}

/// Has the system do it: by its own program on Windows and Linux, by asking System Events on a Mac.
fn ask(windows: &[&str], mac: &str, linux: &[&str], what: &str) -> CommandResult<()> {
    let mac = [
        "osascript",
        "-e",
        &format!("tell application \"System Events\" to {mac}"),
    ];
    let command = if cfg!(windows) {
        windows
    } else if cfg!(target_os = "macos") {
        &mac
    } else {
        linux
    };
    Command::new(command[0])
        .args(&command[1..])
        .spawn()
        .map(drop)
        .map_err(|e| CommandError::from(format!("the computer could not {what}: {e}")))
}

#[cfg(windows)]
mod sleeping {
    use tauri::WebviewWindow;
    use windows::{
        Win32::{
            Foundation::{CloseHandle, HANDLE, HWND, LPARAM, WPARAM},
            Security::{
                AdjustTokenPrivileges, LUID_AND_ATTRIBUTES, LookupPrivilegeValueW,
                SE_PRIVILEGE_ENABLED, SE_SHUTDOWN_NAME, TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES,
                TOKEN_QUERY,
            },
            System::{
                Power::{GetPwrCapabilities, SYSTEM_POWER_CAPABILITIES, SetSuspendState},
                Threading::{GetCurrentProcess, OpenProcessToken},
            },
            UI::WindowsAndMessaging::{PostMessageW, SC_MONITORPOWER, WM_SYSCOMMAND},
        },
        core::{Error, Result},
    };

    pub fn sleep(window: &WebviewWindow) -> Result<()> {
        // SAFETY: plain calls; the window is avalon's own.
        unsafe {
            if stays_awake() {
                // Such a computer (most new laptops) has no sleep to be put into:
                // it goes there by itself as its screen goes out.
                let window = HWND(window.hwnd().map_err(|_| Error::empty())?.0);
                const OFF: isize = 2;
                return PostMessageW(
                    Some(window),
                    WM_SYSCOMMAND,
                    WPARAM(SC_MONITORPOWER as usize),
                    LPARAM(OFF),
                );
            }
            may_sleep()?;
            if SetSuspendState(false, false, false) {
                Ok(())
            } else {
                Err(Error::from_thread())
            }
        }
    }

    /// "Modern Standby": the computer never sleeps the old way.
    pub unsafe fn stays_awake() -> bool {
        let mut can = SYSTEM_POWER_CAPABILITIES::default();
        // SAFETY: `can` is there to be written to.
        let known = unsafe { GetPwrCapabilities(&mut can) };
        known && can.AoAc
    }

    /// Windows lets a program do this only once it has said that it means to.
    pub unsafe fn may_sleep() -> Result<()> {
        let mut token = HANDLE::default();
        // SAFETY: the token is this program's own, and closed when done with.
        unsafe {
            OpenProcessToken(
                GetCurrentProcess(),
                TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY,
                &mut token,
            )?;
            let mut wanted = TOKEN_PRIVILEGES {
                PrivilegeCount: 1,
                Privileges: [LUID_AND_ATTRIBUTES {
                    Attributes: SE_PRIVILEGE_ENABLED,
                    ..Default::default()
                }],
            };
            let done =
                LookupPrivilegeValueW(None, SE_SHUTDOWN_NAME, &mut wanted.Privileges[0].Luid)
                    .and_then(|()| {
                        AdjustTokenPrivileges(token, false, Some(&wanted), 0, None, None)
                    });
            let _ = CloseHandle(token);
            done
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        /// Everything up to the sleep itself.
        #[test]
        fn is_allowed_to_sleep() {
            // SAFETY: neither puts anything to sleep.
            unsafe {
                stays_awake();
                may_sleep().unwrap();
            }
        }
    }
}

/// Watches the Xbox button. Browsers never see it on Windows (XInput leaves it
/// out), so it is read here through `XInputGetStateEx` and sent to the UI as
/// the `guide` event, once per press. Other controllers (DualSense, ...) report
/// their main button to the UI directly.
#[cfg(windows)]
pub fn watch_guide_button(app: AppHandle) {
    use std::{
        thread,
        time::{Duration, Instant},
    };

    use tauri::Emitter;

    const POLL: Duration = Duration::from_millis(16);
    /// How often a place without a controller is asked whether there is one now. Asking an empty one
    /// has Windows search for devices: at every poll, four of them cost 5 % of a processor core.
    const IDLE_POLL: Duration = Duration::from_millis(500);
    const MAX_CONTROLLERS: usize = 4;
    const GUIDE: u16 = 0x0400;
    const CONNECTED: u32 = 0; // ERROR_SUCCESS

    #[repr(C)]
    #[derive(Default)]
    struct Gamepad {
        buttons: u16,
        left_trigger: u8,
        right_trigger: u8,
        thumbs: [i16; 4],
    }

    #[repr(C)]
    #[derive(Default)]
    struct State {
        packet: u32,
        gamepad: Gamepad,
    }

    // Undocumented but stable since Windows 8: the only call that reports the
    // guide button. Ordinal 100 of xinput1_4.dll.
    #[link(name = "xinput1_4", kind = "raw-dylib")]
    unsafe extern "system" {
        #[link_ordinal(100)]
        fn XInputGetStateEx(user: u32, state: *mut State) -> u32;
    }

    thread::spawn(move || {
        let mut was_down = false;
        let mut connected = [false; MAX_CONTROLLERS];
        let mut asked_all: Option<Instant> = None;
        loop {
            let ask_all = asked_all.is_none_or(|at| at.elapsed() >= IDLE_POLL);
            if ask_all {
                asked_all = Some(Instant::now());
            }
            let mut down = false;
            for (user, connected) in (0u32..).zip(&mut connected) {
                if !*connected && !ask_all {
                    continue;
                }
                let mut state = State::default();
                // SAFETY: `state` is a valid, writable XINPUT_STATE-sized buffer.
                *connected = unsafe { XInputGetStateEx(user, &mut state) } == CONNECTED;
                down |= *connected && state.gamepad.buttons & GUIDE != 0;
            }
            if down && !was_down {
                // While a game is played the button is the overlay's; otherwise avalon's menu.
                if crate::play::playing().is_some() {
                    crate::overlay::toggle(&app);
                } else {
                    let _ = app.emit("guide", ());
                }
            }
            was_down = down;
            thread::sleep(if connected.contains(&true) {
                POLL
            } else {
                IDLE_POLL
            });
        }
    });
}

#[cfg(not(windows))]
pub fn watch_guide_button(_app: AppHandle) {}
