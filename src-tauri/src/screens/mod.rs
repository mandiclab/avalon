//! The screen avalon lives on. By default the main one, as Windows has it. The
//! user may choose another (a TV): then, for as long as avalon runs, that one
//! is the only screen on, so games open on it too and nothing else sets the
//! beat the picture is drawn to (a TV that repeats a monitor tears: the two
//! never refresh at the same moment). When avalon closes, the screens are put
//! back as the user had them.
//!
//! The layout is only borrowed: Windows is never asked to remember it, so its
//! own memory still holds the user's, and that is what it is given back from.
//! If avalon is cut short, the next start (or a restart of the computer) does.

#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as system;

#[cfg(not(windows))]
mod system {
    //! Elsewhere avalon stays on the main screen.
    pub fn connected() -> Vec<super::Screen> {
        Vec::new()
    }
    pub fn only(_id: &str) -> Result<bool, String> {
        Err("avalon can't choose a screen here".to_owned())
    }
    pub fn give_back() {}
    pub fn fit(_window: &tauri::WebviewWindow) {}
    pub fn on_change(_window: &tauri::WebviewWindow, _changed: impl Fn() + Send + Sync + 'static) {}
}

use std::{
    fs,
    path::PathBuf,
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicU64, Ordering},
    },
    thread,
    time::Duration,
};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager, State, WebviewWindow};

use crate::{
    commands::{CommandError, CommandResult},
    log,
};

/// Screens coming and going are told of several times in a row: it is over
/// once nothing more is heard for this long.
const SETTLED: Duration = Duration::from_millis(600);

/// A screen connected to this computer.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Screen {
    /// Windows' own name for this screen on this connector.
    pub id: String,
    /// What its maker calls it ("HISENSE").
    pub name: String,
}

/// What is kept on disk.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Saved {
    /// The screen the user chose; none: the main one.
    chosen: Option<Screen>,
    /// The other screens are off because of avalon.
    borrowed: bool,
}

struct Now {
    saved: Saved,
    /// The screen in use: the chosen one, or one being tried before it is kept.
    using: Option<Screen>,
    /// It was connected when last looked.
    present: bool,
}

pub struct Screens {
    file: PathBuf,
    now: Mutex<Now>,
}

impl Screens {
    /// Reads the choice, and goes to that screen if it is there. To be called
    /// before avalon has a window, so it opens in its place.
    pub fn open(file: PathBuf) -> Self {
        let saved: Saved = fs::read_to_string(&file)
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default();
        let screens = Self {
            file,
            now: Mutex::new(Now {
                using: saved.chosen.clone(),
                saved,
                present: false,
            }),
        };
        // On failure avalon opens on the main screen, as without a choice.
        if let Err(error) = screens.settle(&mut screens.lock()) {
            log::note("screens", error);
        }
        screens
    }

    fn lock(&self) -> MutexGuard<'_, Now> {
        self.now.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Brings the screens in line with the one in use: it alone, if it is
    /// connected; otherwise as the user has them.
    fn settle(&self, now: &mut Now) -> Result<(), String> {
        let there = now
            .using
            .as_ref()
            .and_then(|screen| find(&system::connected(), screen));
        now.present = there.is_some();
        let Some(screen) = there else {
            self.give_back(now);
            return Ok(());
        };
        // Noted first: cut short in between, the next start still gives them back.
        let before = now.saved.borrowed;
        self.note_borrowed(now, true);
        match system::only(&screen.id) {
            Ok(true) => Ok(()),
            // It was the only one already, by the user's own doing unless noted before.
            Ok(false) => {
                self.note_borrowed(now, before);
                Ok(())
            }
            Err(error) => {
                self.note_borrowed(now, before);
                Err(error)
            }
        }
    }

    fn give_back(&self, now: &mut Now) {
        if now.saved.borrowed {
            system::give_back();
            self.note_borrowed(now, false);
        }
    }

    fn note_borrowed(&self, now: &mut Now, borrowed: bool) {
        if now.saved.borrowed != borrowed {
            now.saved.borrowed = borrowed;
            let _ = self.save(&now.saved);
        }
    }

    fn save(&self, saved: &Saved) -> Result<(), String> {
        let failed = |e: &dyn std::fmt::Display| format!("could not save the screen: {e}");
        let text = serde_json::to_string_pretty(saved).map_err(|e| failed(&e))?;
        if let Some(dir) = self.file.parent() {
            fs::create_dir_all(dir).map_err(|e| failed(&e))?;
        }
        let tmp = self.file.with_extension("json.tmp");
        fs::write(&tmp, text).map_err(|e| failed(&e))?;
        fs::rename(&tmp, &self.file).map_err(|e| failed(&e))
    }

    /// avalon is closing: the user's screens as they were.
    pub fn close(&self) {
        self.give_back(&mut self.lock());
    }

    /// The screens have changed. One that was away and is back (a TV turned
    /// off and on) is gone to again; whatever else the user does with them
    /// (Windows+P) stays as they did it.
    fn changed(&self) {
        let mut now = self.lock();
        let present = now
            .using
            .as_ref()
            .is_some_and(|screen| find(&system::connected(), screen).is_some());
        if present && !now.present {
            if let Err(error) = self.settle(&mut now) {
                log::note("screens", error);
            }
        }
        now.present = present;
    }
}

/// The screen among those connected: on the same connector, or else the only
/// one of its name (it was moved to another).
fn find(connected: &[Screen], wanted: &Screen) -> Option<Screen> {
    connected
        .iter()
        .find(|screen| screen.id == wanted.id)
        .or_else(|| {
            let mut named = connected.iter().filter(|screen| screen.name == wanted.name);
            named.next().filter(|_| named.next().is_none())
        })
        .cloned()
}

/// Keeps avalon's windows filling their screen whatever happens to the
/// screens, and goes back to the chosen one when it returns.
pub fn watch(app: &AppHandle, main: &WebviewWindow) {
    static LAST: AtomicU64 = AtomicU64::new(0);
    let app = app.clone();
    system::on_change(main, move || {
        let change = LAST.fetch_add(1, Ordering::SeqCst) + 1;
        let app = app.clone();
        thread::spawn(move || {
            thread::sleep(SETTLED);
            if LAST.load(Ordering::SeqCst) != change {
                return;
            }
            app.state::<Arc<Screens>>().changed();
            fit(&app);
        });
    });
}

fn fit(app: &AppHandle) {
    for window in app.webview_windows().values() {
        system::fit(window);
    }
}

/// The screens there are, and the chosen one (which may not be connected).
#[derive(Serialize)]
pub struct Choice {
    connected: Vec<Screen>,
    chosen: Option<Screen>,
}

#[tauri::command(async)]
pub fn screens(state: State<'_, Arc<Screens>>) -> Choice {
    Choice {
        connected: system::connected(),
        chosen: state.lock().saved.chosen.clone(),
    }
}

/// Goes to a screen (null: the main one) to see whether it shows a picture.
/// Nothing is saved until `screen_keep`.
#[tauri::command(async)]
pub fn screen_try(
    app: AppHandle,
    window: WebviewWindow,
    state: State<'_, Arc<Screens>>,
    screen: Option<Screen>,
) -> CommandResult<()> {
    let result = {
        let mut now = state.lock();
        let before = now.using.clone();
        now.using = screen;
        let result = state.settle(&mut now);
        if result.is_err() {
            now.using = before;
        }
        result
    };
    fit(&app);
    let _ = window.set_focus();
    result.map_err(CommandError::from)
}

/// The screen in use is the one from now on.
#[tauri::command(async)]
pub fn screen_keep(state: State<'_, Arc<Screens>>) -> CommandResult<()> {
    let mut now = state.lock();
    now.saved.chosen = now.using.clone();
    state.save(&now.saved).map_err(CommandError::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn screen(id: &str, name: &str) -> Screen {
        Screen {
            id: id.to_owned(),
            name: name.to_owned(),
        }
    }

    #[test]
    fn a_screen_is_found_on_its_connector_or_by_its_only_name() {
        let tv = screen("hdmi-1", "HISENSE");
        let monitor = screen("dp-1", "LG");
        let connected = [monitor.clone(), tv.clone()];
        assert_eq!(find(&connected, &tv), Some(tv.clone()));
        assert_eq!(find(&connected, &screen("hdmi-2", "HISENSE")), Some(tv));
        assert_eq!(find(&[monitor], &screen("hdmi-1", "HISENSE")), None);
    }

    #[test]
    fn two_of_the_same_name_are_not_guessed_between() {
        let connected = [screen("dp-1", "LG"), screen("dp-2", "LG")];
        assert_eq!(find(&connected, &screen("dp-3", "LG")), None);
    }
}
