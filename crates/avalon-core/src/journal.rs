//! The play journal: what was played and when, kept from the day avalon first
//! ran with one. A source only knows how long a game was played in all; which
//! days those hours fell on is nowhere but here.
//!
//! A game started in avalon is written down as it closes. One played past
//! avalon (started in Steam itself) is caught by its total having grown more
//! than avalon wrote down, and put on the day the source says it was last played.

use std::{
    collections::{BTreeMap, HashMap},
    fs,
    path::PathBuf,
};

use serde::{Deserialize, Serialize};

use crate::{Error, Game, GameId, Result};

/// A total that grew by less than this more than avalon wrote down is only
/// the two counting a little differently.
const WORTH_NOTING: u64 = 5;

/// One go at a game.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Session {
    pub game: GameId,
    /// Unix timestamp (seconds).
    pub start: u64,
    pub minutes: u64,
}

/// What a source's total has been compared with so far.
#[derive(Clone, Copy, Default, Serialize, Deserialize)]
struct Counted {
    /// The total, in minutes, when it was last read.
    total: u64,
    /// Minutes written down here that the source had not counted by then.
    #[serde(default, skip_serializing_if = "is_zero")]
    ahead: u64,
}

fn is_zero(minutes: &u64) -> bool {
    *minutes == 0
}

/// On-disk format. `version` leaves room for future migrations.
#[derive(Serialize, Deserialize)]
struct JournalFile {
    version: u32,
    /// Unix timestamp (seconds) of its first page: before it nothing is known.
    since: Option<u64>,
    /// When the totals were last read.
    read: u64,
    sessions: Vec<Session>,
    counted: BTreeMap<GameId, Counted>,
}

const FORMAT_VERSION: u32 = 1;

pub struct Journal {
    path: PathBuf,
    file: JournalFile,
}

impl Journal {
    /// Opens the journal at `path`, or starts one.
    pub fn load(path: impl Into<PathBuf>) -> Result<Self> {
        let path = path.into();
        let file = match fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text).map_err(|e| Error::parse(&path, e))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => JournalFile {
                version: FORMAT_VERSION,
                since: None,
                read: 0,
                sessions: Vec::new(),
                counted: BTreeMap::new(),
            },
            Err(e) => return Err(Error::io(&path, e)),
        };
        Ok(Self { path, file })
    }

    /// When it was started, if it was.
    pub fn since(&self) -> Option<u64> {
        self.file.since
    }

    /// Writes down a game played from `from` to `to`.
    pub fn played(&mut self, game: GameId, from: u64, to: u64) -> Result<()> {
        let minutes = (to.saturating_sub(from) + 30) / 60;
        if minutes == 0 {
            return Ok(());
        }
        self.file.since.get_or_insert(from);
        // A game not counted yet has its total read first, with this in it.
        if let Some(counted) = self.file.counted.get_mut(&game) {
            counted.ahead += minutes;
        }
        self.file.sessions.push(Session {
            game,
            start: from,
            minutes,
        });
        self.save()
    }

    /// Reads the totals the sources have (`games` as they give them, nothing
    /// merged) and writes down what was played past avalon. Gives how many
    /// minutes each game grew by since the last time.
    pub fn count(&mut self, games: &[Game], now: u64) -> Result<HashMap<GameId, u64>> {
        let first = self.file.counted.is_empty();
        let read = self.file.read;
        let mut grown = HashMap::new();
        let mut changed = first;
        for game in games {
            let total = game.playtime.unwrap_or(0);
            let before = self.file.counted.get(&game.id).copied();
            let Some(before) = before else {
                // New here: what it already has was played who knows when.
                self.file
                    .counted
                    .insert(game.id.clone(), Counted { total, ahead: 0 });
                changed = true;
                continue;
            };
            if total == before.total {
                continue;
            }
            changed = true;
            let more = total.saturating_sub(before.total);
            self.file.counted.insert(
                game.id.clone(),
                Counted {
                    total,
                    ahead: before.ahead.saturating_sub(more),
                },
            );
            // Nobody plays longer than time goes by: that is another account's
            // total, or a file that came back from somewhere.
            if more == 0 || more > now.saturating_sub(read) / 60 + before.ahead + WORTH_NOTING {
                continue;
            }
            grown.insert(game.id.clone(), more);
            let past = more.saturating_sub(before.ahead);
            if past >= WORTH_NOTING {
                let end = game.last_played.unwrap_or(now).clamp(read, now);
                self.file.sessions.push(Session {
                    game: game.id.clone(),
                    start: end.saturating_sub(past * 60).max(read),
                    minutes: past,
                });
            }
        }
        if changed {
            self.file.since.get_or_insert(now);
            self.file.read = now;
            self.save()?;
        }
        Ok(grown)
    }

    /// Minutes of each game that fell between two moments. One that went on
    /// past either counts with the part in between.
    pub fn between(&self, from: u64, to: u64) -> HashMap<GameId, u64> {
        let mut minutes = HashMap::new();
        for session in &self.file.sessions {
            let end = session.start + session.minutes * 60;
            let part = end.min(to).saturating_sub(session.start.max(from)) / 60;
            if part > 0 {
                *minutes.entry(session.game.clone()).or_default() += part;
            }
        }
        minutes
    }

    /// Written to a temporary file first, so it is never left half-written.
    fn save(&self) -> Result<()> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir).map_err(|e| Error::io(dir, e))?;
        }
        let json = serde_json::to_string(&self.file).expect("the journal is always serializable");
        let tmp = self.path.with_extension("json.tmp");
        fs::write(&tmp, json).map_err(|e| Error::io(&tmp, e))?;
        fs::rename(&tmp, &self.path).map_err(|e| Error::io(&self.path, e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Artwork;

    const HOUR: u64 = 3600;

    fn game(key: &str, minutes: u64, last: u64) -> Game {
        Game {
            id: GameId::new("steam", key),
            title: key.to_owned(),
            own_title: None,
            artwork: Artwork::default(),
            last_played: Some(last),
            playtime: Some(minutes),
            recent: None,
            achievements: None,
            merged: Vec::new(),
            versions: Vec::new(),
            plays: None,
            installed: true,
        }
    }

    fn journal(name: &str) -> Journal {
        let path =
            std::env::temp_dir().join(format!("avalon-journal-{name}-{}.json", std::process::id()));
        let _ = fs::remove_file(&path);
        Journal::load(path).unwrap()
    }

    #[test]
    fn keeps_what_avalon_started_and_does_not_count_it_twice() {
        let mut journal = journal("own");
        let id = GameId::new("steam", "10");
        let start = 100 * HOUR;
        assert!(
            journal
                .count(&[game("10", 600, 0)], start)
                .unwrap()
                .is_empty()
        );

        journal.played(id.clone(), start, start + 2 * HOUR).unwrap();
        // Steam counts the same two hours (a minute off) a while later.
        let grown = journal
            .count(&[game("10", 721, start + 2 * HOUR)], start + 3 * HOUR)
            .unwrap();
        assert_eq!(grown[&id], 121);
        assert_eq!(journal.between(0, u64::MAX)[&id], 120);

        // And it is all there when opened again.
        let again = Journal::load(journal.path.clone()).unwrap();
        assert_eq!(again.since(), Some(start));
        assert_eq!(again.between(0, u64::MAX)[&id], 120);
        fs::remove_file(&journal.path).unwrap();
    }

    #[test]
    fn catches_what_was_played_past_avalon() {
        let mut journal = journal("past");
        let id = GameId::new("steam", "10");
        let start = 100 * HOUR;
        journal.count(&[game("10", 600, 0)], start).unwrap();
        let ended = start + 5 * HOUR;
        journal
            .count(&[game("10", 660, ended)], start + 30 * HOUR)
            .unwrap();
        // The hour before it was last played.
        assert_eq!(journal.between(ended - HOUR, ended)[&id], 60);
        assert_eq!(journal.between(ended - HOUR / 2, ended)[&id], 30);
        assert!(journal.between(ended, u64::MAX).is_empty());
        fs::remove_file(&journal.path).unwrap();
    }

    #[test]
    fn another_accounts_total_is_not_time_played() {
        let mut journal = journal("account");
        journal.count(&[game("10", 600, 0)], 100 * HOUR).unwrap();
        let grown = journal
            .count(&[game("10", 90_000, 0), game("20", 500, 0)], 101 * HOUR)
            .unwrap();
        assert!(grown.is_empty());
        assert!(journal.between(0, u64::MAX).is_empty());
        fs::remove_file(&journal.path).unwrap();
    }
}
