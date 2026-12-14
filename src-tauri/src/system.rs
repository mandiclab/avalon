//! The console-style system menu: the controller's main button (Xbox, PS, ...)
//! and what the menu can do (leave avalon, shut the computer down).

use std::process::Command;

use tauri::AppHandle;

use crate::commands::CommandError;

/// Closes avalon.
#[tauri::command]
pub fn exit_app(app: AppHandle) {
    app.exit(0);
}

/// Shuts the computer down right away, like a console's power option.
#[tauri::command(async)]
pub fn shut_down() -> Result<(), CommandError> {
    let (program, args): (&str, &[&str]) = if cfg!(windows) {
        ("shutdown", &["/s", "/t", "0"])
    } else if cfg!(target_os = "macos") {
        (
            "osascript",
            &["-e", "tell application \"System Events\" to shut down"],
        )
    } else {
        ("systemctl", &["poweroff"])
    };
    Command::new(program)
        .args(args)
        .spawn()
        .map(drop)
        .map_err(|e| CommandError::from(format!("could not shut down: {e}")))
}

/// Watches the Xbox button. Browsers never see it on Windows (XInput leaves it
/// out), so it is read here through `XInputGetStateEx` and sent to the UI as
/// the `guide` event, once per press. Other controllers (DualSense, ...) report
/// their main button to the UI directly.
#[cfg(windows)]
pub fn watch_guide_button(app: AppHandle) {
    use std::{thread, time::Duration};

    use tauri::Emitter;

    const POLL: Duration = Duration::from_millis(16);
    const IDLE_POLL: Duration = Duration::from_millis(500);
    const MAX_CONTROLLERS: u32 = 4;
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
        loop {
            let mut any_connected = false;
            let mut down = false;
            for user in 0..MAX_CONTROLLERS {
                let mut state = State::default();
                // SAFETY: `state` is a valid, writable XINPUT_STATE-sized buffer.
                if unsafe { XInputGetStateEx(user, &mut state) } == CONNECTED {
                    any_connected = true;
                    down |= state.gamepad.buttons & GUIDE != 0;
                }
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
            thread::sleep(if any_connected { POLL } else { IDLE_POLL });
        }
    });
}

#[cfg(not(windows))]
pub fn watch_guide_button(_app: AppHandle) {}
