//! Where avalon has no engine for films, they open in the user's own player.

use std::path::Path;

use tauri::AppHandle;

use super::{Control, Start};
use crate::commands::{CommandError, CommandResult};

/// Opens it outside of avalon; true: there is nothing more to do.
pub fn elsewhere(film: &Path) -> bool {
    let _ = open::that_detached(film);
    true
}

pub fn ready() -> bool {
    true
}

pub fn begin(_app: &AppHandle, _film: &Path, _start: Start) -> CommandResult<()> {
    Err(CommandError::from(
        "Films play in avalon on Windows only".to_owned(),
    ))
}

pub fn control(_control: &Control) {}
pub fn end(_app: &AppHandle) {}
