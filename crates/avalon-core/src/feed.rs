//! The feed under the home row: at most six cards of what is worth telling
//! today, each from the player's own games or their own wishlist. With nothing
//! to tell there is no feed.
//!
//! [`cards`] makes every card there could be from what the sources and the
//! journal know; [`Feed`] keeps them on disk with what was already seen, and
//! picks today's.

use std::{
    cmp::Reverse,
    collections::{BTreeMap, HashMap, HashSet},
    fs,
    path::PathBuf,
};

use serde::{Deserialize, Serialize};

use crate::{
    Achievement, Catalog, Error, Game, GameId, Journal, PatchNotes, Result, Screenshot, Wished,
    Wishlist,
};

const DAY: u64 = 24 * 60 * 60;

/// The most cards shown.
const MOST: usize = 11;
/// A card seen on this many days has been read: it goes.
const SEEN_DAYS: usize = 3;
/// What was seen is forgotten after this many days.
const FORGET_SEEN: i64 = 60;

/// A smaller discount is no news.
const WORTH_PERCENT: u32 = 20;
/// The games the user put this high on their wishlist come first.
const TOP_WISHES: u32 = 10;
/// "Out today" stays for this long.
const RELEASE_DAYS: i64 = 3;
/// "The lowest price avalon has seen" means something after this long.
const WATCHED_LONG: u64 = 30 * DAY;

/// An update is news for a week.
const UPDATE_DAYS: u64 = 7;
/// Notes written this long before a game was updated here, or this soon after,
/// are of that update; later ones are of one still to come.
const NOTES_BEFORE: u64 = 5 * DAY;
const NOTES_AFTER: u64 = DAY / 2;

/// Hours worth stopping at.
const MILESTONES: [u64; 3] = [10, 100, 1000];
const MILESTONE_DAYS: u64 = 14;

/// Almost there: this share of a game's achievements, or this few left.
const ALMOST: f32 = 0.9;
const FEW_LEFT: u32 = 3;
/// Games told of at once.
const MOST_ALMOST: usize = 2;
/// A game with fewer is done with sooner than it is read about.
const ENOUGH_ACHIEVEMENTS: u32 = 8;

/// A memory not from this very day is from this many days around it.
const MEMORY_WEEK: i64 = 3;

/// Pictures from another year are of this time of it: this many days around
/// today's date. Nearer in time, the days around it are fewer.
const PICTURES_YEAR: i64 = 15;
/// How many months back pictures are looked for within the last year, and how
/// many days around that date.
const PICTURES_MONTHS: [(i64, i64); 2] = [(6, 7), (1, 4)];
/// Days of pictures kept ready: once one was seen enough, the next is told of.
const MOST_PICTURES: usize = 4;

/// A week is told of until this day of the next one (Wednesday).
const WEEK_TOLD_DAYS: i64 = 3;
/// Minutes: less is hardly a week to look back at.
const WORTH_WEEK: u64 = 60;

/// What a card tells.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "lowercase",
    rename_all_fields = "camelCase"
)]
pub enum News {
    /// A wished game costs less now.
    Sale {
        wished: Wished,
        /// The lowest avalon has seen, having watched for a while.
        lowest: bool,
    },
    /// A wished game has come out.
    Release { wished: Wished },
    /// A game reached a round number of hours (or, with none, every achievement).
    Milestone {
        game: GameId,
        hours: Option<u64>,
        at: u64,
    },
    /// What the player did around this day some years ago.
    Memory {
        game: GameId,
        years: i64,
        /// On this very day; else in the same week.
        exact: bool,
        /// That day (`2023-12-17`).
        date: String,
        screenshots: Vec<Screenshot>,
        achievements: Vec<Achievement>,
    },
    /// Pictures the player took of a game about this time last year, or some
    /// months ago.
    Pictures {
        game: GameId,
        /// How long ago: 12 and its multiples are years.
        months: i64,
        /// That day (`2025-12-19`).
        date: String,
        screenshots: Vec<Screenshot>,
    },
    /// A few achievements from having them all.
    Almost {
        game: GameId,
        unlocked: u32,
        total: u32,
        /// What is left, the one most players have first.
        left: Vec<Achievement>,
    },
    /// An installed game got an update that its makers wrote about.
    Update {
        game: GameId,
        at: u64,
        notes: PatchNotes,
    },
    /// The week, or the year, that was.
    Recap {
        year: bool,
        /// Its first day (`2026-12-14`).
        date: String,
        /// Minutes on each of its days (months).
        bars: Vec<u64>,
        /// The games played, the most played first.
        games: Vec<PlayedFor>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayedFor {
    pub game: GameId,
    pub minutes: u64,
}

/// The kinds the user can turn off, each with how many cards it may have,
/// in the order they are shown: what runs out first.
const KINDS: [(&str, usize); 6] = [
    ("wishlist", 4),
    ("milestone", 2),
    ("memory", 2),
    ("almost", MOST_ALMOST),
    ("update", 3),
    ("week", 1),
];

impl News {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Sale { .. } | Self::Release { .. } => "wishlist",
            Self::Milestone { .. } => "milestone",
            Self::Memory { .. } | Self::Pictures { .. } => "memory",
            Self::Almost { .. } => "almost",
            Self::Update { .. } => "update",
            Self::Recap { .. } => "week",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Card {
    /// The same news has the same key, whenever it is told.
    pub key: String,
    /// Unix timestamp (seconds) of when it stops being news, if it does.
    pub until: Option<u64>,
    #[serde(flatten)]
    pub news: News,
}

/// Days as the player's clock has them: numbered, from 1 January 1970.
#[derive(Clone, Copy, Debug)]
pub struct Clock {
    /// Unix timestamp (seconds).
    pub now: u64,
    /// Seconds the local time is ahead of UTC.
    pub offset: i64,
}

impl Clock {
    pub fn today(&self) -> i64 {
        self.day_of(self.now)
    }

    fn day_of(&self, time: u64) -> i64 {
        (time as i64 + self.offset).div_euclid(DAY as i64)
    }

    /// When a day starts.
    fn start_of(&self, day: i64) -> u64 {
        (day * DAY as i64 - self.offset).max(0) as u64
    }
}

/// Number of a day in the calendar (Howard Hinnant's `days_from_civil`).
fn day_number(year: i64, month: i64, day: i64) -> i64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year.div_euclid(400);
    let of_era = year - era * 400;
    let of_year = (153 * (month + if month > 2 { -3 } else { 9 }) + 2) / 5 + day - 1;
    era * 146_097 + of_era * 365 + of_era / 4 - of_era / 100 + of_year - 719_468
}

/// The year, month and day of a day's number (counted from the first of 1970).
pub fn calendar(day: i64) -> (i64, i64, i64) {
    let day = day + 719_468;
    let era = day.div_euclid(146_097);
    let of_era = day - era * 146_097;
    let year = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let month = (5 * of_year + 2) / 153;
    let date = of_year - (153 * month + 2) / 5 + 1;
    let month = if month < 10 { month + 3 } else { month - 9 };
    (year + era * 400 + i64::from(month <= 2), month, date)
}

fn written(day: i64) -> String {
    let (year, month, date) = calendar(day);
    format!("{year:04}-{month:02}-{date:02}")
}

/// Days since Monday.
fn weekday(day: i64) -> i64 {
    (day + 3).rem_euclid(7)
}

/// What the player has of one game from before: for [`memory`].
struct Past {
    game: GameId,
    screenshots: Vec<Screenshot>,
    achievements: Vec<Achievement>,
}

/// The lowest price seen of each wished game, in one country's money.
#[derive(Clone, Default, Serialize, Deserialize)]
struct Prices {
    country: String,
    /// Game -> cents, and since when it is watched. (Called `lowest` while some
    /// prices in it were not the game's own.)
    #[serde(default, rename = "watched")]
    lowest: BTreeMap<GameId, (u64, u64)>,
}

impl Prices {
    /// Notes a price; whether it is the lowest after a good while of watching.
    fn note(&mut self, game: &GameId, cents: u64, now: u64) -> bool {
        let (lowest, since) = self.lowest.entry(game.clone()).or_insert((cents, now));
        let is_lowest = cents <= *lowest;
        *lowest = cents.min(*lowest);
        is_lowest && now.saturating_sub(*since) >= WATCHED_LONG
    }
}

/// What is on the user's wishlist that is worth telling: what came out, then
/// what costs less, the games they want most first.
fn wishes(wished: Vec<Wished>, prices: &mut Prices, clock: Clock) -> Vec<Card> {
    let mut out = Vec::new();
    let mut sales = Vec::new();
    for wished in wished {
        let lowest = wished
            .price
            .as_ref()
            .is_some_and(|price| prices.note(&wished.game, price.cents, clock.now));
        let age = wished
            .released
            .filter(|&at| at <= clock.now)
            .map(|at| clock.today() - clock.day_of(at));
        if age.is_some_and(|days| days < RELEASE_DAYS) {
            let day = clock.day_of(wished.released.unwrap_or(0));
            out.push(Card {
                key: format!("release-{}", wished.game),
                until: Some(clock.start_of(day + RELEASE_DAYS)),
                news: News::Release { wished },
            });
        } else if let Some(price) = wished.price.as_ref().filter(|p| p.percent >= WORTH_PERCENT) {
            let top = wished.rank.is_some_and(|rank| rank <= TOP_WISHES);
            let order = (!top, Reverse(price.percent), price.ends.unwrap_or(u64::MAX));
            let card = Card {
                key: format!("sale-{}-{}", wished.game, price.ends.unwrap_or(price.cents)),
                until: price.ends,
                news: News::Sale { wished, lowest },
            };
            sales.push((order, card));
        }
    }
    sales.sort_by_key(|(order, _)| *order);
    out.extend(sales.into_iter().map(|(_, card)| card));
    out
}

/// Updates here of installed games that were played before, with what their
/// makers wrote about each. `main` gives the game one is merged into, else itself.
fn updates(
    games: &[Game],
    now: u64,
    updated: impl Fn(&GameId) -> Option<u64>,
    notes: impl Fn(&GameId) -> Option<PatchNotes>,
    main: impl Fn(&GameId) -> GameId,
) -> Vec<Card> {
    let mut found: Vec<(u64, &GameId)> = games
        .iter()
        // Never played, it was only just installed: no update.
        .filter(|game| game.installed && game.playtime.unwrap_or(0) > 0)
        .filter_map(|game| Some((updated(&game.id)?, &game.id)))
        .filter(|(at, _)| at + UPDATE_DAYS * DAY > now)
        .collect();
    found.sort_by_key(|(at, _)| Reverse(*at));
    found
        .into_iter()
        .filter_map(|(at, id)| {
            let of_it = at.saturating_sub(NOTES_BEFORE)..at + NOTES_AFTER;
            let notes = notes(id).filter(|notes| of_it.contains(&notes.date))?;
            Some(Card {
                key: format!("update-{id}-{}", notes.date),
                until: Some(at + UPDATE_DAYS * DAY),
                news: News::Update {
                    game: main(id),
                    at,
                    notes,
                },
            })
        })
        .collect()
}

/// Round numbers of hours just passed, and games just finished off. `grown`
/// is by how many minutes each game grew since the last look.
fn milestones(
    games: &[Game],
    grown: &HashMap<GameId, u64>,
    finished: impl Fn(&Game) -> Option<u64>,
    now: u64,
) -> Vec<Card> {
    let until = |at: u64| at + MILESTONE_DAYS * DAY;
    let mut found = Vec::new();
    for game in games {
        let growth: u64 = std::iter::once(&game.id)
            .chain(&game.merged)
            .filter_map(|id| grown.get(id))
            .sum();
        let total = game.playtime.unwrap_or(0);
        let passed = MILESTONES
            .into_iter()
            .rfind(|hours| (total.saturating_sub(growth) + 1..=total).contains(&(hours * 60)));
        if let Some(hours) = passed {
            found.push(Card {
                key: format!("hours-{}-{hours}", game.id),
                until: Some(until(now)),
                news: News::Milestone {
                    game: game.id.clone(),
                    hours: Some(hours),
                    at: now,
                },
            });
        }
        let whole = game
            .achievements
            .is_some_and(|a| a.total > 0 && a.unlocked == a.total);
        // One nobody has opened lately was not finished lately either.
        let lately = game.last_played.is_some_and(|last| until(last) > now);
        if whole
            && lately
            && let Some(at) = finished(game).filter(|&at| until(at) > now)
        {
            found.push(Card {
                key: format!("perfect-{}", game.id),
                until: Some(until(at)),
                news: News::Milestone {
                    game: game.id.clone(),
                    hours: None,
                    at,
                },
            });
        }
    }
    found
}

/// What the player did on this day in another year, else in this week:
/// pictures before achievements, the day with the most of them.
fn memory(past: Vec<Past>, clock: Clock) -> Option<Card> {
    let today = clock.today();
    let (year, month, date) = calendar(today);
    // How many years ago a day was around this one, and how many days off.
    let near = |day: i64| {
        let then = calendar(day).0;
        (then - 1..=then + 1)
            .filter(|&then| then < year)
            .map(|then| (year - then, (day - day_number(then, month, date)).abs()))
            .filter(|&(_, off)| off <= MEMORY_WEEK)
            .min_by_key(|&(_, off)| off)
    };
    let mut days: HashMap<(usize, i64), (Vec<Screenshot>, Vec<Achievement>)> = HashMap::new();
    let mut ids = Vec::new();
    for (index, past) in past.into_iter().enumerate() {
        ids.push(past.game);
        for shot in past.screenshots {
            if let Some(day) = shot.taken.as_deref().and_then(day_taken)
                && near(day).is_some()
            {
                days.entry((index, day)).or_default().0.push(shot);
            }
        }
        for achievement in past.achievements {
            // 0: unlocked, but Steam does not say when.
            if let Some(at) = achievement.unlocked_at.filter(|&at| at > 0)
                && let day = clock.day_of(at)
                && near(day).is_some()
            {
                days.entry((index, day)).or_default().1.push(achievement);
            }
        }
    }
    let ((index, day), (mut screenshots, mut achievements)) =
        days.into_iter()
            .max_by_key(|(key, (shots, achievements))| {
                let off = near(key.1).map_or(i64::MAX, |(_, off)| off);
                // The last two only so that it is the same one every time.
                (
                    off == 0,
                    shots.len(),
                    achievements.len(),
                    Reverse(off),
                    key.1,
                    Reverse(key.0),
                )
            })?;
    let (years, off) = near(day)?;
    // As they happened.
    screenshots.sort_by(|a, b| a.taken.cmp(&b.taken));
    achievements.sort_by_key(|achievement| achievement.unlocked_at);
    Some(Card {
        key: format!("memory-{}", written(today)),
        until: Some(clock.start_of(today + 1)),
        news: News::Memory {
            game: ids.swap_remove(index),
            years,
            exact: off == 0,
            date: written(day),
            screenshots,
            achievements,
        },
    })
}

/// Days the player took pictures on about this time in other years, last year's
/// first; then those of half a year and of a month ago. Of each, the day with
/// the most of them.
fn pictures(past: &[Past], clock: Clock) -> Vec<Card> {
    let today = clock.today();
    let (year, month, date) = calendar(today);
    // How many months ago a day was, if it is one of those looked for, and how many days off.
    let near = |day: i64| {
        let then = calendar(day).0;
        let years = (then - 1..=then + 1)
            .filter(|&then| then < year)
            .map(|then| {
                (
                    (year - then) * 12,
                    day_number(then, month, date),
                    PICTURES_YEAR,
                )
            });
        let months = PICTURES_MONTHS.into_iter().map(|(back, around)| {
            let of_all = year * 12 + month - 1 - back;
            let then = day_number(of_all.div_euclid(12), of_all.rem_euclid(12) + 1, date);
            (back, then, around)
        });
        years
            .chain(months)
            .map(|(back, then, around)| (back, (day - then).abs(), around))
            .filter(|&(_, off, around)| off <= around)
            .map(|(back, off, _)| (back, off))
            .min_by_key(|&(_, off)| off)
    };
    let mut days: BTreeMap<(usize, i64), Vec<Screenshot>> = BTreeMap::new();
    for (index, past) in past.iter().enumerate() {
        for shot in &past.screenshots {
            if let Some(day) = shot.taken.as_deref().and_then(day_taken)
                && near(day).is_some()
            {
                days.entry((index, day)).or_default().push(shot.clone());
            }
        }
    }
    let mut found: Vec<_> = days
        .into_iter()
        .filter_map(|((index, day), shots)| {
            let (months, off) = near(day)?;
            // Years before months, the last one first; of the months, half a year first.
            let order = if months >= 12 {
                months
            } else {
                10_000 - months
            };
            Some((
                (order, Reverse(shots.len()), off),
                index,
                day,
                months,
                shots,
            ))
        })
        .collect();
    found.sort_by_key(|&(order, ..)| order);
    found.truncate(MOST_PICTURES);
    found
        .into_iter()
        .map(|(_, index, day, months, mut screenshots)| {
            let game = past[index].game.clone();
            // As they were taken.
            screenshots.sort_by(|a, b| a.taken.cmp(&b.taken));
            Card {
                key: format!("pictures-{game}-{}", written(day)),
                until: Some(clock.start_of(today + 1)),
                news: News::Pictures {
                    game,
                    months,
                    date: written(day),
                    screenshots,
                },
            }
        })
        .collect()
}

/// The day in a screenshot's time (`2026-12-11T19:07:56`).
fn day_taken(taken: &str) -> Option<i64> {
    let mut parts = taken.get(..10)?.split('-').map(|part| part.parse::<i64>());
    let mut next = || parts.next()?.ok();
    Some(day_number(next()?, next()?, next()?))
}

/// The games closest to having every achievement. `left` gives those still
/// locked, if it can be told which.
fn almost(games: &[Game], left: impl Fn(&Game) -> Vec<Achievement>) -> Vec<Card> {
    let mut close: Vec<(&Game, u32, u32)> = games
        .iter()
        .filter_map(|game| Some((game, game.achievements?)))
        .filter(|(_, a)| a.total >= ENOUGH_ACHIEVEMENTS && a.unlocked < a.total)
        .filter(|(_, a)| {
            a.unlocked as f32 >= ALMOST * a.total as f32 || a.total - a.unlocked <= FEW_LEFT
        })
        .map(|(game, a)| (game, a.unlocked, a.total))
        .collect();
    close.sort_by_key(|(game, unlocked, total)| (total - unlocked, Reverse(game.last_played)));
    let cards = close.into_iter().filter_map(|(game, unlocked, total)| {
        let mut left = left(game);
        if left.is_empty() {
            return None;
        }
        left.sort_by(|a, b| b.rarity.unwrap_or(0.0).total_cmp(&a.rarity.unwrap_or(0.0)));
        Some(Card {
            key: format!("almost-{}-{unlocked}", game.id),
            until: None,
            news: News::Almost {
                game: game.id.clone(),
                unlocked,
                total,
                left,
            },
        })
    });
    cards.take(MOST_ALMOST).collect()
}

/// The year that was, in the last days of December; else, early in the week,
/// the week that was. Only one the journal was there for from its start.
/// `main` gives the game one is merged into, else itself.
fn recap(journal: &Journal, clock: Clock, main: impl Fn(&GameId) -> GameId) -> Option<Card> {
    let today = clock.today();
    let (year, month, date) = calendar(today);
    let since = journal.since()?;

    // From the first day of each bar to the first of the next.
    let sum = |days: Vec<i64>| {
        let mut games: HashMap<GameId, u64> = HashMap::new();
        let mut bars = Vec::new();
        for span in days.windows(2) {
            let played = journal.between(clock.start_of(span[0]), clock.start_of(span[1]));
            bars.push(played.values().sum());
            for (game, minutes) in played {
                *games.entry(main(&game)).or_default() += minutes;
            }
        }
        let mut games: Vec<PlayedFor> = games
            .into_iter()
            .map(|(game, minutes)| PlayedFor { game, minutes })
            .collect();
        games.sort_by(|a, b| b.minutes.cmp(&a.minutes).then(a.game.cmp(&b.game)));
        (bars, games)
    };

    if month == 12 && date >= 26 {
        let first = day_number(year, 1, 1);
        // Some of January may be missing from it, no more.
        if since < clock.start_of(day_number(year, 2, 1)) {
            let months = (1..=12).map(|month| day_number(year, month, 1));
            let (bars, games) = sum(months.chain([day_number(year + 1, 1, 1)]).collect());
            return Some(Card {
                key: format!("year-{year}"),
                until: Some(clock.start_of(day_number(year + 1, 1, 8))),
                news: News::Recap {
                    year: true,
                    date: written(first),
                    bars,
                    games,
                },
            });
        }
    }

    let monday = today - weekday(today);
    let first = monday - 7;
    if today >= monday + WEEK_TOLD_DAYS || since >= clock.start_of(first + 1) {
        return None;
    }
    let (bars, games) = sum((first..=monday).collect());
    (bars.iter().sum::<u64>() >= WORTH_WEEK).then(|| Card {
        key: format!("week-{}", written(first)),
        until: Some(clock.start_of(monday + WEEK_TOLD_DAYS)),
        news: News::Recap {
            year: false,
            date: written(first),
            bars,
            games,
        },
    })
}

/// On-disk format. `version` leaves room for future migrations.
#[derive(Default, Serialize, Deserialize)]
struct FeedFile {
    version: u32,
    /// Every card there could be, the best of each kind first.
    cards: Vec<Card>,
    /// Card -> the days it was looked at.
    seen: BTreeMap<String, Vec<i64>>,
    prices: Prices,
    /// How many games are on the wishlist, once it was read.
    wishes: Option<usize>,
}

const FORMAT_VERSION: u32 = 1;

pub struct Feed {
    path: PathBuf,
    file: FeedFile,
}

impl Feed {
    /// Opens the feed kept at `path`. One that cannot be read starts over: all
    /// it loses is made again, or was only news.
    pub fn load(path: impl Into<PathBuf>) -> Self {
        let path = path.into();
        let file = fs::read_to_string(&path)
            .ok()
            .and_then(|text| serde_json::from_str::<FeedFile>(&text).ok())
            .filter(|file| file.version == FORMAT_VERSION)
            .unwrap_or_else(|| FeedFile {
                version: FORMAT_VERSION,
                ..FeedFile::default()
            });
        Self { path, file }
    }

    /// Makes the cards anew from what the sources know now: `games` are the
    /// user's, merged stats applied, hidden ones left out. May be slow (it can
    /// ask the network); the wishlist is not asked for unless it is to be shown.
    pub fn renew(
        &mut self,
        catalog: &Catalog,
        games: &[Game],
        journal: &mut Journal,
        off: &[String],
        clock: Clock,
    ) -> Result<()> {
        let now = clock.now;
        // A game merged into another is part of it: only the main one is told of.
        let joined: HashMap<GameId, GameId> = games
            .iter()
            .flat_map(|game| game.merged.iter().map(|id| (id.clone(), game.id.clone())))
            .collect();
        let main = |id: &GameId| joined.get(id).unwrap_or(id).clone();
        let whole: Vec<Game> = games
            .iter()
            .filter(|game| !joined.contains_key(&game.id))
            .cloned()
            .collect();
        let grown = journal.count(&catalog.games()?, now)?;
        let wishlist = if off.iter().any(|kind| kind == "wishlist") {
            None
        } else {
            catalog.wishlist()
        };

        // Hours pass a round number once: told then, kept until it is old. A
        // wishlist that could not be read this time keeps its cards as well.
        let mut cards: Vec<Card> = std::mem::take(&mut self.file.cards)
            .into_iter()
            .filter(|card| card.until.is_none_or(|until| until > now))
            .filter(|card| match card.news {
                News::Milestone {
                    ref game, hours, ..
                } => hours.is_some() && !joined.contains_key(game),
                News::Sale { .. } | News::Release { .. } => wishlist.is_none(),
                _ => false,
            })
            .collect();

        if let Some(wishlist) = wishlist {
            cards.extend(self.wishes_in(wishlist, games, clock));
        }

        // The game as it is, or the one merged into it that is furthest along.
        let achievements = |game: &Game, list: &dyn Fn(&GameId) -> Result<Vec<Achievement>>| {
            std::iter::once(&game.id)
                .chain(&game.merged)
                .filter_map(|id| list(id).ok())
                .max_by_key(|list| list.iter().filter(|a| a.unlocked_at.is_some()).count())
                .unwrap_or_default()
        };
        let known = |id: &GameId| catalog.known_achievements(id);

        let passed = milestones(
            &whole,
            &grown,
            |game| {
                let all = achievements(game, &known);
                all.iter().filter_map(|a| a.unlocked_at).max()
            },
            now,
        );
        cards.retain(|card| passed.iter().all(|new| new.key != card.key));
        cards.extend(passed);

        let details = |id: &GameId| catalog.details(id).ok().flatten();
        let past: Vec<Past> = whole
            .iter()
            .filter(|game| game.playtime.unwrap_or(0) > 0)
            .map(|game| {
                let copies = || std::iter::once(&game.id).chain(&game.merged);
                Past {
                    game: game.id.clone(),
                    screenshots: copies()
                        .filter_map(details)
                        .flat_map(|known| known.screenshots)
                        .collect(),
                    achievements: copies().filter_map(|id| known(id).ok()).flatten().collect(),
                }
            })
            .collect();
        let mut pictures = pictures(&past, clock);
        if let Some(card) = memory(past, clock) {
            // The same day is not told of twice.
            if let News::Memory { game, date, .. } = &card.news {
                let told = (game, date);
                pictures.retain(|card| !matches!(&card.news, News::Pictures { game, date, .. } if (game, date) == told));
            }
            cards.push(card);
        }
        cards.extend(pictures);

        cards.extend(almost(&whole, |game| {
            let mut all = achievements(game, &|id| catalog.achievement_list(id));
            all.retain(|achievement| achievement.unlocked_at.is_none());
            all
        }));
        cards.extend(updates(
            games,
            now,
            |id| details(id)?.updated,
            |id| catalog.patch_notes(id).ok().flatten(),
            main,
        ));
        cards.extend(recap(journal, clock, main));

        self.file.cards = cards;
        let today = clock.today();
        self.file
            .seen
            .retain(|_, days| days.iter().any(|day| today - day < FORGET_SEEN));
        self.save()
    }

    /// The cards of a wishlist, its prices noted. A game of it that is the
    /// user's by now is left out.
    fn wishes_in(&mut self, wishlist: Wishlist, games: &[Game], clock: Clock) -> Vec<Card> {
        self.file.wishes = Some(wishlist.games.len());
        if self.file.prices.country != wishlist.country {
            self.file.prices = Prices {
                country: wishlist.country,
                ..Prices::default()
            };
        }
        let mut wished = wishlist.games;
        wished.retain(|wished| games.iter().all(|game| game.id != wished.game));
        let wanted: HashSet<&GameId> = wished.iter().map(|wished| &wished.game).collect();
        self.file.prices.lowest.retain(|id, _| wanted.contains(id));
        wishes(wished, &mut self.file.prices, clock)
    }

    /// Today's cards, without the kinds that are `off`.
    pub fn today(&self, off: &[String], clock: Clock) -> Vec<Card> {
        let today = clock.today();
        let news = |card: &&Card| {
            let seen = self.file.seen.get(&card.key);
            let before = seen.map_or(0, |days| days.iter().filter(|&&day| day != today).count());
            before < SEEN_DAYS
                && card.until.is_none_or(|until| until > clock.now)
                && !off.iter().any(|kind| kind == card.news.kind())
        };
        // The best of each kind first, then seconds where there is room.
        let mut picked: Vec<(usize, usize, &Card)> = Vec::new();
        for (kind, (name, most)) in KINDS.into_iter().enumerate() {
            let of_kind = self
                .file
                .cards
                .iter()
                .filter(|card| card.news.kind() == name);
            let best = of_kind.filter(news).take(most).enumerate();
            picked.extend(best.map(|(place, card)| (place, kind, card)));
        }
        picked.sort_by_key(|&(place, kind, _)| (place, kind));
        picked.truncate(MOST);
        picked.sort_by_key(|&(place, kind, _)| (kind, place));
        picked
            .into_iter()
            .map(|(_, _, card)| card.clone())
            .collect()
    }

    /// How many games are on the wishlist, if it was ever read; none of them
    /// may also mean that it is private.
    pub fn wishes(&self) -> Option<usize> {
        self.file.wishes
    }

    /// The player has had a card under the cursor.
    pub fn saw(&mut self, key: String, clock: Clock) -> Result<()> {
        let today = clock.today();
        let days = self.file.seen.entry(key).or_default();
        if days.contains(&today) {
            return Ok(());
        }
        days.push(today);
        self.save()
    }

    /// Written to a temporary file first, so it is never left half-written.
    fn save(&self) -> Result<()> {
        if let Some(dir) = self.path.parent() {
            fs::create_dir_all(dir).map_err(|e| Error::io(dir, e))?;
        }
        let json = serde_json::to_string(&self.file).expect("the feed is always serializable");
        let tmp = self.path.with_extension("json.tmp");
        fs::write(&tmp, json).map_err(|e| Error::io(&tmp, e))?;
        fs::rename(&tmp, &self.path).map_err(|e| Error::io(&self.path, e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Achievements, Artwork, Price};

    /// Thursday, 17 December 2026, 12:00 in a place an hour ahead of UTC.
    const CLOCK: Clock = Clock {
        now: 1_797_505_200,
        offset: 3600,
    };

    fn id(key: &str) -> GameId {
        GameId::new("steam", key)
    }

    fn game(key: &str, hours: u64) -> Game {
        Game {
            id: id(key),
            title: key.to_owned(),
            own_title: None,
            artwork: Artwork::default(),
            last_played: Some(CLOCK.now - DAY),
            playtime: Some(hours * 60),
            recent: None,
            achievements: None,
            merged: Vec::new(),
            versions: Vec::new(),
            plays: None,
            installed: true,
        }
    }

    fn achievement(name: &str, unlocked_at: Option<u64>, rarity: Option<f32>) -> Achievement {
        Achievement {
            id: name.to_owned(),
            name: name.to_owned(),
            description: String::new(),
            hidden: false,
            unlocked_at,
            icon: None,
            icon_locked: None,
            rarity,
        }
    }

    fn wished(key: &str, rank: Option<u32>, percent: u32, ends: u64) -> Wished {
        Wished {
            game: id(key),
            title: key.to_owned(),
            artwork: Artwork::default(),
            rank,
            released: Some(5),
            soon: None,
            free: false,
            subscription: None,
            price: Some(Price {
                now: "5".into(),
                cents: 500,
                before: "10".into(),
                percent,
                ends: Some(ends),
            }),
        }
    }

    fn temp(name: &str) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("avalon-feed-{name}-{}.json", std::process::id()));
        let _ = fs::remove_file(&path);
        path
    }

    fn keys(cards: &[Card]) -> Vec<&str> {
        cards.iter().map(|card| card.key.as_str()).collect()
    }

    #[test]
    fn counts_days_as_the_calendar_does() {
        assert_eq!(day_number(1970, 1, 1), 0);
        assert_eq!(written(CLOCK.today()), "2026-12-17");
        assert_eq!(weekday(CLOCK.today()), 3);
        for day in [-800, 59, 11_016, 19_782, 20_804] {
            let (year, month, date) = calendar(day);
            assert_eq!(day_number(year, month, date), day);
        }
        // Half past midnight here is still yesterday in UTC.
        let midnight = CLOCK.start_of(CLOCK.today());
        assert_eq!(CLOCK.day_of(midnight), CLOCK.today());
        assert_eq!(CLOCK.day_of(midnight - 1), CLOCK.today() - 1);
    }

    #[test]
    fn the_most_wanted_discounts_come_first() {
        let end = CLOCK.now + DAY;
        let mut out = wished("out", None, 0, end);
        out.released = Some(CLOCK.now - 60);
        let list = vec![
            wished("small", Some(1), 10, end),
            wished("big", None, 80, end),
            wished("top", Some(2), 40, end),
            out,
        ];
        let mut prices = Prices::default();
        let cards = wishes(list.clone(), &mut prices, CLOCK);
        let sale = |key: &str| format!("sale-steam:{key}-{end}");
        assert_eq!(
            keys(&cards),
            ["release-steam:out", &sale("top"), &sale("big")]
        );
        // Watched long enough, it can be told that it was never lower.
        let lowest = |cards: &[Card]| match cards[1].news {
            News::Sale { lowest, .. } => lowest,
            _ => panic!(),
        };
        assert!(!lowest(&cards));
        let later = Clock {
            now: CLOCK.now + WATCHED_LONG,
            ..CLOCK
        };
        let mut list = list;
        list[3].released = Some(later.now);
        assert!(lowest(&wishes(list, &mut prices, later)));
    }

    #[test]
    fn only_an_update_its_makers_wrote_about_is_news() {
        let notes = |date| {
            Some(PatchNotes {
                title: "Patch".into(),
                date,
                text: "Fixed".into(),
            })
        };
        let now = CLOCK.now;
        let games = ["a", "b", "c", "d"].map(|key| game(key, 5));
        let games = [&games[..], &[game("new", 0)]].concat();
        let cards = updates(
            &games,
            now,
            |game| (*game != id("c")).then_some(now - DAY),
            |game| {
                notes(match game.key() {
                    "b" => 5,
                    // Of an update not here yet.
                    "d" => now,
                    _ => now - 2 * DAY,
                })
            },
            |_| id("main"),
        );
        assert_eq!(keys(&cards), [format!("update-steam:a-{}", now - 2 * DAY)]);
        // Told of the game it is merged into.
        assert!(matches!(&cards[0].news, News::Update { game, .. } if *game == id("main")));
    }

    #[test]
    fn marks_round_hours_and_finished_games() {
        let mut done = game("done", 50);
        done.achievements = Some(Achievements {
            unlocked: 9,
            total: 9,
        });
        let mut old = done.clone();
        old.id = id("old");
        let games = [game("a", 100), game("b", 99), done, old];
        let grown = HashMap::from([(id("a"), 30), (id("b"), 30)]);
        let finished = |game: &Game| {
            Some(if game.id == id("old") {
                5
            } else {
                CLOCK.now - DAY
            })
        };
        let cards = milestones(&games, &grown, finished, CLOCK.now);
        assert_eq!(keys(&cards), ["hours-steam:a-100", "perfect-steam:done"]);
        // Not grown past it just now: nothing.
        assert!(milestones(&games[..1], &HashMap::new(), finished, CLOCK.now).is_empty());
    }

    #[test]
    fn remembers_this_very_day_before_the_week_around_it() {
        let shot = |taken: &str| Screenshot {
            image: crate::Image::Url(taken.to_owned()),
            thumbnail: crate::Image::Url(taken.to_owned()),
            taken: Some(format!("{taken}T20:00:00")),
        };
        let past = |key: &str, shots: &[&str], at: Option<u64>| Past {
            game: id(key),
            screenshots: shots.iter().map(|taken| shot(taken)).collect(),
            achievements: vec![achievement("A", at, None)],
        };
        let two_years = CLOCK.start_of(day_number(2024, 12, 17)) + 60;
        let told = |past: Vec<Past>| match memory(past, CLOCK).map(|card| card.news) {
            Some(News::Memory {
                game,
                years,
                exact,
                date,
                ..
            }) => Some((game.key().to_owned(), years, exact, date)),
            _ => None,
        };
        let week = || past("week", &["2025-12-19", "2025-12-19"], None);
        assert_eq!(
            told(vec![week(), past("day", &[], Some(two_years))]),
            Some(("day".into(), 2, true, "2024-12-17".into()))
        );
        assert_eq!(
            told(vec![week()]),
            Some(("week".into(), 1, false, "2025-12-19".into()))
        );
        // This year's are no memory yet, nor is another time of the year.
        let now = past("now", &["2026-12-17", "2025-11-01"], Some(0));
        assert_eq!(told(vec![now]), None);
    }

    #[test]
    fn shows_pictures_of_last_year_before_those_of_some_months_ago() {
        let past = |key: &str, days: &[&str]| Past {
            game: id(key),
            screenshots: days
                .iter()
                .map(|day| Screenshot {
                    image: crate::Image::Url(String::new()),
                    thumbnail: crate::Image::Url(String::new()),
                    taken: Some(format!("{day}T20:00:00")),
                })
                .collect(),
            achievements: Vec::new(),
        };
        let told = |past: &[Past], clock| -> Vec<(String, i64)> {
            pictures(past, clock)
                .into_iter()
                .map(|card| match card.news {
                    News::Pictures { months, .. } => (card.key, months),
                    _ => panic!(),
                })
                .collect()
        };
        // Today is 17 December 2026.
        let games = [
            past("month", &["2026-11-16", "2026-11-16", "2026-11-16"]),
            past("half", &["2026-06-20"]),
            past("older", &["2024-12-17"]),
            past("last", &["2025-12-04", "2025-12-30", "2025-12-30"]),
            // This week, and another time of the year.
            past("no", &["2026-12-16", "2025-09-01", "2026-11-25"]),
        ];
        let card = |key: &str, months| (format!("pictures-steam:{key}"), months);
        assert_eq!(
            told(&games, CLOCK),
            [
                card("last-2025-12-30", 12),
                card("last-2025-12-04", 12),
                card("older-2024-12-17", 24),
                card("half-2026-06-20", 6),
            ]
        );
        assert_eq!(told(&games[..1], CLOCK), [card("month-2026-11-16", 1)]);
        // In January, a month ago is in the year before.
        let january = Clock {
            now: CLOCK.now + 31 * DAY,
            ..CLOCK
        };
        let december = [past("december", &["2026-12-17"])];
        assert_eq!(told(&december, january), [card("december-2026-12-17", 1)]);
    }

    #[test]
    fn remembers_across_the_new_year() {
        let clock = Clock {
            now: CLOCK.now + 15 * DAY,
            ..CLOCK
        };
        assert_eq!(written(clock.today()), "2027-01-01");
        let at = clock.start_of(day_number(2025, 12, 31)) + 60;
        let past = Past {
            game: id("a"),
            screenshots: Vec::new(),
            achievements: vec![achievement("A", Some(at), None)],
        };
        let News::Memory { years, exact, .. } = memory(vec![past], clock).unwrap().news else {
            panic!()
        };
        assert_eq!((years, exact), (1, false));
    }

    #[test]
    fn the_closest_to_done_shows_its_easiest_first() {
        let with = |key: &str, unlocked, total| {
            let mut game = game(key, 10);
            game.achievements = Some(Achievements { unlocked, total });
            game
        };
        let games = [
            with("far", 10, 50),
            with("whole", 50, 50),
            with("near", 47, 50),
            with("nearer", 48, 50),
            with("tiny", 1, 3),
        ];
        let left = |game: &Game| match game.id.key() {
            // Not known which: the next one is told of.
            "nearer" => Vec::new(),
            _ => vec![
                achievement("rare", None, Some(1.0)),
                achievement("easy", None, Some(40.0)),
            ],
        };
        let cards = almost(&games, left);
        assert_eq!(keys(&cards), ["almost-steam:near-47"]);
        let News::Almost { left, .. } = &cards[0].news else {
            panic!()
        };
        assert_eq!(left[0].id, "easy");
    }

    #[test]
    fn looks_back_at_a_whole_week_only() {
        let path = temp("week");
        let mut journal = Journal::load(&path).unwrap();
        // Tuesday, 22 December: the week before is the 14th to the 20th.
        let tuesday = Clock {
            now: CLOCK.now + 5 * DAY,
            ..CLOCK
        };
        let monday = CLOCK.start_of(day_number(2026, 12, 14));
        journal
            .played(id("a"), monday + 3600, monday + 3 * 3600)
            .unwrap();
        // Over midnight, into Saturday.
        let friday = monday + 5 * DAY - 1800;
        journal.played(id("b"), friday, friday + 3600).unwrap();
        let card = recap(&journal, tuesday, GameId::clone).unwrap();
        assert_eq!(card.key, "week-2026-12-14");
        let News::Recap { bars, games, .. } = card.news else {
            panic!()
        };
        assert_eq!(bars, [120, 0, 0, 0, 30, 30, 0]);
        assert_eq!(games[0].game, id("a"));
        assert_eq!(games[1].minutes, 60);
        // Merged into one, they were played as one.
        let News::Recap { games, .. } = recap(&journal, tuesday, |_| id("a")).unwrap().news else {
            panic!()
        };
        assert_eq!(
            games,
            [PlayedFor {
                game: id("a"),
                minutes: 180
            }]
        );
        // On Thursday it is no longer told; nor one the journal began in.
        assert!(
            recap(
                &journal,
                Clock {
                    now: tuesday.now + 2 * DAY,
                    ..CLOCK
                },
                GameId::clone
            )
            .is_none()
        );
        let _ = fs::remove_file(&path);
        let mut late = Journal::load(&path).unwrap();
        late.played(id("a"), friday, friday + 7200).unwrap();
        assert!(recap(&late, tuesday, GameId::clone).is_none());
        fs::remove_file(&path).unwrap();
    }

    #[test]
    fn shows_a_few_of_each_kind_and_lets_go_of_what_was_read() {
        let path = temp("pick");
        let mut feed = Feed::load(&path);
        let end = CLOCK.now + 30 * DAY;
        let sale = |key: &str| Card {
            key: key.to_owned(),
            until: Some(end),
            news: News::Sale {
                wished: wished(key, None, 50, end),
                lowest: false,
            },
        };
        let update = |key: &str, until| Card {
            key: key.to_owned(),
            until: Some(until),
            news: News::Update {
                game: id(key),
                at: CLOCK.now,
                notes: PatchNotes {
                    title: String::new(),
                    date: 0,
                    text: String::new(),
                },
            },
        };
        feed.file.cards = vec![
            update("u1", end),
            update("old", CLOCK.now),
            update("u2", end),
            update("u3", end),
            update("u4", end),
            sale("s1"),
            sale("s2"),
            sale("s3"),
            sale("s4"),
            sale("s5"),
        ];
        assert_eq!(
            keys(&feed.today(&[], CLOCK)),
            ["s1", "s2", "s3", "s4", "u1", "u2", "u3"]
        );
        assert_eq!(
            keys(&feed.today(&["wishlist".into()], CLOCK)),
            ["u1", "u2", "u3"]
        );

        let day = |days: u64| Clock {
            now: CLOCK.now + days * DAY,
            ..CLOCK
        };
        for days in 0..3 {
            feed.saw("s1".into(), day(days)).unwrap();
            feed.saw("s1".into(), day(days)).unwrap();
            // It stays for the whole of the day it is seen on.
            assert_eq!(feed.today(&[], day(days))[0].key, "s1");
        }
        let again = Feed::load(&path);
        assert_eq!(again.file.seen["s1"].len(), 3);
        assert_eq!(feed.today(&[], day(3))[0].key, "s2");
        fs::remove_file(&path).unwrap();
    }
}
