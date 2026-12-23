//! Where the titles of a series are: what sounds the same in one episode and
//! the next. Each episode is listened to once and what was found is kept; it
//! is done a little at a time, so that it can stop whenever the user wants
//! something.

use std::{
    collections::{BTreeMap, HashMap},
    ops::Range,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{kept, sound::Prints};

/// This much of an episode is listened to: the titles are not later than this.
pub const LISTENED_S: u32 = 600;
/// Shorter is a jingle, and longer the same episode twice.
const TITLES_S: Range<f64> = 14.0..140.0;
/// How many episodes around it one is compared with, at most.
const COMPARED: usize = 4;

/// An episode's file: another one of the same name is listened to again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sight {
    pub path: PathBuf,
    pub size: u64,
    pub modified: u64,
}

/// Where the titles are, in seconds.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Titles {
    pub from: f64,
    pub to: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Known {
    size: u64,
    modified: u64,
    titles: Option<Titles>,
    /// How many episodes it was compared with.
    compared: usize,
}

/// What came of listening to an episode.
pub enum Heard {
    Sound(Vec<i16>),
    /// Nothing can be heard in it, and it will not be tried again.
    Nothing,
    /// It was cut short: another time.
    Interrupted,
}

pub struct Intros {
    file: PathBuf,
    known: BTreeMap<PathBuf, Known>,
    /// Of the season that is being gone through.
    prints: HashMap<PathBuf, Prints>,
}

impl Intros {
    pub fn open(file: PathBuf) -> Self {
        Self {
            known: kept::read(&file).unwrap_or_default(),
            file,
            prints: HashMap::new(),
        }
    }

    pub fn of(&self, episode: &Path) -> Option<Titles> {
        self.known.get(episode)?.titles
    }

    /// Does the next little bit: listens to one episode, or compares one with
    /// those around it. False once there is nothing more to do.
    pub fn step(&mut self, seasons: &[Vec<Sight>], listen: impl FnOnce(&Path) -> Heard) -> bool {
        let Some((season, at)) = seasons.iter().find_map(|season| {
            let at = (0..season.len()).find(|&at| self.wants(season, at))?;
            Some((season, at))
        }) else {
            self.prints.clear();
            return false;
        };
        self.prints
            .retain(|path, _| season.iter().any(|sight| sight.path == *path));

        let around = around(season, at);
        let one = &season[at];
        for sight in std::iter::once(one).chain(around.iter().copied()) {
            let Some(own) = self.prints.get(&one.path) else {
                return self.hear(&one.path, listen);
            };
            if sight.path == one.path {
                continue;
            }
            let Some(other) = self.prints.get(&sight.path) else {
                return self.hear(&sight.path, listen);
            };
            let titles = (own.shared(other)).filter(|(a, _)| TITLES_S.contains(&(a.end - a.start)));
            if let Some((here, there)) = titles {
                self.know(one, Some(here), around.len());
                if self.of(&sight.path).is_none() {
                    self.know(sight, Some(there), COMPARED);
                }
                return true;
            }
        }
        self.know(one, None, around.len());
        true
    }

    fn wants(&self, season: &[Sight], at: usize) -> bool {
        let sight = &season[at];
        let around = (season.len() - 1).min(COMPARED);
        around > 0
            && self.known.get(&sight.path).is_none_or(|known| {
                (known.size, known.modified) != (sight.size, sight.modified)
                    || known.titles.is_none() && known.compared < around
            })
    }

    fn hear(&mut self, path: &Path, listen: impl FnOnce(&Path) -> Heard) -> bool {
        let prints = match listen(path) {
            Heard::Sound(sound) => Prints::of(&sound),
            Heard::Nothing => Prints::default(),
            Heard::Interrupted => return true,
        };
        self.prints.insert(path.to_owned(), prints);
        true
    }

    fn know(&mut self, sight: &Sight, titles: Option<Range<f64>>, compared: usize) {
        self.known.insert(
            sight.path.clone(),
            Known {
                size: sight.size,
                modified: sight.modified,
                titles: titles.map(|Range { start, end }| Titles {
                    from: start,
                    to: end,
                }),
                compared,
            },
        );
        // A failed write only costs listening to it again.
        let _ = kept::write(&self.file, &self.known);
    }
}

/// Those nearest to the `at`th: the one after it, the one before it, and so on.
fn around(season: &[Sight], at: usize) -> Vec<&Sight> {
    let mut others: Vec<usize> = (0..season.len()).filter(|&other| other != at).collect();
    others.sort_by_key(|&other| (other.abs_diff(at), other < at));
    (others.into_iter().take(COMPARED))
        .map(|other| &season[other])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sound::tests::music;

    #[test]
    fn titles_are_found_once_and_kept() {
        let file = std::env::temp_dir().join(format!("avalon-intros-{}.json", std::process::id()));
        let sight = |name: &str| Sight {
            path: name.into(),
            size: 1,
            modified: 1,
        };
        let theme = music(9, 25.0);
        let sound = |path: &Path| match path.to_str().unwrap() {
            "1" => [music(11, 10.0), theme.clone(), music(12, 30.0)].concat(),
            "2" => music(13, 60.0),
            "3" => [music(14, 40.0), theme.clone(), music(15, 5.0)].concat(),
            _ => panic!("not to be listened to"),
        };
        let mut intros = Intros::open(file.clone());
        let mut season = vec![
            vec![sight("alone")],
            vec![sight("1"), sight("2"), sight("3")],
        ];
        let mut heard = 0;
        while intros.step(&season, |path| {
            heard += 1;
            Heard::Sound(sound(path))
        }) {}
        assert_eq!(heard, 3);
        let first = intros.of(Path::new("1")).unwrap();
        assert!((first.from - 10.0).abs() < 1.0, "{first:?}");
        assert!((first.to - 35.0).abs() < 1.0, "{first:?}");
        assert!((intros.of(Path::new("3")).unwrap().from - 40.0).abs() < 1.0);
        assert_eq!(intros.of(Path::new("2")), None);

        // Kept, and only what is new or could now be found is listened to again.
        let mut intros = Intros::open(file.clone());
        assert!(!intros.step(&season, |_| panic!("known already")));
        season[1][0].size = 2;
        let mut heard = Vec::new();
        while intros.step(&season, |path| {
            heard.push(path.to_owned());
            Heard::Sound(sound(path))
        }) {}
        assert_eq!(heard.len(), 3);
        assert!(!intros.step(&season, |_| Heard::Interrupted));
        std::fs::remove_file(file).unwrap();
    }
}
