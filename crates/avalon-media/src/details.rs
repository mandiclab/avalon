//! What is known of a film or a series: its poster, what it is about, its
//! episodes' names. Asked of Cinemeta, the open catalogue behind Stremio, which
//! wants no key and no account; it hears the title and nothing else. Answers are
//! kept, so each is asked for once in a long while.

use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::{Mutex, MutexGuard, PoisonError},
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{kept, name::comparable};

const CATALOGUE: &str = "https://v3-cinemeta.strem.io";
const TIMEOUT: Duration = Duration::from_secs(10);
const DAY_S: u64 = 24 * 60 * 60;
/// A series gets new episodes; what was not there may have been added.
const FRESH_SERIES_S: u64 = 14 * DAY_S;
const FRESH_FILM_S: u64 = 180 * DAY_S;
const FRESH_UNKNOWN_S: u64 = 7 * DAY_S;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sort {
    Film,
    Series,
}

impl Sort {
    /// As the catalogue calls it.
    const fn name(self) -> &'static str {
        match self {
            Self::Film => "movie",
            Self::Series => "series",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct About {
    pub title: String,
    /// "1999", "2008–2013".
    pub years: String,
    pub description: String,
    pub genres: Vec<String>,
    /// "136 min".
    pub runtime: String,
    /// On IMDb, "8.7".
    pub rating: String,
    pub cast: Vec<String>,
    /// Addresses of pictures.
    pub poster: Option<String>,
    pub background: Option<String>,
    pub logo: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub episodes: Vec<EpisodeAbout>,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EpisodeAbout {
    pub season: u32,
    pub number: u32,
    pub title: String,
    pub description: String,
    pub picture: Option<String>,
}

#[derive(Serialize, Deserialize)]
struct Answer {
    /// Seconds since 1970.
    at: u64,
    /// None: the catalogue does not know it.
    about: Option<About>,
}

/// What is asked about.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    pub sort: Sort,
    pub title: String,
    pub year: Option<u32>,
}

impl Asked {
    fn key(&self) -> String {
        let year = self.year.map(|year| year.to_string()).unwrap_or_default();
        format!("{}/{}/{year}", self.sort.name(), comparable(&self.title))
    }
}

pub struct Abouts {
    file: PathBuf,
    answers: Mutex<BTreeMap<String, Answer>>,
    agent: ureq::Agent,
}

impl Abouts {
    pub fn open(file: PathBuf) -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(TIMEOUT))
            .build();
        Self {
            answers: Mutex::new(kept::read(&file).unwrap_or_default()),
            file,
            agent: agent.into(),
        }
    }

    /// What is known already.
    pub fn of(&self, asked: &Asked) -> Option<About> {
        self.lock().get(&asked.key())?.about.clone()
    }

    /// Asks the catalogue, unless it answered not long ago. Returns whether there
    /// is something new; an error when it cannot be reached. Blocking.
    pub fn ask(&self, asked: &Asked) -> Result<bool, ureq::Error> {
        let key = asked.key();
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |since| since.as_secs());
        let fresh = self.lock().get(&key).is_some_and(|answer| {
            let lasts = match (&answer.about, asked.sort) {
                (None, _) => FRESH_UNKNOWN_S,
                (_, Sort::Film) => FRESH_FILM_S,
                (_, Sort::Series) => FRESH_SERIES_S,
            };
            now.saturating_sub(answer.at) < lasts
        });
        if fresh {
            return Ok(false);
        }
        let about = self.look_up(asked)?;
        let mut answers = self.lock();
        // What was known is not forgotten because it is not found this time.
        let before = answers.remove(&key).and_then(|answer| answer.about);
        let about = about.or_else(|| before.clone());
        let new = about != before;
        answers.insert(key, Answer { at: now, about });
        // A failed write only costs asking again.
        let _ = kept::write(&self.file, &*answers);
        Ok(new)
    }

    fn look_up(&self, asked: &Asked) -> Result<Option<About>, ureq::Error> {
        let sort = asked.sort.name();
        let found = self.get(&format!(
            "{CATALOGUE}/catalog/{sort}/top/search={}.json",
            encoded(&asked.title)
        ))?;
        let Some(id) = best(&found["metas"], asked) else {
            return Ok(None);
        };
        let about = self.get(&format!("{CATALOGUE}/meta/{sort}/{id}.json"))?;
        Ok(read(&about["meta"]))
    }

    fn get(&self, url: &str) -> Result<Value, ureq::Error> {
        let answer = self.agent.get(url).call()?.body_mut().read_to_string()?;
        // Nonsense is an answer that knows nothing.
        Ok(serde_json::from_str(&answer).unwrap_or_default())
    }

    fn lock(&self) -> MutexGuard<'_, BTreeMap<String, Answer>> {
        self.answers.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// The id of the one that was meant: of that name and year, or else none. A
/// wrong poster is worse than no poster.
fn best(metas: &Value, asked: &Asked) -> Option<String> {
    let wanted = comparable(&asked.title);
    metas
        .as_array()?
        .iter()
        .enumerate()
        .filter_map(|(place, meta)| {
            let id = meta["id"].as_str().filter(|id| is_id(id))?;
            let same = comparable(meta["name"].as_str()?) == wanted;
            let years = meta["releaseInfo"].as_str().unwrap_or_default();
            let year: Option<u32> = years.get(..4).and_then(|year| year.parse().ok());
            // Lists differ by a year on when a film came out.
            let apart = match (asked.year, year) {
                (Some(asked), Some(year)) => asked.abs_diff(year),
                (Some(_), None) => 2,
                (None, _) => 0,
            };
            // Of that year and first in the answer: the same film under its name in another language.
            let meant = match asked.year {
                Some(_) => apart <= 1 && (same || place == 0),
                None => same,
            };
            meant.then(|| ((!same, apart, place), id.to_owned()))
        })
        .min()
        .map(|(_, id)| id)
}

/// It becomes a part of an address.
fn is_id(id: &str) -> bool {
    !id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric())
}

fn read(meta: &Value) -> Option<About> {
    let title = text(&meta["name"]);
    if title.is_empty() {
        return None;
    }
    Some(About {
        title,
        years: text(&meta["releaseInfo"]),
        description: text(&meta["description"]),
        genres: texts(&meta["genres"]),
        runtime: text(&meta["runtime"]),
        rating: text(&meta["imdbRating"]),
        cast: texts(&meta["cast"]),
        // Larger than the catalogue's own lists show it.
        poster: picture(&meta["poster"])
            .map(|url| url.replace("/poster/small/", "/poster/medium/")),
        background: picture(&meta["background"]),
        logo: picture(&meta["logo"]),
        episodes: meta["videos"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|video| {
                Some(EpisodeAbout {
                    season: number(&video["season"])?,
                    number: number(&video["episode"]).or_else(|| number(&video["number"]))?,
                    title: text(&video["name"]),
                    description: text(&video["overview"]),
                    picture: picture(&video["thumbnail"]),
                })
            })
            .collect(),
    })
}

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().trim().to_owned()
}

fn texts(value: &Value) -> Vec<String> {
    let all = value.as_array().into_iter().flatten();
    all.filter_map(Value::as_str).map(str::to_owned).collect()
}

fn picture(value: &Value) -> Option<String> {
    let url = value.as_str()?;
    url.starts_with("https://").then(|| url.to_owned())
}

fn number(value: &Value) -> Option<u32> {
    value.as_u64()?.try_into().ok()
}

fn encoded(text: &str) -> String {
    text.bytes()
        .map(|byte| match byte {
            b'a'..=b'z' | b'A'..=b'Z' | b'0'..=b'9' | b'-' | b'_' => char::from(byte).to_string(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn the_one_meant_is_of_that_name_and_year() {
        let metas = json!([
            { "id": "tt1", "name": "Dune: Part Two", "releaseInfo": "2024" },
            { "id": "tt2", "name": "Dune", "releaseInfo": "2021" },
            { "id": "tt3", "name": "Dune", "releaseInfo": "1984" },
            { "id": "../x", "name": "Dune", "releaseInfo": "1984" },
        ]);
        let id = |title: &str, year| {
            best(
                &metas,
                &Asked {
                    sort: Sort::Film,
                    title: title.to_owned(),
                    year,
                },
            )
        };
        assert_eq!(id("Dune", Some(1984)).as_deref(), Some("tt3"));
        assert_eq!(id("Dune", Some(2020)).as_deref(), Some("tt2"));
        assert_eq!(id("dune", None).as_deref(), Some("tt2"));
        assert_eq!(id("Dina Drugi Deo", Some(2024)).as_deref(), Some("tt1"));
        assert_eq!(id("My holiday", None), None);
        assert_eq!(id("My holiday", Some(1999)), None);
    }

    #[test]
    fn reads_what_the_catalogue_says() {
        let about = read(&json!({
            "name": "Breaking Bad", "releaseInfo": "2008–2013", "genres": ["Crime"],
            "poster": "https://images.metahub.space/poster/small/tt0903747/img",
            "logo": "javascript:no",
            "videos": [
                { "season": 1, "episode": 1, "name": "Pilot", "overview": "It begins." },
                { "name": "lost" }
            ]
        }))
        .unwrap();
        assert!(about.poster.unwrap().contains("/poster/medium/"));
        assert_eq!(about.logo, None);
        assert_eq!(about.episodes.len(), 1);
        assert_eq!(read(&json!(null)), None);
    }

    #[test]
    fn titles_are_made_safe_for_an_address() {
        assert_eq!(encoded("A/B ć"), "A%2FB%20%C4%87");
    }
}
