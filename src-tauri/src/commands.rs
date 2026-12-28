//! The UI's API: thin wrappers over `avalon-core`. All I/O happens off the main
//! thread (`async`) so the window never stutters while the disk is read.

use std::{
    cmp::Reverse,
    collections::{BTreeMap, HashSet},
    iter,
    sync::{MutexGuard, PoisonError},
    thread,
};

use avalon_core::{
    Achievement, ArrangedShelf, Download, Game, GameDetails, GameId, Library, Manage, PatchNotes,
    Profile, StorePage, Trophy,
};
use serde::{Serialize, Serializer};
use tauri::State;

use crate::{AppState, log, mouse};

/// Errors reach the UI as plain messages, and are written down on their way there.
#[derive(Debug)]
pub struct CommandError(String);

impl Serialize for CommandError {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        log::note("command", &self.0);
        serializer.serialize_str(&self.0)
    }
}

impl From<String> for CommandError {
    fn from(message: String) -> Self {
        Self(message)
    }
}

impl From<avalon_core::Error> for CommandError {
    fn from(error: avalon_core::Error) -> Self {
        Self(error.to_string())
    }
}

pub type CommandResult<T> = Result<T, CommandError>;

/// Every owned game from every source, installed or not, sorted by title;
/// hidden games are left out.
#[tauri::command(async)]
pub fn all_games(state: State<'_, AppState>) -> CommandResult<Vec<Game>> {
    visible_games(&state)
}

/// The games the user hid, sorted by title.
#[tauri::command(async)]
pub fn hidden_games(state: State<'_, AppState>) -> CommandResult<Vec<Game>> {
    let games = games(&state)?;
    Ok(lock(&state).hidden_games(games))
}

/// Hides a game everywhere; returns the home row, which may have lost it.
#[tauri::command(async)]
pub fn hide_game(state: State<'_, AppState>, id: GameId) -> CommandResult<Vec<Game>> {
    lock(&state).hide(id)?;
    resolved_library(&state)
}

/// Shows a hidden game again; returns the hidden games left.
#[tauri::command(async)]
pub fn unhide_game(state: State<'_, AppState>, id: GameId) -> CommandResult<Vec<Game>> {
    lock(&state).unhide(&id)?;
    hidden_games(state)
}

/// Gives a game another name, in avalon only; an empty one gives it back the source's.
#[tauri::command(async)]
pub fn rename_game(state: State<'_, AppState>, id: GameId, name: String) -> CommandResult<()> {
    Ok(lock(&state).rename(id, &name)?)
}

/// The sources' shelves as the user arranged them (hidden shelves included,
/// marked), holding the ids of owned games that are not hidden.
#[tauri::command(async)]
pub fn shelves(state: State<'_, AppState>) -> CommandResult<Vec<ArrangedShelf>> {
    let games = named_games(&state)?;
    Ok(lock(&state).arrange_shelves(state.catalog.shelves(), &games))
}

#[tauri::command(async)]
pub fn reorder_shelves(
    state: State<'_, AppState>,
    ids: Vec<String>,
) -> CommandResult<Vec<ArrangedShelf>> {
    lock(&state).reorder_shelves(ids)?;
    shelves(state)
}

#[tauri::command(async)]
pub fn set_shelf_hidden(
    state: State<'_, AppState>,
    id: String,
    hidden: bool,
) -> CommandResult<Vec<ArrangedShelf>> {
    lock(&state).set_shelf_hidden(&id, hidden)?;
    shelves(state)
}

#[tauri::command(async)]
pub fn set_shelf_pinned(
    state: State<'_, AppState>,
    id: String,
    pinned: bool,
) -> CommandResult<Vec<ArrangedShelf>> {
    lock(&state).set_shelf_pinned(&id, pinned)?;
    shelves(state)
}

/// Gives a shelf a theme to wear on Home (`None`: plain covers).
#[tauri::command(async)]
pub fn set_shelf_theme(
    state: State<'_, AppState>,
    id: String,
    theme: Option<String>,
) -> CommandResult<Vec<ArrangedShelf>> {
    lock(&state).set_shelf_theme(&id, theme)?;
    shelves(state)
}

/// The games with a box of their own: game -> the shelf theme it is from.
#[tauri::command(async)]
pub fn game_boxes(state: State<'_, AppState>) -> CommandResult<BTreeMap<GameId, String>> {
    Ok(lock(&state).boxes().clone())
}

/// Gives a game the box of a shelf theme (`None`: what its shelf wears); returns them all.
#[tauri::command(async)]
pub fn set_game_box(
    state: State<'_, AppState>,
    id: GameId,
    theme: Option<String>,
) -> CommandResult<BTreeMap<GameId, String>> {
    lock(&state).set_box(id, theme)?;
    game_boxes(state)
}

/// Puts a game on a shelf, or takes it off, in avalon only (the source keeps its own).
#[tauri::command(async)]
pub fn put_on_shelf(
    state: State<'_, AppState>,
    shelf: String,
    game: GameId,
    on: bool,
) -> CommandResult<Vec<ArrangedShelf>> {
    if let Some(shelf) = state.catalog.shelves().iter().find(|s| s.id == shelf) {
        lock(&state).put_on_shelf(shelf, game, on)?;
    }
    shelves(state)
}

#[tauri::command(async)]
pub fn reorder_shelf(
    state: State<'_, AppState>,
    id: String,
    games: Vec<GameId>,
) -> CommandResult<Vec<ArrangedShelf>> {
    lock(&state).reorder_shelf(&id, games)?;
    shelves(state)
}

/// Every achievement of a game, as the player stands with each. `ids` are the
/// game and the games merged into it: the one furthest along is shown, as its
/// counts are.
#[tauri::command(async)]
pub fn achievements(state: State<'_, AppState>, ids: Vec<GameId>) -> Vec<Achievement> {
    ids.iter()
        .filter_map(|id| state.catalog.achievement_list(id).ok())
        .max_by_key(|list| list.iter().filter(|a| a.unlocked_at.is_some()).count())
        .unwrap_or_default()
}

/// More about a game for its page, from this computer: there at once.
#[tauri::command(async)]
pub fn game_details(state: State<'_, AppState>, id: GameId) -> CommandResult<Option<GameDetails>> {
    Ok(state.catalog.details(&id)?)
}

/// How many games Steam is asked of at once.
const ASKED_AT_ONCE: usize = 8;

/// A trophy for every game with all its achievements, the newest first; a
/// game merged into another has it in that one. Read from this computer only,
/// unless `ask`: then how rare the achievements are is asked of the network
/// for the games it was never heard of.
#[tauri::command(async)]
pub fn trophies(state: State<'_, AppState>, ask: bool) -> CommandResult<Vec<Trophy>> {
    let games = visible_games(&state)?;
    let absorbed: HashSet<&GameId> = games.iter().flat_map(|game| &game.merged).collect();
    let catalog = &state.catalog;
    let trophy = |game: &Game| {
        iter::once(&game.id)
            .chain(&game.merged)
            .filter_map(|id| {
                let mut list = catalog.known_achievements(id).ok()?;
                if ask && !list.is_empty() && list.iter().all(|one| one.rarity.is_none()) {
                    list = catalog.achievement_list(id).ok()?;
                }
                Trophy::of(game.id.clone(), &list)
            })
            .min_by_key(|trophy| trophy.won.unwrap_or(u64::MAX))
            .unwrap_or_else(|| Trophy {
                game: game.id.clone(),
                won: None,
                last: None,
                rarest: None,
            })
    };
    let perfect: Vec<&Game> = games
        .iter()
        .filter(|game| !absorbed.contains(&game.id))
        .filter(|game| {
            game.achievements
                .is_some_and(|has| has.total > 0 && has.unlocked >= has.total)
        })
        .collect();
    let mut trophies: Vec<Trophy> = Vec::with_capacity(perfect.len());
    for some in perfect.chunks(ASKED_AT_ONCE) {
        thread::scope(|scope| {
            let asked: Vec<_> = some
                .iter()
                .map(|game| scope.spawn(|| trophy(game)))
                .collect();
            trophies.extend(asked.into_iter().filter_map(|one| one.join().ok()));
        });
    }
    trophies.sort_by_key(|trophy| Reverse(trophy.won));
    Ok(trophies)
}

/// What the game's public store page says; may take as long as the network does.
#[tauri::command(async)]
pub fn store_page(state: State<'_, AppState>, id: GameId) -> CommandResult<Option<StorePage>> {
    Ok(state.catalog.store_page(&id)?)
}

/// What changed in the game's latest update; may take as long as the network does.
#[tauri::command(async)]
pub fn patch_notes(state: State<'_, AppState>, id: GameId) -> CommandResult<Option<PatchNotes>> {
    Ok(state.catalog.patch_notes(&id)?)
}

/// Opens the source's own window for something about the game (its properties,
/// checking its files, uninstalling it).
#[tauri::command(async)]
pub fn manage_game(state: State<'_, AppState>, id: GameId, action: Manage) -> CommandResult<()> {
    state.catalog.manage(&id, action)?;
    mouse::steam_window();
    Ok(())
}

/// Who is signed in (name and picture), if any source knows.
#[tauri::command(async)]
pub fn profile(state: State<'_, AppState>) -> Option<Profile> {
    state.catalog.profile()
}

/// The user's library: the games they added, in their order.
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

/// Saves the order the user arranged on the home screen.
#[tauri::command(async)]
pub fn reorder_library(state: State<'_, AppState>, ids: Vec<GameId>) -> CommandResult<Vec<Game>> {
    lock(&state).reorder(&ids)?;
    resolved_library(&state)
}

/// Merges `other`'s stats (hours, achievements) into `main`; see `Library::merge`.
#[tauri::command(async)]
pub fn merge_stats(
    state: State<'_, AppState>,
    main: GameId,
    other: GameId,
) -> CommandResult<Vec<Game>> {
    lock(&state).merge(&main, &other)?;
    resolved_library(&state)
}

/// Gives `main` back its own stats only.
#[tauri::command(async)]
pub fn unmerge_stats(state: State<'_, AppState>, main: GameId) -> CommandResult<Vec<Game>> {
    lock(&state).unmerge(&main)?;
    resolved_library(&state)
}

/// Play on `main` starts `version`: a game merged into it, or itself.
#[tauri::command(async)]
pub fn set_played_version(
    state: State<'_, AppState>,
    main: GameId,
    version: GameId,
) -> CommandResult<Vec<Game>> {
    lock(&state).set_played(&main, version)?;
    resolved_library(&state)
}

#[tauri::command(async)]
pub fn launch_game(state: State<'_, AppState>, id: GameId) -> CommandResult<()> {
    state.catalog.launch(&id)?;
    mouse::steam_window();
    Ok(())
}

/// Games being downloaded right now, or waiting to be; the UI asks every few seconds.
#[tauri::command(async)]
pub fn downloads(state: State<'_, AppState>) -> Vec<Download> {
    state.catalog.downloads()
}

/// Every owned game that is not hidden, merged stats applied.
pub fn visible_games(state: &AppState) -> CommandResult<Vec<Game>> {
    let games = games(state)?;
    Ok(lock(state).visible(games))
}

fn resolved_library(state: &AppState) -> CommandResult<Vec<Game>> {
    let games = games(state)?;
    Ok(lock(state).resolve(games))
}

/// Every owned game, in the art the user chose for it where they did.
fn games(state: &AppState) -> CommandResult<Vec<Game>> {
    let mut games = named_games(state)?;
    state.art.dress(&mut games);
    Ok(games)
}

/// Every owned game by the name the user gave it, where they did, sorted by it.
fn named_games(state: &AppState) -> CommandResult<Vec<Game>> {
    let games = state.catalog.games()?;
    Ok(lock(state).with_names(games))
}

/// A panic while holding the lock cannot leave the library half-written
/// (saves are atomic), so a poisoned lock is safe to keep using.
fn lock(state: &AppState) -> MutexGuard<'_, Library> {
    state.library.lock().unwrap_or_else(PoisonError::into_inner)
}
