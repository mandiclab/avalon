//! The UI's API: thin wrappers over `avalon-core`. All I/O happens off the main
//! thread (`async`) so the window never stutters while the disk is read.

use std::sync::{MutexGuard, PoisonError};

use avalon_core::{Game, GameId, Library};
use serde::Serialize;
use tauri::State;

use crate::AppState;

/// Errors reach the UI as plain messages.
#[derive(Debug, Serialize)]
#[serde(transparent)]
pub struct CommandError(String);

impl From<avalon_core::Error> for CommandError {
    fn from(error: avalon_core::Error) -> Self {
        Self(error.to_string())
    }
}

type CommandResult<T> = Result<T, CommandError>;

/// Every installed game from every source, sorted by title.
#[tauri::command(async)]
pub fn installed_games(state: State<'_, AppState>) -> CommandResult<Vec<Game>> {
    Ok(state.catalog.installed_games()?)
}

/// The user's library: added games that are installed, most recently played first.
#[tauri::command(async)]
pub fn library(state: State<'_, AppState>) -> CommandResult<Vec<Game>> {
    resolved_library(&state)
}

#[tauri::command(async)]
pub fn add_game(state: State<'_, AppState>, id: GameId) -> CommandResult<Vec<Game>> {
    lock(&state).add(id)?;
    resolved_library(&state)
}

#[tauri::command(async)]
pub fn remove_game(state: State<'_, AppState>, id: GameId) -> CommandResult<Vec<Game>> {
    lock(&state).remove(&id)?;
    resolved_library(&state)
}

#[tauri::command(async)]
pub fn launch_game(state: State<'_, AppState>, id: GameId) -> CommandResult<()> {
    Ok(state.catalog.launch(&id)?)
}

fn resolved_library(state: &AppState) -> CommandResult<Vec<Game>> {
    let installed = state.catalog.installed_games()?;
    Ok(lock(state).resolve(installed))
}

/// A panic while holding the lock cannot leave the library half-written
/// (saves are atomic), so a poisoned lock is safe to keep using.
fn lock(state: &AppState) -> MutexGuard<'_, Library> {
    state.library.lock().unwrap_or_else(PoisonError::into_inner)
}
