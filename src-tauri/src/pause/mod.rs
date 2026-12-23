//! A game stopped in its place, and set going again from the overlay. Nothing
//! is put into it: the system gives its program no turns for a while. Only a
//! game that is played alone and has no anti-cheat is ever stopped
//! (`may_pause` in avalon-core), and it goes on before it has the front again,
//! or when avalon ends, however it ends.

#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as system;
// Its reading of an answer can be tried anywhere.
#[cfg(any(not(windows), test))]
#[cfg_attr(windows, allow(dead_code))]
mod elsewhere;
#[cfg(not(windows))]
use elsewhere as system;

use std::sync::{Mutex, PoisonError};

use avalon_core::GameId;

/// What is stopped now; let go of, it goes on.
static STOPPED: Mutex<Option<system::Stopped>> = Mutex::new(None);

/// Stops the game, whose window belongs to `process` (0: not known).
pub fn pause(id: &GameId, process: u32) -> Result<(), String> {
    let mut stopped = STOPPED.lock().unwrap_or_else(PoisonError::into_inner);
    if stopped.is_none() {
        *stopped = Some(system::stop(id, process)?);
    }
    Ok(())
}

/// It goes on, if it was stopped.
pub fn resume() {
    let stopped = STOPPED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .take();
    drop(stopped);
}

pub fn is_paused() -> bool {
    STOPPED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .is_some()
}
