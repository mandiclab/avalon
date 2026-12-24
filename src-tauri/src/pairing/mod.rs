//! Pairing a controller over Bluetooth without a mouse. While the screen for it
//! is open avalon looks for controllers that ask to be paired (someone holds
//! their button for it), and pairs them as they are found: the one being paired
//! cannot press anything itself.

#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as system;
// Its reading of an answer can be tried anywhere.
#[cfg(any(target_os = "linux", test))]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
mod linux;
#[cfg(target_os = "linux")]
use linux as system;
#[cfg(not(any(windows, target_os = "linux")))]
mod elsewhere;
#[cfg(not(any(windows, target_os = "linux")))]
use elsewhere as system;

use std::{
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    thread,
};

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::{
    commands::{CommandError, CommandResult},
    log,
};

const EVENT: &str = "pairing";

/// The computer's Bluetooth.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)] // Not every system tells all of them.
enum Bluetooth {
    On,
    Off,
    /// The computer has none.
    Missing,
    /// It is paired in the system's own settings, which are open now.
    Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
enum Stage {
    /// Paired earlier, but not connected. It may be turned off, or no longer know
    /// this computer: the user says whether the old pairing is let go of.
    Known,
    Pairing,
    Paired,
    Failed,
}

#[derive(Clone, Debug, Serialize)]
struct Found {
    id: String,
    name: String,
    stage: Stage,
}

#[derive(Clone, Serialize)]
struct Told {
    bluetooth: Bluetooth,
    found: Vec<Found>,
}

/// One looking, from the opening of the screen to its closing.
struct Look {
    app: AppHandle,
    going: AtomicBool,
    told: Mutex<Told>,
}

static LOOK: Mutex<Option<Arc<Look>>> = Mutex::new(None);

fn locked<T>(what: &Mutex<T>) -> MutexGuard<'_, T> {
    what.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Look {
    fn going(&self) -> bool {
        self.going.load(Ordering::Relaxed)
    }

    fn change(&self, change: impl FnOnce(&mut Told)) {
        let mut told = locked(&self.told);
        change(&mut told);
        if self.going() {
            let _ = self.app.emit(EVENT, told.clone());
        }
    }

    fn bluetooth(&self, bluetooth: Bluetooth) {
        self.change(|told| told.bluetooth = bluetooth);
    }

    /// One asks to be paired. New, it is; known from earlier, the user is asked.
    fn found(self: &Arc<Self>, id: &str, name: &str, known: bool) {
        if locked(&self.told).found.iter().any(|found| found.id == id) {
            return;
        }
        let stage = if known { Stage::Known } else { Stage::Pairing };
        self.change(|told| {
            told.found.push(Found {
                id: id.to_owned(),
                name: name.to_owned(),
                stage,
            });
        });
        if !known {
            self.pair(id, false);
        }
    }

    fn pair(self: &Arc<Self>, id: &str, again: bool) {
        self.stage(id, Stage::Pairing);
        let (look, id) = (Arc::clone(self), id.to_owned());
        thread::spawn(move || match system::pair(&id, again) {
            Ok(()) => look.stage(&id, Stage::Paired),
            Err(error) => {
                log::note(
                    "pairing",
                    format!("a controller could not be paired: {error}"),
                );
                look.stage(&id, Stage::Failed);
            }
        });
    }

    fn stage(&self, id: &str, stage: Stage) {
        self.change(|told| {
            if let Some(found) = told.found.iter_mut().find(|found| found.id == id) {
                found.stage = stage;
            }
        });
    }
}

/// Begins to look; what is found comes as the `pairing` event.
#[tauri::command]
pub fn pairing_begin(app: AppHandle) {
    pairing_end();
    let look = Arc::new(Look {
        app,
        going: AtomicBool::new(true),
        told: Mutex::new(Told {
            bluetooth: Bluetooth::On,
            found: Vec::new(),
        }),
    });
    *locked(&LOOK) = Some(Arc::clone(&look));
    thread::spawn(move || {
        if let Err(error) = system::look(&look) {
            log::note("pairing", format!("cannot look for controllers: {error}"));
            look.bluetooth(Bluetooth::Missing);
        }
    });
}

#[tauri::command]
pub fn pairing_end() {
    if let Some(look) = locked(&LOOK).take() {
        look.going.store(false, Ordering::Relaxed);
    }
}

/// Pairs one that was found, letting go of its earlier pairing.
#[tauri::command]
pub fn pairing_again(id: String) {
    if let Some(look) = locked(&LOOK).clone() {
        look.pair(&id, true);
    }
}

/// Turns the computer's Bluetooth on.
#[tauri::command(async)]
pub fn pairing_bluetooth_on() -> CommandResult<()> {
    system::turn_on()
        .map_err(|error| CommandError::from(format!("Bluetooth cannot be turned on: {error}")))
}

/// Whether what calls itself `name` is a controller. Most say what they are;
/// this is for those that do not (yet).
fn named_as_one(name: &str) -> bool {
    let name = name.to_lowercase();
    ["controller", "gamepad", "dualsense", "dualshock", "joy-con"]
        .iter()
        .any(|word| name.contains(word))
}

#[cfg(test)]
mod tests {
    use super::named_as_one;

    #[test]
    fn controllers_are_known_by_name() {
        for name in [
            "DualSense Wireless Controller",
            "Wireless Controller",
            "Xbox Wireless Controller",
            "Steam Controller",
        ] {
            assert!(named_as_one(name), "{name}");
        }
        assert!(!named_as_one("Vuk's headphones"));
        assert!(!named_as_one(""));
    }
}
