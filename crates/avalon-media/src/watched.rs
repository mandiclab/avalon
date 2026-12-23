//! How far each film was watched, kept on this computer.

use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};

use crate::kept;

/// Past this part of it a film is over: what is left are the names.
const OVER: f64 = 0.93;
/// Left this soon, it was only looked at.
const BEGUN_S: f64 = 60.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Watched {
    /// Seconds into it; 0 when there is nothing to go on from.
    pub position: f64,
    /// Seconds in all; 0 when not known.
    pub duration: f64,
    /// Seen to its end, at least once.
    pub seen: bool,
    /// Seconds since 1970.
    pub at: u64,
}

pub struct Diary {
    path: PathBuf,
    films: BTreeMap<PathBuf, Watched>,
}

impl Diary {
    pub fn open(path: PathBuf) -> Self {
        let films = kept::read(&path).unwrap_or_default();
        Self { path, films }
    }

    pub fn of(&self, film: &Path) -> Option<Watched> {
        self.films.get(film).copied()
    }

    /// It was watched up to `position`. True: with that, it was seen to its end.
    pub fn note(&mut self, film: &Path, position: f64, duration: f64) -> bool {
        let before = self.of(film).unwrap_or_default();
        let over = duration > 0.0 && position >= duration * OVER;
        let begun = position >= BEGUN_S.min(duration * 0.05);
        if !over && !begun && before == Watched::default() {
            return false;
        }
        self.films.insert(
            film.to_owned(),
            Watched {
                position: if over || !begun { 0.0 } else { position },
                duration,
                seen: before.seen || over,
                at: now(),
            },
        );
        self.save();
        // Not again while the names go by.
        over && (!before.seen || before.position > 0.0)
    }

    /// The user says whether they have seen them.
    pub fn mark(&mut self, films: &[PathBuf], seen: bool) {
        for film in films {
            if seen {
                let before = self.of(film).unwrap_or_default();
                self.films.insert(
                    film.clone(),
                    Watched {
                        position: 0.0,
                        seen: true,
                        at: now(),
                        ..before
                    },
                );
            } else {
                self.films.remove(film);
            }
        }
        self.save();
    }

    /// A failed write only costs the place in one film.
    fn save(&self) {
        let _ = kept::write(&self.path, &self.films);
    }
}

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_film_goes_on_from_where_it_was_left_until_it_is_over() {
        let path = std::env::temp_dir().join(format!("avalon-diary-{}.json", std::process::id()));
        let film = Path::new("film.mkv");
        let mut diary = Diary::open(path.clone());

        diary.note(film, 5.0, 6000.0);
        assert_eq!(diary.of(film), None);
        diary.note(film, 900.0, 6000.0);
        let watched = Diary::open(path.clone()).of(film).unwrap();
        assert_eq!((watched.position, watched.seen), (900.0, false));
        assert!(diary.note(film, 5900.0, 6000.0));
        assert!(!diary.note(film, 5950.0, 6000.0));
        let watched = diary.of(film).unwrap();
        assert_eq!((watched.position, watched.seen), (0.0, true));

        diary.mark(&[film.to_owned()], false);
        assert_eq!(diary.of(film), None);
        std::fs::remove_file(path).unwrap();
    }
}
