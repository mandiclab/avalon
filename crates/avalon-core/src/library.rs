use std::{
    collections::{BTreeMap, HashMap},
    fs, mem,
    path::PathBuf,
};

use serde::{Deserialize, Serialize};

use crate::{Achievements, Error, Game, GameId, Result, Shelf, Version, game::sort_by_title};

/// The user's own arrangement, persisted as JSON: the games on the home screen,
/// merged stats, hidden games, and how the sources' shelves are laid out.
pub struct Library {
    path: PathBuf,
    games: Vec<GameId>,
    /// Games whose stats were merged into another: main game -> merged games.
    merges: BTreeMap<GameId, Vec<GameId>>,
    /// Main game -> the game merged into it that Play starts in its place.
    plays: BTreeMap<GameId, GameId>,
    /// Games the user hid: shown nowhere until restored in Settings.
    hidden: Vec<GameId>,
    /// Games the user gave a name of their own.
    names: BTreeMap<GameId, String>,
    /// Game -> the shelf theme whose box it stands in, whatever its shelf wears.
    boxes: BTreeMap<GameId, String>,
    shelves: ShelfLayout,
}

/// How the user arranged the sources' shelves. Shelves and games not listed
/// (new in the source) follow the listed ones.
#[derive(Clone, Default, Serialize, Deserialize)]
struct ShelfLayout {
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    order: Vec<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    hidden: Vec<String>,
    /// Shelves pinned under the home row.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pinned: Vec<String>,
    /// Shelf id -> the theme it wears on Home (plain covers when not listed).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    themes: BTreeMap<String, String>,
    /// Shelf id -> the order of its games.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    games: BTreeMap<String, Vec<GameId>>,
    /// Shelf id -> games put on it here, and taken off it here. The source's
    /// own shelf is never changed.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    added: BTreeMap<String, Vec<GameId>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    removed: BTreeMap<String, Vec<GameId>>,
}

impl ShelfLayout {
    fn is_empty(&self) -> bool {
        self.order.is_empty()
            && self.hidden.is_empty()
            && self.pinned.is_empty()
            && self.themes.is_empty()
            && self.games.is_empty()
            && self.added.is_empty()
            && self.removed.is_empty()
    }
}

/// A shelf as the user arranged it, holding only games that are shown.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ArrangedShelf {
    pub id: String,
    pub name: String,
    pub hidden: bool,
    /// Pinned under the home row (in the shelves' order).
    pub pinned: bool,
    /// The theme it wears on Home, if the user gave it one. Only the interface
    /// knows the themes; one that is gone (its addon uninstalled) is kept here,
    /// so the shelf has it back when the addon comes back.
    pub theme: Option<String>,
    pub games: Vec<GameId>,
}

/// On-disk format. `version` leaves room for future migrations.
#[derive(Serialize, Deserialize)]
struct LibraryFile {
    version: u32,
    games: Vec<GameId>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    merges: BTreeMap<GameId, Vec<GameId>>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    plays: BTreeMap<GameId, GameId>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    hidden: Vec<GameId>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    names: BTreeMap<GameId, String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    boxes: BTreeMap<GameId, String>,
    #[serde(default, skip_serializing_if = "ShelfLayout::is_empty")]
    shelves: ShelfLayout,
}

const FORMAT_VERSION: u32 = 1;

impl Library {
    /// Loads the library from `path`, or starts empty if the file does not exist yet.
    pub fn load(path: impl Into<PathBuf>) -> Result<Self> {
        let path = path.into();
        let file = match fs::read_to_string(&path) {
            Ok(text) => serde_json::from_str(&text).map_err(|e| Error::parse(&path, e))?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => LibraryFile {
                version: FORMAT_VERSION,
                games: Vec::new(),
                merges: BTreeMap::new(),
                plays: BTreeMap::new(),
                hidden: Vec::new(),
                names: BTreeMap::new(),
                boxes: BTreeMap::new(),
                shelves: ShelfLayout::default(),
            },
            Err(e) => return Err(Error::io(&path, e)),
        };
        Ok(Self {
            path,
            games: file.games,
            merges: file.merges,
            plays: file.plays,
            hidden: file.hidden,
            names: file.names,
            boxes: file.boxes,
            shelves: file.shelves,
        })
    }

    pub fn is_hidden(&self, id: &GameId) -> bool {
        self.hidden.contains(id)
    }

    /// Hides a game everywhere. It keeps its place on the home row, where it
    /// returns when it is shown again.
    pub fn hide(&mut self, id: GameId) -> Result<()> {
        if !self.is_hidden(&id) {
            self.hidden.push(id);
            self.save()?;
        }
        Ok(())
    }

    pub fn unhide(&mut self, id: &GameId) -> Result<()> {
        let before = self.hidden.len();
        self.hidden.retain(|hidden| hidden != id);
        if self.hidden.len() != before {
            self.save()?;
        }
        Ok(())
    }

    /// Gives a game a name of the user's own; an empty one gives it back the
    /// source's. The source itself is never told.
    pub fn rename(&mut self, id: GameId, name: &str) -> Result<()> {
        let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
        if name.is_empty() {
            self.names.remove(&id);
        } else {
            self.names.insert(id, name);
        }
        self.save()
    }

    /// `games` by the names the user gave them, sorted by title again.
    pub fn with_names(&self, mut games: Vec<Game>) -> Vec<Game> {
        if self.names.is_empty() {
            return games;
        }
        for game in &mut games {
            if let Some(name) = self.names.get(&game.id).filter(|name| **name != game.title) {
                game.own_title = Some(mem::replace(&mut game.title, name.clone()));
            }
        }
        sort_by_title(&mut games);
        games
    }

    /// `games` without the hidden ones, merged stats applied.
    pub fn visible(&self, games: Vec<Game>) -> Vec<Game> {
        self.with_merges(games)
            .into_iter()
            .filter(|game| !self.is_hidden(&game.id))
            .collect()
    }

    /// Only the hidden games of `games`, merged stats applied.
    pub fn hidden_games(&self, games: Vec<Game>) -> Vec<Game> {
        self.with_merges(games)
            .into_iter()
            .filter(|game| self.is_hidden(&game.id))
            .collect()
    }

    /// The sources' `shelves` in the user's order, each with its games in the
    /// user's order. Only games in `games` that are not hidden stay on a shelf;
    /// games the user has not placed yet follow in the order of `games` (A to Z).
    pub fn arrange_shelves(&self, shelves: Vec<Shelf>, games: &[Game]) -> Vec<ArrangedShelf> {
        let rank: HashMap<&GameId, usize> = games
            .iter()
            .enumerate()
            .filter(|(_, game)| !self.is_hidden(&game.id))
            .map(|(i, game)| (&game.id, i))
            .collect();
        let mut arranged: Vec<ArrangedShelf> = shelves
            .into_iter()
            .map(|shelf| {
                let added = self.shelves.added.get(&shelf.id).into_iter().flatten();
                let removed = self.shelves.removed.get(&shelf.id);
                let mut members: Vec<GameId> = shelf
                    .games
                    .into_iter()
                    .chain(added.cloned())
                    .filter(|id| rank.contains_key(id))
                    .filter(|id| !removed.is_some_and(|removed| removed.contains(id)))
                    .collect();
                members.sort_by_key(|id| rank[id]);
                members.dedup();
                let placed = self.shelves.games.get(&shelf.id);
                let at = |id: &GameId| {
                    placed
                        .and_then(|placed| placed.iter().position(|p| p == id))
                        .unwrap_or(usize::MAX)
                };
                members.sort_by_key(|id| at(id)); // stable: unplaced keep A to Z
                ArrangedShelf {
                    hidden: self.shelves.hidden.contains(&shelf.id),
                    pinned: self.shelves.pinned.contains(&shelf.id),
                    theme: self.shelves.themes.get(&shelf.id).cloned(),
                    id: shelf.id,
                    name: shelf.name,
                    games: members,
                }
            })
            .collect();
        let at = |id: &String| {
            self.shelves
                .order
                .iter()
                .position(|o| o == id)
                .unwrap_or(usize::MAX)
        };
        arranged.sort_by_key(|shelf| at(&shelf.id));
        arranged
    }

    /// Puts the shelves in the order of `ids`.
    pub fn reorder_shelves(&mut self, ids: Vec<String>) -> Result<()> {
        self.shelves.order = ids;
        self.save()
    }

    pub fn set_shelf_hidden(&mut self, id: &str, hidden: bool) -> Result<()> {
        self.shelves.hidden.retain(|h| h != id);
        if hidden {
            self.shelves.hidden.push(id.to_owned());
        }
        self.save()
    }

    /// Pins shelf `id` under the home row, or takes it off.
    pub fn set_shelf_pinned(&mut self, id: &str, pinned: bool) -> Result<()> {
        self.shelves.pinned.retain(|p| p != id);
        if pinned {
            self.shelves.pinned.push(id.to_owned());
        }
        self.save()
    }

    /// Gives shelf `id` a theme to wear on Home; with `None`, plain covers.
    pub fn set_shelf_theme(&mut self, id: &str, theme: Option<String>) -> Result<()> {
        match theme {
            Some(theme) => self.shelves.themes.insert(id.to_owned(), theme),
            None => self.shelves.themes.remove(id),
        };
        self.save()
    }

    /// The games with a box of their own, and the theme it is from. As with a
    /// shelf's theme, one that is gone is kept for when its addon comes back.
    pub fn boxes(&self) -> &BTreeMap<GameId, String> {
        &self.boxes
    }

    /// Gives a game the box of `theme`; with `None`, what its shelf wears.
    pub fn set_box(&mut self, id: GameId, theme: Option<String>) -> Result<()> {
        match theme {
            Some(theme) => self.boxes.insert(id, theme),
            None => self.boxes.remove(&id),
        };
        self.save()
    }

    /// Puts `game` on the source's `shelf`, or takes it off, in avalon only.
    pub fn put_on_shelf(&mut self, shelf: &Shelf, game: GameId, on: bool) -> Result<()> {
        let there = shelf.games.contains(&game);
        for changed in [&mut self.shelves.added, &mut self.shelves.removed] {
            if let Some(games) = changed.get_mut(&shelf.id) {
                games.retain(|id| id != &game);
            }
            changed.retain(|_, games| !games.is_empty());
        }
        if on != there {
            let changed = if on {
                &mut self.shelves.added
            } else {
                &mut self.shelves.removed
            };
            changed.entry(shelf.id.clone()).or_default().push(game);
        }
        self.save()
    }

    /// Puts the games on shelf `id` in the order of `games`.
    pub fn reorder_shelf(&mut self, id: &str, games: Vec<GameId>) -> Result<()> {
        self.shelves.games.insert(id.to_owned(), games);
        self.save()
    }

    pub fn contains(&self, id: &GameId) -> bool {
        self.games.contains(id)
    }

    pub fn add(&mut self, id: GameId) -> Result<()> {
        if !self.contains(&id) {
            self.games.push(id);
            self.save()?;
        }
        Ok(())
    }

    pub fn remove(&mut self, id: &GameId) -> Result<()> {
        let before = self.games.len();
        self.games.retain(|existing| existing != id);
        if self.games.len() != before {
            self.save()?;
        }
        Ok(())
    }

    /// Puts the library in the order of `ids`, the order the user arranged on the
    /// home screen. Ids not in the library are ignored; library games missing
    /// from `ids` (e.g. no source reports them right now) keep their place at the end.
    pub fn reorder(&mut self, ids: &[GameId]) -> Result<()> {
        let mut ordered: Vec<GameId> = Vec::with_capacity(self.games.len());
        for id in ids {
            if self.contains(id) && !ordered.contains(id) {
                ordered.push(id.clone());
            }
        }
        for id in &self.games {
            if !ordered.contains(id) {
                ordered.push(id.clone());
            }
        }
        if ordered != self.games {
            self.games = ordered;
            self.save()?;
        }
        Ok(())
    }

    /// Merges `other`'s stats into `main` (with anything already merged into
    /// `other`). A game is merged into one main game at most.
    pub fn merge(&mut self, main: &GameId, other: &GameId) -> Result<()> {
        if main == other {
            return Ok(());
        }
        let mut moving = self.merges.remove(other).unwrap_or_default();
        moving.push(other.clone());
        moving.retain(|id| id != main);
        for merged in self.merges.values_mut() {
            merged.retain(|id| !moving.contains(id));
        }
        let merged = self.merges.entry(main.clone()).or_default();
        for id in moving {
            if !merged.contains(&id) {
                merged.push(id);
            }
        }
        self.merges.retain(|_, merged| !merged.is_empty());
        self.forget_parted();
        self.save()
    }

    /// Play on `main` starts `version`: one of the games merged into it, or
    /// `main` itself.
    pub fn set_played(&mut self, main: &GameId, version: GameId) -> Result<()> {
        self.plays.insert(main.clone(), version);
        self.forget_parted();
        self.save()
    }

    /// Drops choices of what to play whose game is not (or no longer) merged there.
    fn forget_parted(&mut self) {
        let merges = &self.merges;
        self.plays
            .retain(|main, version| merges.get(main).is_some_and(|m| m.contains(version)));
    }

    /// Gives `main` back its own stats only.
    pub fn unmerge(&mut self, main: &GameId) -> Result<()> {
        if self.merges.remove(main).is_some() {
            self.forget_parted();
            self.save()?;
        }
        Ok(())
    }

    /// `games` with merged stats applied: a main game's hours are the sum of
    /// its own and its merged games', its achievements the furthest along of
    /// them, its last session the latest; Play can start any of them.
    /// Everything else stays its own.
    pub fn with_merges(&self, games: Vec<Game>) -> Vec<Game> {
        if self.merges.is_empty() {
            return games;
        }
        let own: HashMap<GameId, Game> = games
            .iter()
            .filter(|game| self.merges.values().any(|merged| merged.contains(&game.id)))
            .map(|game| (game.id.clone(), game.clone()))
            .collect();
        games
            .into_iter()
            .map(|mut game| {
                let Some(merged) = self.merges.get(&game.id) else {
                    return game;
                };
                game.versions = vec![version(&game)];
                for other in merged.iter().filter_map(|id| own.get(id)) {
                    game.versions.push(version(other));
                    game.playtime = sum(game.playtime, other.playtime);
                    game.recent = sum(game.recent, other.recent);
                    game.achievements = further(game.achievements, other.achievements);
                    game.last_played = game.last_played.max(other.last_played);
                }
                game.merged = merged.clone();
                // One that is no longer owned cannot be played.
                game.plays = self
                    .plays
                    .get(&game.id)
                    .filter(|id| own.contains_key(id))
                    .cloned();
                game
            })
            .collect()
    }

    /// The library's games out of `available` (what the sources report), in the
    /// user's order, with merged stats applied; new games go last. Ids no source
    /// reports any more stay in the file and reappear in place if the game comes back.
    pub fn resolve(&self, available: Vec<Game>) -> Vec<Game> {
        let mut by_id: HashMap<GameId, Game> = self
            .with_merges(available)
            .into_iter()
            .map(|game| (game.id.clone(), game))
            .collect();
        self.games
            .iter()
            .filter(|id| !self.is_hidden(id))
            .filter_map(|id| by_id.remove(id))
            .collect()
    }

    /// Writes atomically: a crash mid-write never leaves a corrupt library.
    fn save(&self) -> Result<()> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir).map_err(|e| Error::io(dir, e))?;
        }
        let file = LibraryFile {
            version: FORMAT_VERSION,
            games: self.games.clone(),
            merges: self.merges.clone(),
            plays: self.plays.clone(),
            hidden: self.hidden.clone(),
            names: self.names.clone(),
            boxes: self.boxes.clone(),
            shelves: self.shelves.clone(),
        };
        let json = serde_json::to_string_pretty(&file).expect("library is always serializable");
        let tmp = self.path.with_extension("json.tmp");
        fs::write(&tmp, json).map_err(|e| Error::io(&tmp, e))?;
        fs::rename(&tmp, &self.path).map_err(|e| Error::io(&self.path, e))
    }
}

fn version(game: &Game) -> Version {
    Version {
        id: game.id.clone(),
        title: game.title.clone(),
        installed: game.installed,
    }
}

/// Both together, or the one that is known.
fn sum(a: Option<u64>, b: Option<u64>) -> Option<u64> {
    match (a, b) {
        (Some(a), Some(b)) => Some(a + b),
        (a, b) => a.or(b),
    }
}

/// The achievements further along (by share unlocked, then by count).
fn further(a: Option<Achievements>, b: Option<Achievements>) -> Option<Achievements> {
    let share = |x: &Achievements| f64::from(x.unlocked) / f64::from(x.total.max(1));
    match (a, b) {
        (Some(a), Some(b)) => {
            let b_further =
                share(&b) > share(&a) || (share(&b) == share(&a) && b.unlocked > a.unlocked);
            Some(if b_further { b } else { a })
        }
        (a, b) => a.or(b),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Artwork;

    fn game(key: &str, title: &str, last_played: Option<u64>) -> Game {
        Game {
            id: GameId::new("test", key),
            title: title.into(),
            own_title: None,
            artwork: Artwork::default(),
            last_played,
            playtime: None,
            recent: None,
            achievements: None,
            merged: Vec::new(),
            versions: Vec::new(),
            plays: None,
            installed: true,
        }
    }

    #[test]
    fn persists_and_resolves() {
        let dir = std::env::temp_dir().join(format!("avalon-library-{}", std::process::id()));
        let path = dir.join("library.json");

        let mut library = Library::load(&path).unwrap();
        library.add(GameId::new("test", "1")).unwrap();
        library.add(GameId::new("test", "2")).unwrap();
        library.add(GameId::new("test", "2")).unwrap();

        let available = || {
            vec![
                game("1", "First", Some(10)),
                game("2", "Second", Some(20)),
                game("3", "Not added", Some(30)),
            ]
        };
        let titles = |library: &Library| -> Vec<String> {
            library
                .resolve(available())
                .into_iter()
                .map(|g| g.title)
                .collect()
        };

        let mut library = Library::load(&path).unwrap();
        assert_eq!(titles(&library), ["First", "Second"]);

        library
            .reorder(&[GameId::new("test", "2"), GameId::new("test", "9")])
            .unwrap();
        let library = Library::load(&path).unwrap();
        assert_eq!(titles(&library), ["Second", "First"]);

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn hides_games_and_arranges_shelves() {
        let dir = std::env::temp_dir().join(format!("avalon-shelves-{}", std::process::id()));
        let path = dir.join("library.json");
        let id = |key: &str| GameId::new("test", key);
        // Sorted by title, as the catalog gives them.
        let games = vec![
            game("a", "A", None),
            game("b", "B", None),
            game("c", "C", None),
        ];
        let shelves = || {
            vec![
                Shelf {
                    id: "test:x".into(),
                    name: "X".into(),
                    games: vec![id("c"), id("a"), id("zz")],
                },
                Shelf {
                    id: "test:y".into(),
                    name: "Y".into(),
                    games: vec![id("b")],
                },
            ]
        };

        let mut library = Library::load(&path).unwrap();
        library.add(id("a")).unwrap();
        library.add(id("b")).unwrap();
        library.hide(id("b")).unwrap();
        assert_eq!(library.resolve(games.clone()).len(), 1);
        assert_eq!(library.visible(games.clone()).len(), 2);

        let arranged = library.arrange_shelves(shelves(), &games);
        assert_eq!(arranged[0].games, [id("a"), id("c")]); // A to Z, unowned dropped
        assert!(arranged[1].games.is_empty()); // its only game is hidden

        library
            .reorder_shelf("test:x", vec![id("c"), id("a")])
            .unwrap();
        library.reorder_shelves(vec!["test:y".into()]).unwrap();
        library.set_shelf_hidden("test:x", true).unwrap();
        library.set_shelf_pinned("test:x", true).unwrap();
        library.set_shelf_theme("test:x", Some("pack/one".into())).unwrap();
        library.set_shelf_theme("test:y", Some("pack/two".into())).unwrap();
        library.set_shelf_theme("test:y", None).unwrap();
        library.set_box(id("a"), Some("pack/two".into())).unwrap();
        library.set_box(id("b"), Some("pack/two".into())).unwrap();
        library.set_box(id("b"), None).unwrap();
        library.unhide(&id("b")).unwrap();

        let library = Library::load(&path).unwrap();
        assert_eq!(library.boxes(), &BTreeMap::from([(id("a"), "pack/two".into())]));
        let arranged = library.arrange_shelves(shelves(), &games);
        assert_eq!(arranged[0].id, "test:y");
        assert_eq!(arranged[1].games, [id("c"), id("a")]);
        assert!(arranged[1].hidden);
        assert!(arranged[1].pinned && !arranged[0].pinned);
        assert_eq!(arranged[1].theme.as_deref(), Some("pack/one"));
        assert_eq!(arranged[0].theme, None);
        assert_eq!(library.resolve(games.clone()).len(), 2);

        // Put on a shelf and taken off it here, whatever the source says.
        let mut library = library;
        let [x, y]: [Shelf; 2] = shelves().try_into().unwrap();
        library.put_on_shelf(&y, id("a"), true).unwrap();
        library.put_on_shelf(&x, id("c"), false).unwrap();
        let mut library = Library::load(&path).unwrap();
        let arranged = library.arrange_shelves(shelves(), &games);
        assert_eq!(arranged[0].games, [id("a"), id("b")]);
        assert_eq!(arranged[1].games, [id("a")]);
        library.put_on_shelf(&y, id("a"), false).unwrap();
        library.put_on_shelf(&x, id("c"), true).unwrap();
        assert!(library.shelves.added.is_empty() && library.shelves.removed.is_empty());

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn games_go_by_the_names_given_to_them() {
        let dir = std::env::temp_dir().join(format!("avalon-names-{}", std::process::id()));
        let path = dir.join("library.json");
        let id = |key: &str| GameId::new("test", key);
        let available = || vec![game("a", "Alpha", None), game("b", "Beta", None)];
        let titles = |library: &Library| -> Vec<(String, Option<String>)> {
            library
                .with_names(available())
                .into_iter()
                .map(|game| (game.title, game.own_title))
                .collect()
        };

        let mut library = Library::load(&path).unwrap();
        library.rename(id("a"), "  Gamma:  One ").unwrap();
        library.rename(id("b"), "Beta").unwrap(); // as it is called anyway
        let mut library = Library::load(&path).unwrap();
        assert_eq!(
            titles(&library),
            [
                ("Beta".into(), None),
                ("Gamma: One".into(), Some("Alpha".into())),
            ]
        );

        library.rename(id("a"), " ").unwrap();
        let library = Library::load(&path).unwrap();
        assert_eq!(titles(&library)[0], ("Alpha".into(), None));

        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn merges_stats_into_the_main_game() {
        let dir = std::env::temp_dir().join(format!("avalon-merge-{}", std::process::id()));
        let path = dir.join("library.json");
        let id = |key: &str| GameId::new("test", key);
        let stats = |key: &str, minutes: u64, unlocked: u32, total: u32| Game {
            playtime: Some(minutes),
            achievements: Some(Achievements { unlocked, total }),
            ..game(key, key, Some(minutes))
        };
        let available = || vec![stats("old", 900, 2, 50), stats("remaster", 60, 30, 40)];

        let mut library = Library::load(&path).unwrap();
        library.add(id("remaster")).unwrap();
        library.merge(&id("remaster"), &id("old")).unwrap();

        let library = Library::load(&path).unwrap();
        let [main] = library.resolve(available()).try_into().unwrap();
        assert_eq!(main.title, "remaster");
        assert_eq!(main.playtime, Some(960));
        assert_eq!(
            main.achievements,
            Some(Achievements {
                unlocked: 30,
                total: 40
            })
        );
        assert_eq!(main.merged, [id("old")]);
        assert_eq!(main.versions.len(), 2);
        assert_eq!(main.plays, None);

        // Play starts the other one, until it is itself again or they part.
        let mut library = library;
        library.set_played(&id("remaster"), id("old")).unwrap();
        let mut library = Library::load(&path).unwrap();
        let [main] = library.resolve(available()).try_into().unwrap();
        assert_eq!(main.plays, Some(id("old")));
        library.set_played(&id("remaster"), id("remaster")).unwrap();
        assert!(library.plays.is_empty());
        library.set_played(&id("remaster"), id("old")).unwrap();

        library.unmerge(&id("remaster")).unwrap();
        let [main] = library.resolve(available()).try_into().unwrap();
        assert_eq!(main.playtime, Some(60));
        assert_eq!(main.plays, None);
        assert!(library.plays.is_empty());

        fs::remove_dir_all(dir).unwrap();
    }
}
