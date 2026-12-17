//! The feed under the home row, and the play journal it looks back on: the
//! commands around `avalon-core`'s [`Feed`] and [`Journal`], both kept in
//! avalon's own folder.

use std::{
    collections::HashSet,
    fs,
    path::Path,
    sync::{Mutex, MutexGuard, PoisonError},
    time::{SystemTime, UNIX_EPOCH},
};

use avalon_core::{Card, Clock, Feed, GameId, Journal, Wished};
use serde::Serialize;
use tauri::State;

use crate::{
    AppState,
    commands::{self, CommandResult},
};

pub struct Feeds {
    feed: Mutex<Feed>,
    /// None when it can be neither read nor started: there is no looking back then.
    journal: Mutex<Option<Journal>>,
}

/// What the home screen shows, and Settings says.
#[derive(Serialize)]
pub struct Today {
    cards: Vec<Card>,
    /// How many games are on the wishlist, once it was read.
    wishes: Option<usize>,
}

impl Feeds {
    pub fn open(dir: &Path) -> Self {
        let path = dir.join("journal.json");
        let journal = Journal::load(&path).or_else(|_| {
            // Something is wrong with it: set aside, not written over.
            fs::rename(&path, dir.join("journal.broken.json"))
                .map_err(|e| avalon_core::Error::io(&path, e))?;
            Journal::load(&path)
        });
        Self {
            feed: Mutex::new(Feed::load(dir.join("feed.json"))),
            journal: Mutex::new(journal.ok()),
        }
    }

    /// Writes down a game that was played from `since` until now.
    pub fn played(&self, game: &GameId, since: u64) {
        if let Some(journal) = lock(&self.journal).as_mut() {
            // Not written down, it only misses from a week looked back at.
            let _ = journal.played(game.clone(), since, now());
        }
    }

    fn today(&self, off: &[String], clock: Clock) -> Today {
        let feed = lock(&self.feed);
        Today {
            cards: feed.today(off, clock),
            wishes: feed.wishes(),
        }
    }
}

/// Today's cards as they were last made: there at once. `offset` is how many
/// minutes the local time is ahead of UTC; `off`, the kinds the user turned off.
#[tauri::command(async)]
pub fn feed(feeds: State<'_, Feeds>, offset: i64, off: Vec<String>) -> Today {
    feeds.today(&off, clock(offset))
}

/// The same, made anew first; may take as long as the network does.
#[tauri::command(async)]
pub fn feed_renew(
    state: State<'_, AppState>,
    feeds: State<'_, Feeds>,
    offset: i64,
    off: Vec<String>,
) -> CommandResult<Today> {
    let games = commands::visible_games(&state)?;
    let clock = clock(offset);
    if let Some(journal) = lock(&feeds.journal).as_mut() {
        lock(&feeds.feed).renew(&state.catalog, &games, journal, &off, clock)?;
    }
    Ok(feeds.today(&off, clock))
}

/// The whole wishlist, without the games that are the user's by now; None when
/// it could not be read. May be slow (it can ask the network).
#[tauri::command(async)]
pub fn wishlist(state: State<'_, AppState>) -> CommandResult<Option<Vec<Wished>>> {
    let owned: HashSet<GameId> = state
        .catalog
        .games()?
        .into_iter()
        .map(|game| game.id)
        .collect();
    Ok(state.catalog.wishlist().map(|mut wishlist| {
        wishlist
            .games
            .retain(|wished| !owned.contains(&wished.game));
        wishlist.games
    }))
}

/// A card was under the cursor.
#[tauri::command(async)]
pub fn feed_saw(feeds: State<'_, Feeds>, offset: i64, key: String) -> CommandResult<()> {
    Ok(lock(&feeds.feed).saw(key, clock(offset))?)
}

/// Unix timestamp (seconds).
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs())
}

fn clock(offset: i64) -> Clock {
    Clock {
        now: now(),
        offset: offset * 60,
    }
}

/// Both are saved whole, so one left locked by a panic is safe to keep using.
fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}
