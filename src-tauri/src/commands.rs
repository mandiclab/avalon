//! The UI's API: thin wrappers over `avalon-core`. All I/O happens off the main
//! thread (`async`) so the window never stutters while the disk is read.

use std::sync::{MutexGuard, PoisonError};

use avalon_core::{Game, GameId, Image, Library};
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

/// Every owned game from every source, installed or not, sorted by title.
#[tauri::command(async)]
pub fn all_games(state: State<'_, AppState>) -> CommandResult<Vec<Game>> {
    Ok(state.catalog.games()?)
}

/// The user's library: the games they added, most recently played first.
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

/// More backdrop images for a game, shown in turn after its hero art.
#[tauri::command(async)]
pub fn game_backgrounds(state: State<'_, AppState>, id: GameId) -> CommandResult<Vec<Image>> {
    Ok(state.catalog.backgrounds(&id)?)
}

#[tauri::command(async)]
pub fn launch_game(state: State<'_, AppState>, id: GameId) -> CommandResult<()> {
    Ok(state.catalog.launch(&id)?)
}

fn resolved_library(state: &AppState) -> CommandResult<Vec<Game>> {
    let games = state.catalog.games()?;
    Ok(lock(state).resolve(games))
}

/// A panic while holding the lock cannot leave the library half-written
/// (saves are atomic), so a poisoned lock is safe to keep using.
fn lock(state: &AppState) -> MutexGuard<'_, Library> {
    state.library.lock().unwrap_or_else(PoisonError::into_inner)
}
