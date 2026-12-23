//! What the games take up on this computer's disks.

use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

use avalon_core::GameId;
use serde::Serialize;
use tauri::State;

use crate::{
    AppState,
    commands::{CommandResult, visible_games},
    drives,
};

/// A disk games are kept on.
#[derive(Serialize)]
pub struct Drive {
    name: String,
    /// All of it, what is free, and what games take up, in bytes.
    size: u64,
    free: u64,
    games: u64,
}

#[derive(Serialize)]
pub struct Stored {
    game: GameId,
    size: u64,
    /// Which of the drives it is on.
    drive: usize,
}

#[derive(Serialize)]
pub struct Room {
    drives: Vec<Drive>,
    /// The largest first; none of a game that is hidden.
    games: Vec<Stored>,
}

#[tauri::command(async)]
pub fn storage(state: State<'_, AppState>) -> CommandResult<Room> {
    let shown: HashSet<GameId> = visible_games(&state)?
        .into_iter()
        .map(|game| game.id)
        .collect();
    let mut roots: Vec<PathBuf> = Vec::new();
    let mut room = Room {
        drives: Vec::new(),
        games: Vec::new(),
    };
    for kept in state.catalog.storage() {
        // A disk that is not connected now.
        let Some(root) = drives::root_of(&kept.folder) else {
            continue;
        };
        let drive = match roots.iter().position(|known| *known == root) {
            Some(drive) => drive,
            None => {
                let Some(drive) = drive(&root) else { continue };
                room.drives.push(drive);
                roots.push(root);
                roots.len() - 1
            }
        };
        for (game, size) in kept.games {
            room.drives[drive].games += size;
            if shown.contains(&game) {
                room.games.push(Stored { game, size, drive });
            }
        }
    }
    room.games
        .sort_by_key(|stored| std::cmp::Reverse(stored.size));
    Ok(room)
}

fn drive(root: &Path) -> Option<Drive> {
    let (size, free) = drives::room(root)?;
    Some(Drive {
        name: drives::name_of(root),
        size,
        free,
        games: 0,
    })
}
