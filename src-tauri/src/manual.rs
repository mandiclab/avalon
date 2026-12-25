//! Games' manuals, to leaf through in avalon. The user's own (a PDF, or a
//! picture of each page) comes first: avalon keeps a copy in its data folder,
//! `manuals/<game>/`. Otherwise it is the one the game's source has, downloaded
//! when it is first opened and kept in the cache folder.

use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};

use avalon_core::{GameId, Image};
use serde::Serialize;
use tauri::{State, ipc::Channel};

use crate::{
    AppState,
    artwork::folder_name,
    commands::{CommandError, CommandResult},
    remote_images::cache_file_name,
};

const PICTURES: [&str; 4] = ["png", "jpg", "jpeg", "webp"];
const ALL_KINDS: [&str; 5] = ["pdf", "png", "jpg", "jpeg", "webp"];

const ANSWER_TIMEOUT: Duration = Duration::from_secs(15);
/// No manual is bigger; more is not read.
const MAX_BYTES: u64 = 512 * 1024 * 1024;

pub struct Manuals {
    /// The user's own, a folder each.
    own: PathBuf,
    /// The sources', a file each.
    downloaded: PathBuf,
    agent: ureq::Agent,
}

/// What is known of a game's manual before it is opened.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Manual {
    /// The user's own, not the source's.
    own: bool,
}

impl Manuals {
    pub fn new(own: PathBuf, downloaded: PathBuf) -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_connect(Some(ANSWER_TIMEOUT))
            .timeout_recv_response(Some(ANSWER_TIMEOUT))
            .timeout_per_read(Some(ANSWER_TIMEOUT))
            .build();
        Self {
            own,
            downloaded,
            agent: agent.into(),
        }
    }

    /// Where the files are that the interface reads.
    pub fn dirs(&self) -> [&Path; 2] {
        [&self.own, &self.downloaded]
    }

    /// The files of the user's own manual, in order; empty if they gave none.
    fn own(&self, id: &GameId) -> Vec<PathBuf> {
        let Ok(entries) = fs::read_dir(self.own.join(folder_name(id))) else {
            return Vec::new();
        };
        let mut files: Vec<_> = entries
            .filter_map(|entry| entry.ok())
            .map(|entry| entry.path())
            .collect();
        files.sort();
        files
    }

    /// Makes copies of `files` the game's manual, in place of the one before.
    fn set(&self, id: &GameId, files: &[PathBuf]) -> io::Result<()> {
        let folder = self.own.join(folder_name(id));
        let coming = folder.with_extension("new");
        remove(&coming)?;
        fs::create_dir_all(&coming)?;
        for (index, file) in files.iter().enumerate() {
            let name = format!("{index:04}.{}", extension(file));
            fs::copy(file, coming.join(name))?;
        }
        remove(&folder)?;
        fs::rename(coming, folder)
    }

    /// The file at `url`, downloaded unless it was before. `progress` hears how
    /// much of it has come, from 0 to 1.
    fn download(&self, url: &str, progress: impl Fn(f64)) -> Result<PathBuf, String> {
        let file = self.downloaded.join(cache_file_name(url));
        if file.exists() {
            return Ok(file);
        }
        let failed = |error: &dyn std::fmt::Display| format!("could not get the manual: {error}");
        let answer = self.agent.get(url).call().map_err(|e| failed(&e))?;
        let mut body = answer.into_body();
        let size = body.content_length();
        let mut from = body.as_reader().take(MAX_BYTES);

        // Written aside first, so half a manual is never opened.
        let part = file.with_extension(format!("{}.tmp", std::process::id()));
        let mut write = || -> io::Result<()> {
            fs::create_dir_all(&self.downloaded)?;
            let mut to = fs::File::create(&part)?;
            let mut piece = vec![0; 256 * 1024];
            let mut done = 0;
            loop {
                let read = from.read(&mut piece)?;
                if read == 0 {
                    break;
                }
                to.write_all(&piece[..read])?;
                done += read as u64;
                if let Some(size) = size.filter(|&size| size > 0) {
                    progress(done as f64 / size as f64);
                }
            }
            drop(to);
            fs::rename(&part, &file)
        };
        if let Err(error) = write() {
            let _ = fs::remove_file(&part);
            return Err(failed(&error));
        }
        Ok(file)
    }
}

fn remove(folder: &Path) -> io::Result<()> {
    match fs::remove_dir_all(folder) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

fn extension(file: &Path) -> String {
    file.extension()
        .and_then(|extension| extension.to_str())
        .unwrap_or_default()
        .to_lowercase()
}

/// What of the picked files makes a manual: one PDF, or every picture in the
/// order of their names ("page 2" before "page 10").
fn pages(mut picked: Vec<PathBuf>) -> Vec<PathBuf> {
    if let Some(pdf) = picked.iter().position(|file| extension(file) == "pdf") {
        return vec![picked.swap_remove(pdf)];
    }
    picked.retain(|file| PICTURES.contains(&extension(file).as_str()));
    picked.sort_by_cached_key(|file| {
        let name = file.file_name().unwrap_or_default().to_string_lossy();
        in_counting_order(&name.to_lowercase())
    });
    picked
}

/// A name to sort by: its numbers are written equally long.
fn in_counting_order(name: &str) -> String {
    let mut out = String::new();
    let mut number = String::new();
    for c in name.chars().chain(['\0']) {
        if c.is_ascii_digit() {
            number.push(c);
            continue;
        }
        if !number.is_empty() {
            out.push_str(&format!("{number:0>12}"));
            number.clear();
        }
        out.push(c);
    }
    out
}

/// The game's manual, if there is one; `ids` are the game and the ones merged
/// into it. May take as long as the network does.
#[tauri::command(async)]
pub fn manual(
    state: State<'_, AppState>,
    manuals: State<'_, Manuals>,
    ids: Vec<GameId>,
) -> Option<Manual> {
    find(&state, &manuals, &ids)
}

pub fn find(state: &AppState, manuals: &Manuals, ids: &[GameId]) -> Option<Manual> {
    if ids.iter().any(|id| !manuals.own(id).is_empty()) {
        return Some(Manual { own: true });
    }
    address(state, ids).map(|_| Manual { own: false })
}

/// The manual's files on this computer, to read: one PDF, or a picture a page.
/// The source's is downloaded first if need be.
#[tauri::command(async)]
pub fn manual_files(
    state: State<'_, AppState>,
    manuals: State<'_, Manuals>,
    ids: Vec<GameId>,
    progress: Channel<f64>,
) -> CommandResult<Vec<Image>> {
    let files = files(&state, &manuals, &ids, |done| {
        let _ = progress.send(done);
    })?;
    Ok(files.into_iter().map(Image::File).collect())
}

pub fn files(
    state: &AppState,
    manuals: &Manuals,
    ids: &[GameId],
    progress: impl Fn(f64),
) -> CommandResult<Vec<PathBuf>> {
    let own = ids.iter().map(|id| manuals.own(id)).find(|f| !f.is_empty());
    if let Some(files) = own {
        return Ok(files);
    }
    let url = address(state, ids)
        .ok_or_else(|| CommandError::from("this game has no manual".to_owned()))?;
    Ok(vec![manuals.download(&url, progress)?])
}

/// Lets the user pick a PDF or pictures and makes them the game's manual.
/// False if they cancel.
#[tauri::command(async)]
pub fn manual_choose(
    manuals: State<'_, Manuals>,
    id: GameId,
    title: String,
    files: String,
) -> CommandResult<bool> {
    let picked = rfd::FileDialog::new()
        .set_title(title)
        .add_filter(files, &ALL_KINDS)
        .pick_files()
        .map(pages)
        .unwrap_or_default();
    if picked.is_empty() {
        return Ok(false);
    }
    manuals
        .set(&id, &picked)
        .map_err(|e| CommandError::from(format!("could not copy the manual: {e}")))?;
    Ok(true)
}

/// Removes the user's own manual of the game (avalon's copy of it).
#[tauri::command(async)]
pub fn manual_remove(manuals: State<'_, Manuals>, ids: Vec<GameId>) -> CommandResult<()> {
    for id in &ids {
        remove(&manuals.own.join(folder_name(id)))
            .map_err(|e| CommandError::from(format!("could not remove the manual: {e}")))?;
    }
    Ok(())
}

fn address(state: &AppState, ids: &[GameId]) -> Option<String> {
    ids.iter()
        .find_map(|id| state.catalog.manual(id).ok().flatten())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pictures_go_in_the_order_of_their_numbers() {
        let picked = ["p10.jpg", "p2.JPG", "notes.txt", "p1.jpg"];
        let names: Vec<_> = pages(picked.map(PathBuf::from).into())
            .iter()
            .map(|file| file.display().to_string())
            .collect();
        assert_eq!(names, ["p1.jpg", "p2.JPG", "p10.jpg"]);
        assert_eq!(
            pages(vec!["a.png".into(), "b.pdf".into()]),
            [PathBuf::from("b.pdf")]
        );
    }

    #[test]
    fn a_new_manual_takes_the_place_of_the_last() {
        let root = std::env::temp_dir().join(format!("avalon-manual-{}", std::process::id()));
        fs::create_dir_all(&root).unwrap();
        let files = ["1.png", "2.png", "m.pdf"].map(|name| root.join(name));
        for file in &files {
            fs::write(file, "page").unwrap();
        }
        let manuals = Manuals::new(root.join("own"), root.join("cache"));
        let id = GameId::new("steam", "10");

        assert!(manuals.own(&id).is_empty());
        manuals.set(&id, &files[..2]).unwrap();
        assert_eq!(manuals.own(&id).len(), 2);
        manuals.set(&id, &files[2..]).unwrap();
        assert_eq!(manuals.own(&id).len(), 1);

        fs::remove_dir_all(root).unwrap();
    }
}
