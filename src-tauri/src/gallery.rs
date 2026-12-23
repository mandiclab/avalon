//! Art for a game that others made, from SteamGridDB (Change artwork). Its
//! door opens with a key that everyone gets for free on its site; the user's
//! own is kept in a file beside the settings, on this computer only: not in a
//! backup, and never in the log.

use std::{
    fs, io,
    path::PathBuf,
    sync::{Mutex, PoisonError},
    time::Duration,
};

use avalon_core::GameId;
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use tauri::State;

use crate::{
    AppState,
    artwork::Kind,
    commands::{CommandError, CommandResult},
};

const API: &str = "https://www.steamgriddb.com/api/v2";
/// Where its pictures are; nothing is fetched from anywhere else.
const PICTURES: &str = ".steamgriddb.com/";
const WAIT: Duration = Duration::from_secs(20);
/// A picture larger than this is not one for a cover.
const MOST_BYTES: u64 = 40 * 1024 * 1024;

const WRONG_KEY: &str = "SteamGridDB does not know this key";
const NOT_THERE: &str = "SteamGridDB cannot be reached. Check the connection";
const TOO_OFTEN: &str = "SteamGridDB has been asked too much. Try again in a little while";

pub struct Gallery {
    file: PathBuf,
    key: Mutex<Option<String>>,
    agent: ureq::Agent,
}

/// A picture to choose from.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Picture {
    url: String,
    /// The same one, small.
    thumb: String,
    width: u32,
    height: u32,
}

/// Some of the pictures there are.
#[derive(Debug, Default, Serialize)]
pub struct Page {
    pictures: Vec<Picture>,
    /// There are more after these.
    more: bool,
}

/// How its API answers.
#[derive(Deserialize)]
struct Answer {
    #[serde(default)]
    page: u32,
    #[serde(default)]
    limit: u32,
    #[serde(default)]
    total: u32,
    #[serde(default)]
    data: Vec<Picture>,
}

impl From<Answer> for Page {
    fn from(answer: Answer) -> Self {
        Self {
            more: !answer.data.is_empty() && (answer.page + 1) * answer.limit < answer.total,
            pictures: answer.data,
        }
    }
}

impl Gallery {
    pub fn new(file: PathBuf) -> Self {
        let key = fs::read_to_string(&file)
            .ok()
            .map(|key| key.trim().to_owned())
            .filter(|key| !key.is_empty());
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(WAIT))
            .user_agent("avalon")
            .build();
        Self {
            file,
            key: Mutex::new(key),
            agent: agent.into(),
        }
    }

    fn key(&self) -> Option<String> {
        self.key
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// Asks its API with `key`; none where it has nothing.
    fn ask<T: DeserializeOwned>(&self, path: &str, key: &str) -> Result<Option<T>, &'static str> {
        let answer = self
            .agent
            .get(format!("{API}/{path}"))
            .header("Authorization", format!("Bearer {key}"))
            .call();
        match answer {
            Ok(answer) => answer
                .into_body()
                .read_to_vec()
                .ok()
                .and_then(|text| serde_json::from_slice(&text).ok())
                .map(Some)
                .ok_or(NOT_THERE),
            Err(ureq::Error::StatusCode(404)) => Ok(None),
            Err(ureq::Error::StatusCode(401 | 403)) => Err(WRONG_KEY),
            Err(ureq::Error::StatusCode(429)) => Err(TOO_OFTEN),
            Err(_) => Err(NOT_THERE),
        }
    }

    fn keep(&self, key: Option<&str>) -> io::Result<()> {
        match key {
            Some(key) => {
                if let Some(folder) = self.file.parent() {
                    fs::create_dir_all(folder)?;
                }
                fs::write(&self.file, key)?;
            }
            None => match fs::remove_file(&self.file) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
                _ => {}
            },
        }
        *self.key.lock().unwrap_or_else(PoisonError::into_inner) = key.map(str::to_owned);
        Ok(())
    }
}

/// The pictures of a kind for a Steam game, as its API is asked for them: only
/// such as avalon shows (still, in the shape the art has).
fn query(kind: Kind, app_id: &str, page: u32) -> String {
    let (what, sizes) = match kind {
        Kind::Cover => ("grids", "&dimensions=600x900,342x482,660x930"),
        Kind::Hero => ("heroes", ""),
        Kind::Logo => ("logos", ""),
    };
    // Its logos are never JPEGs, and it refuses to be asked for such.
    let mimes = match kind {
        Kind::Logo => "image/png,image/webp",
        _ => "image/png,image/jpeg,image/webp",
    };
    format!("{what}/steam/{app_id}?types=static&nsfw=false&mimes={mimes}{sizes}&page={page}")
}

/// Whether there is a key.
#[tauri::command]
pub fn gallery_ready(gallery: State<'_, Gallery>) -> bool {
    gallery.key().is_some()
}

/// Tries a key and keeps it if it opens the door; an empty one forgets it.
#[tauri::command(async)]
pub fn gallery_key(gallery: State<'_, Gallery>, key: String) -> CommandResult<()> {
    let key = key.trim();
    let kept = if key.is_empty() {
        gallery.keep(None)
    } else {
        if !key.chars().all(|c| c.is_ascii_alphanumeric()) {
            return Err(WRONG_KEY.to_owned().into());
        }
        gallery
            .ask::<serde::de::IgnoredAny>("games/steam/730", key)
            .map_err(str::to_owned)?;
        gallery.keep(Some(key))
    };
    kept.map_err(|e| CommandError::from(format!("could not keep the key: {e}")))
}

/// The pictures there are for a game's cover, background or logo.
#[tauri::command(async)]
pub fn gallery_pictures(
    gallery: State<'_, Gallery>,
    id: GameId,
    kind: Kind,
    page: u32,
) -> CommandResult<Page> {
    let Some(key) = gallery.key() else {
        return Ok(Page::default());
    };
    // Other sources' games it does not know by their ids.
    if id.source() != "steam" {
        return Ok(Page::default());
    }
    let answer = gallery
        .ask::<Answer>(&query(kind, id.key(), page), &key)
        .map_err(str::to_owned)?;
    Ok(answer.map(Page::from).unwrap_or_default())
}

/// Makes one of its pictures the game's art.
#[tauri::command(async)]
pub fn gallery_take(
    state: State<'_, AppState>,
    gallery: State<'_, Gallery>,
    id: GameId,
    kind: Kind,
    url: String,
) -> CommandResult<()> {
    let extension = picture_of(&url).ok_or_else(|| "this is not a picture".to_owned())?;
    let bytes = gallery
        .agent
        .get(&url)
        .call()
        .and_then(|answer| {
            answer
                .into_body()
                .into_with_config()
                .limit(MOST_BYTES)
                .read_to_vec()
        })
        .map_err(|_| NOT_THERE.to_owned())?;
    state
        .art
        .put(&id, kind, extension, &bytes)
        .map_err(|e| CommandError::from(format!("could not keep the picture: {e}")))
}

/// The kind of file one of its pictures is; none if it is not one of its.
fn picture_of(url: &str) -> Option<&str> {
    let rest = url.strip_prefix("https://")?;
    let host = &rest[..=rest.find('/')?];
    let (_, extension) = rest.rsplit_once('.')?;
    (host.ends_with(PICTURES) && ["png", "jpg", "jpeg", "webp"].contains(&extension))
        .then_some(extension)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_page_of_pictures() {
        let text = r#"{"success":true,"page":0,"total":3,"limit":2,"data":[
            {"id":1,"score":0,"style":"alternate","width":600,"height":900,"nsfw":false,"mime":"image/png",
             "url":"https://cdn2.steamgriddb.com/grid/a.png","thumb":"https://cdn2.steamgriddb.com/thumb/a.jpg","author":{"name":"x"}},
            {"id":2,"width":600,"height":900,"url":"https://cdn2.steamgriddb.com/grid/b.png","thumb":"https://cdn2.steamgriddb.com/thumb/b.jpg"}]}"#;
        let page = Page::from(serde_json::from_str::<Answer>(text).unwrap());
        assert_eq!(page.pictures.len(), 2);
        assert_eq!(page.pictures[0].height, 900);
        assert!(page.more);
        let last = r#"{"success":true,"page":1,"total":3,"limit":2,"data":[]}"#;
        assert!(!Page::from(serde_json::from_str::<Answer>(last).unwrap()).more);
    }

    #[test]
    fn takes_only_its_own_pictures() {
        assert_eq!(
            picture_of("https://cdn2.steamgriddb.com/grid/a.png"),
            Some("png")
        );
        assert_eq!(picture_of("https://cdn2.steamgriddb.com/grid/a.exe"), None);
        assert_eq!(picture_of("http://cdn2.steamgriddb.com/grid/a.png"), None);
        assert_eq!(
            picture_of("https://example.org/x.steamgriddb.com/a.png"),
            None
        );
        assert_eq!(
            picture_of("https://steamgriddb.com.example.org/a.png"),
            None
        );
    }

    #[test]
    fn a_key_is_kept_until_it_is_forgotten() {
        let file = std::env::temp_dir().join(format!("avalon-gallery-{}", std::process::id()));
        let gallery = Gallery::new(file.clone());
        assert_eq!(gallery.key(), None);
        gallery.keep(Some("abc123")).unwrap();
        assert_eq!(Gallery::new(file.clone()).key().as_deref(), Some("abc123"));
        gallery.keep(None).unwrap();
        gallery.keep(None).unwrap();
        assert_eq!(Gallery::new(file).key(), None);
    }
}
