//! What a video is, told by its name and the folders it is in, as films and
//! series are usually named: `The.Matrix.1999.1080p.BluRay.x264.mkv`,
//! `Breaking Bad/Season 1/02 - Cat's in the Bag.mkv`. Anything that is not
//! clearly one of those is what the user said is in the folder; their own
//! recordings have folders of their own, and never come here.

use std::{
    path::Path,
    sync::LazyLock,
    time::{SystemTime, UNIX_EPOCH},
};

use regex::Regex;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Guess {
    Film {
        title: String,
        year: Option<u32>,
    },
    Episode {
        series: String,
        year: Option<u32>,
        season: u32,
        number: u32,
        /// What the file calls it, if anything.
        title: Option<String>,
    },
    Clip,
}

macro_rules! pattern {
    ($name:ident, $pattern:literal) => {
        static $name: LazyLock<Regex> =
            LazyLock::new(|| Regex::new($pattern).expect("a pattern written here is valid"));
    };
}

pattern!(
    S01E02,
    r"(?i)^(.*?)\bs(\d{1,2}) ?e(\d{1,3})(?:[ -]*e\d{1,3})*\b(.*)$"
);
pattern!(ONE_X_TWO, r"(?i)^(.*?)\b(\d{1,2})x(\d{2,3})\b(.*)$");
pattern!(
    SEASON_FOLDER,
    r"(?i)^(?:(.*?)[ -]*\b)?(?:season|series|sezona|s) ?(\d{1,2})\b"
);
pattern!(
    NUMBER,
    r"(?i)^(?:.*\b(?:episode|epizoda|ep|e) ?)?(\d{1,3})\b(.*)$"
);
pattern!(YEAR, r"\b(?:19|20)\d{2}\b");
pattern!(
    DAY,
    r"\b(?:19|20)\d{2}[ -]?(?:0[1-9]|1[0-2])[ -]?(?:0[1-9]|[12]\d|3[01])(?:\b|_)"
);
// What those who pass films on write after the name. Only of a copy of a film or a series.
pattern!(
    COPY,
    r"(?i)\b(?:blu-?ray|b[rd]rip|dvd(?:rip|scr)?|web-?(?:rip|dl)|web dl|hdtv|hdrip|remux|[xh] ?26[45]|hevc|xvid|divx)\b"
);
// Also written on what people film themselves.
pattern!(SIZE, r"(?i)\b(?:2160p|1080[pi]|720p|576p|480p|4k|uhd)\b");
pattern!(
    FILMS_FOLDER,
    r"(?i)^(?:movies?|films?|filmovi|kino|cinema)$"
);
// "Naruto - 05", "Naruto 05v2": only where the user says there are series.
pattern!(LAST_NUMBER, r"(?i)^(.*?)[ -]+(\d{1,3})(?: ?v\d)?$");
// What comes with a film and is not it.
pattern!(
    BESIDES,
    r"(?i)^(?:sample|extras?|featurettes?|trailers?|behind the scenes|deleted scenes|interviews?)$|[ -](?:sample|trailer|featurette)$"
);
pattern!(BRACKETS, r"\[[^\]]*\]|\{[^}]*\}");
pattern!(SPACES, r"\s+");

/// A film in a folder of films: whatever is not an episode is one. None for
/// what only comes with a film. `path` is within `root`, whose own name says nothing.
pub fn film_in(root: &Path, path: &Path) -> Option<Guess> {
    let (name, folders) = names(root, path);
    if besides(&name, &folders) {
        return None;
    }
    let as_called = || {
        let (title, year) = titled(&name);
        let title = if title.is_empty() {
            name.clone()
        } else {
            title
        };
        Guess::Film { title, year }
    };
    Some(
        episode(&name, &folders)
            .or_else(|| film(&name, &folders))
            .unwrap_or_else(as_called),
    )
}

/// An episode in a folder of series, also of one with no seasons: "Naruto/05.mkv"
/// is of the first. What has no number is a film, or a clip.
pub fn episode_in(root: &Path, path: &Path) -> Option<Guess> {
    let (name, folders) = names(root, path);
    if besides(&name, &folders) {
        return None;
    }
    let told = episode(&name, &folders)
        .or_else(|| numbered_only(&name, &folders))
        .or_else(|| film(&name, &folders));
    Some(told.unwrap_or(Guess::Clip))
}

/// A film or an episode, in a folder that has both. Only a number is an episode's
/// where it is first in the name and in a folder of its own: "Naruto/05.mkv" is
/// one, "Rocky 2.avi" is a film.
pub fn either_in(root: &Path, path: &Path) -> Option<Guess> {
    let (name, folders) = names(root, path);
    let sure = episode(&name, &folders).or_else(|| film(&name, &folders));
    if sure.is_none() && !folders.is_empty() && NUMBER.is_match(&name) {
        return episode_in(root, path);
    }
    film_in(root, path)
}

/// The file's name, and those of the folders it is in, the nearest first.
fn names(root: &Path, path: &Path) -> (String, Vec<String>) {
    let within = path.strip_prefix(root).unwrap_or(path);
    let name = plain(&within.file_stem().unwrap_or_default().to_string_lossy());
    let folders = within
        .parent()
        .into_iter()
        .flat_map(Path::components)
        .map(|part| plain(&part.as_os_str().to_string_lossy()))
        .rev()
        .collect();
    (name, folders)
}

fn besides(name: &str, folders: &[String]) -> bool {
    BESIDES.is_match(name)
        || folders
            .first()
            .is_some_and(|folder| BESIDES.is_match(folder))
}

fn numbered_only(name: &str, folders: &[String]) -> Option<Guess> {
    if DAY.is_match(name) {
        return None;
    }
    let (before, number, after) = if let Some(found) = NUMBER.captures(name) {
        (String::new(), found[1].to_owned(), found[2].to_owned())
    } else {
        let found = LAST_NUMBER.captures(name)?;
        (found[1].to_owned(), found[2].to_owned(), String::new())
    };
    let (series, year) = titled(folders.first().unwrap_or(&before));
    (!series.is_empty()).then(|| Guess::Episode {
        series,
        year,
        season: 1,
        number: number.parse().unwrap_or_default(),
        title: Some(titled(&after).0).filter(|title| !title.is_empty()),
    })
}

fn episode(name: &str, folders: &[String]) -> Option<Guess> {
    let season_of = |folder: &String| {
        let found = SEASON_FOLDER.captures(folder)?;
        let series = found.get(1).map_or("", |series| series.as_str());
        Some((series.to_owned(), found[2].parse::<u32>().ok()?))
    };
    let season = folders.first().and_then(season_of);
    // Of the series: what the season's folder is called before it, else the folder it is in.
    let by_folder = || -> Option<String> {
        match &season {
            Some((series, _)) if !tidy(series).is_empty() => Some(series.clone()),
            Some(_) => folders.get(1).cloned(),
            None => folders.first().cloned(),
        }
    };

    let numbered = S01E02
        .captures(name)
        .or_else(|| ONE_X_TWO.captures(name))
        .map(|found| {
            let number = |at: usize| found[at].parse::<u32>().unwrap_or_default();
            (
                found[1].to_owned(),
                number(2),
                number(3),
                found[4].to_owned(),
            )
        });
    let (before, season, number, after) = match (numbered, &season) {
        (Some(numbered), _) => numbered,
        (None, Some((_, season))) => {
            let found = NUMBER.captures(name)?;
            (
                String::new(),
                *season,
                found[1].parse().ok()?,
                found[2].to_owned(),
            )
        }
        _ => return None,
    };
    let series = if tidy(&before).is_empty() {
        by_folder()?
    } else {
        before
    };
    let (series, year) = titled(&series);
    (!series.is_empty()).then(|| Guess::Episode {
        series,
        year,
        season,
        number,
        title: Some(titled(&after).0).filter(|title| !title.is_empty()),
    })
}

fn film(name: &str, folders: &[String]) -> Option<Guess> {
    if DAY.is_match(name) {
        return None;
    }
    let named = |name: &str| {
        let (title, year) = titled(name);
        (!title.is_empty() && (year.is_some() || COPY.is_match(name)))
            .then_some(Guess::Film { title, year })
    };
    // `The Matrix (1999)/matrix.mkv`: the folder says it better.
    if let Some(film) = named(name).or_else(|| folders.first().and_then(|folder| named(folder))) {
        return Some(film);
    }
    let among_films = folders.iter().any(|folder| FILMS_FOLDER.is_match(folder));
    let title = titled(name).0;
    (among_films && title.chars().any(char::is_alphabetic))
        .then_some(Guess::Film { title, year: None })
}

/// The title, without what is written after it, and the year, if it says one.
fn titled(name: &str) -> (String, Option<u32>) {
    let end = [COPY.find(name), SIZE.find(name)]
        .iter()
        .flatten()
        .map(|found| found.start())
        .min()
        .unwrap_or(name.len());
    let name = &name[..end];
    // The last one that can be: "2001 A Space Odyssey 1968", "Blade Runner 2049 2017". One that
    // the name begins with is the name ("1917").
    let year = YEAR
        .find_iter(name)
        .filter(|found| !tidy(&name[..found.start()]).is_empty())
        .filter_map(|found| Some((found.start(), found.as_str().parse::<u32>().ok()?)))
        .filter(|&(_, year)| year <= this_year() + 1)
        .last();
    match year {
        Some((at, year)) => (tidy(&name[..at]), Some(year)),
        None => (tidy(name), None),
    }
}

/// With spaces where dots and underscores stand for them, and without what is in square brackets.
fn plain(name: &str) -> String {
    let name = BRACKETS.replace_all(name, " ");
    let name = name.trim();
    let name = if name.contains(' ') && !name.contains('_') {
        name.to_owned()
    } else {
        name.replace(['.', '_'], " ")
    };
    SPACES.replace_all(&name, " ").into_owned()
}

fn tidy(name: &str) -> String {
    name.trim_matches(|c: char| c.is_whitespace() || "-–.,_([{".contains(c))
        .to_owned()
}

fn this_year() -> u32 {
    const YEAR_S: u64 = 31_556_952;
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(1970, |since| 1970 + (since.as_secs() / YEAR_S) as u32)
}

/// A title to compare by: "Spider-Man: No Way Home" is "spider man no way home".
pub fn comparable(title: &str) -> String {
    let words: String = title
        .replace('&', " and ")
        .replace(['\'', '’'], "")
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect();
    let words = words.to_lowercase();
    let words: Vec<_> = words.split_whitespace().collect();
    words.strip_prefix(&["the"]).unwrap_or(&words).join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn of(path: &str) -> Guess {
        let guess = film_in(Path::new("root"), &Path::new("root").join(path));
        guess.expect("not something beside a film")
    }

    fn of_series(path: &str) -> Guess {
        let guess = episode_in(Path::new("root"), &Path::new("root").join(path));
        guess.expect("not something beside a series")
    }

    fn film(title: &str, year: impl Into<Option<u32>>) -> Guess {
        Guess::Film {
            title: title.to_owned(),
            year: year.into(),
        }
    }

    fn episode(series: &str, season: u32, number: u32, title: Option<&str>) -> Guess {
        Guess::Episode {
            series: series.to_owned(),
            year: None,
            season,
            number,
            title: title.map(str::to_owned),
        }
    }

    #[test]
    fn films_by_their_names() {
        for (path, expected) in [
            (
                "The.Matrix.1999.1080p.BluRay.x264-GROUP.mkv",
                film("The Matrix", 1999),
            ),
            ("The Matrix (1999).mkv", film("The Matrix", 1999)),
            ("The Matrix (1999)/matrix.mkv", film("The Matrix", 1999)),
            (
                "[YTS] Blade.Runner.2049.2017.2160p.mkv",
                film("Blade Runner 2049", 2017),
            ),
            (
                "2001 A Space Odyssey 1968.avi",
                film("2001 A Space Odyssey", 1968),
            ),
            ("1917.2019.720p.WEB-DL.mp4", film("1917", 2019)),
            ("Inception.BRRip.XviD.avi", film("Inception", None)),
            (
                "Filmovi/Maratonci trce pocasni krug.avi",
                film("Maratonci trce pocasni krug", None),
            ),
            ("Dr. Strangelove (1964).mkv", film("Dr. Strangelove", 1964)),
        ] {
            assert_eq!(of(path), expected, "{path}");
        }
    }

    #[test]
    fn episodes_by_their_names_and_folders() {
        for (path, expected) in [
            (
                "Breaking.Bad.S01E02.Cats.in.the.Bag.720p.BluRay.mkv",
                episode("Breaking Bad", 1, 2, Some("Cats in the Bag")),
            ),
            (
                "Breaking Bad/Season 1/S01E02.mkv",
                episode("Breaking Bad", 1, 2, None),
            ),
            (
                "Breaking Bad/Season 01/02 - Cat's in the Bag.mkv",
                episode("Breaking Bad", 1, 2, Some("Cat's in the Bag")),
            ),
            (
                "Breaking.Bad.S03.1080p/Episode 5.mkv",
                episode("Breaking Bad", 3, 5, None),
            ),
            ("Friends 2x13.avi", episode("Friends", 2, 13, None)),
            (
                "Lud zbunjen normalan/Sezona 2/Epizoda 14.avi",
                episode("Lud zbunjen normalan", 2, 14, None),
            ),
            (
                "The.Office.US.S02E01E02.mkv",
                episode("The Office US", 2, 1, None),
            ),
        ] {
            assert_eq!(of(path), expected, "{path}");
        }
        let Guess::Episode { series, year, .. } = of("Doctor Who (2005)/Season 1/01 Rose.mkv")
        else {
            panic!("not an episode");
        };
        assert_eq!((series.as_str(), year), ("Doctor Who", Some(2005)));
    }

    #[test]
    fn a_folder_of_series_needs_no_seasons() {
        for (path, expected) in [
            ("Naruto/05.mkv", episode("Naruto", 1, 5, None)),
            (
                "Planet Earth (2006)/03 Fresh Water.mkv",
                Guess::Episode {
                    series: "Planet Earth".to_owned(),
                    year: Some(2006),
                    season: 1,
                    number: 3,
                    title: Some("Fresh Water".to_owned()),
                },
            ),
            ("[Sub] Bleach - 12v2.mkv", episode("Bleach", 1, 12, None)),
            ("Dark S02E03.mkv", episode("Dark", 2, 3, None)),
            ("Dark/on the set.mkv", Guess::Clip),
        ] {
            assert_eq!(of_series(path), expected, "{path}");
        }
    }

    #[test]
    fn films_and_series_in_one_folder() {
        for (path, expected) in [
            ("Naruto/05.mkv", episode("Naruto", 1, 5, None)),
            ("Dark S02E03.mkv", episode("Dark", 2, 3, None)),
            ("Rocky 2.avi", film("Rocky 2", None)),
            ("Drama/12 Angry Men (1957).mkv", film("12 Angry Men", 1957)),
            ("Klopka/Klopka.avi", film("Klopka", None)),
        ] {
            let guess = either_in(Path::new("root"), &Path::new("root").join(path));
            assert_eq!(guess, Some(expected), "{path}");
        }
    }

    #[test]
    fn everything_in_a_folder_of_films_is_one_but_what_comes_with_it() {
        assert_eq!(of("Klopka.avi"), film("Klopka", None));
        assert_eq!(of("20261113_074619.mp4"), film("20261113 074619", None));
        for path in [
            "Heat (1995)/Sample/heat.mkv",
            "Heat (1995)/heat-sample.mkv",
            "Heat (1995)/Featurettes/On set.mkv",
        ] {
            assert_eq!(film_in(Path::new(""), Path::new(path)), None, "{path}");
        }
    }

    #[test]
    fn titles_compare_by_their_words() {
        assert_eq!(
            comparable("The Lord of the Rings: The Two Towers"),
            "lord of the rings the two towers"
        );
        assert_eq!(
            comparable("Cat's in the Bag..."),
            comparable("Cats in the Bag")
        );
    }
}
