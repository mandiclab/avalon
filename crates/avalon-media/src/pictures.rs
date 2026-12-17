//! Pictures beside the films, as Kodi, Plex and Jellyfin keep them:
//! `poster.jpg`, `fanart.jpg`, or with the film's name before that.

use std::{
    collections::HashMap,
    fs,
    path::{Path, PathBuf},
};

use crate::scan;

const POSTERS: [&str; 4] = ["poster", "folder", "cover", "movie"];
const BACKGROUNDS: [&str; 3] = ["fanart", "backdrop", "background"];
const ENDINGS: [&str; 4] = ["jpg", "jpeg", "png", "webp"];

/// A poster and a background.
pub type Pair = (Option<PathBuf>, Option<PathBuf>);

/// Each folder is read once.
#[derive(Default)]
pub struct Pictures {
    folders: HashMap<PathBuf, InFolder>,
}

#[derive(Default)]
struct InFolder {
    /// By name, without the ending.
    pictures: HashMap<String, PathBuf>,
    videos: usize,
}

impl Pictures {
    pub fn of_film(&mut self, root: &Path, film: &Path) -> Pair {
        let Some(folder) = film.parent() else {
            return (None, None);
        };
        let here = self.read(folder);
        let name = stem(film);
        // `poster.jpg` is of this film only if the folder is.
        let its_own = folder != root && here.videos == 1;
        both(|names| {
            here.find(names, |kind| format!("{name}-{kind}"))
                .or_else(|| its_own.then(|| here.find(names, str::to_owned)).flatten())
        })
    }

    /// Beside the episode, or over the folder of its season.
    pub fn of_series(&mut self, root: &Path, episode: &Path) -> Pair {
        let mut pair = (None, None);
        for folder in episode
            .ancestors()
            .skip(1)
            .take(2)
            .take_while(|folder| folder.starts_with(root) && *folder != root)
        {
            let here = self.read(folder);
            let (poster, background) = both(|names| here.find(names, str::to_owned));
            // Those of the whole series rather than of one season.
            pair = (poster.or(pair.0), background.or(pair.1));
        }
        pair
    }

    fn read(&mut self, folder: &Path) -> &InFolder {
        self.folders.entry(folder.to_owned()).or_insert_with(|| {
            let mut here = InFolder::default();
            for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
                let path = entry.path();
                let ending = scan::extension(&path);
                if ENDINGS.contains(&ending.as_str()) {
                    here.pictures.insert(stem(&path), path);
                } else if scan::is_video(&ending) {
                    here.videos += 1;
                }
            }
            here
        })
    }
}

impl InFolder {
    fn find(&self, names: &[&str], called: impl Fn(&str) -> String) -> Option<PathBuf> {
        names
            .iter()
            .find_map(|name| self.pictures.get(&called(name)).cloned())
    }
}

fn both(find: impl Fn(&[&str]) -> Option<PathBuf>) -> Pair {
    (find(&POSTERS), find(&BACKGROUNDS))
}

fn stem(path: &Path) -> String {
    path.file_stem()
        .unwrap_or_default()
        .to_string_lossy()
        .to_lowercase()
}
