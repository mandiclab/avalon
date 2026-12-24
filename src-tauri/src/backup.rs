//! A backup: what the user has made of avalon in one file (a zip), for a new
//! computer: the shelves and the home row, the art and manuals of their own,
//! the play journal, the folders of Media and what was watched, and the
//! settings. Not in it: anything that is only this computer's (the screen,
//! what was downloaded), what was signed in to in the browser, the addons, which
//! are programs, and the songs of Game Music, which are the user's own files.
//!
//! One that is put back is first laid out beside what there is (`staged`).
//! Only once the whole of it is there and the user says so does avalon start
//! again, and before anything is read the two change places (`take_over`).
//! What there was is kept beside it, in `before-restore`.

use std::{
    fs::{self, File},
    io,
    path::{Component, Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use avalon_core::Library;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};
use zip::{CompressionMethod, ZipArchive, ZipWriter, write::SimpleFileOptions};

use crate::{
    commands::{CommandError, CommandResult},
    desktop, log,
};

const FORMAT: u32 = 1;
/// Says what the file is.
const LABEL: &str = "avalon.json";
/// What the interface keeps for itself: the settings, the browser's sites...
const INTERFACE: &str = "interface.json";
/// In avalon's data folder: files and folders that are the user's own.
const OWN: [&str; 6] = [
    "library.json",
    "journal.json",
    "feed.json",
    "artwork",
    "manuals",
    "media",
];
const STAGED: &str = "restoring";
/// In there once the user has said so.
const AGREED: &str = "agreed";
const BEFORE: &str = "before-restore";
/// No backup is larger; one that says it is was not made by avalon.
const MOST_BYTES: u64 = 16 * 1024 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
struct Label {
    backup: u32,
    avalon: String,
}

/// Saves everything into `file`; `interface` is what the interface keeps.
fn save(data: &Path, interface: &str, file: &Path) -> io::Result<()> {
    // Under another name until it is whole.
    let coming = file.with_extension("part");
    let mut zip = ZipWriter::new(File::create(&coming)?);
    let label = Label {
        backup: FORMAT,
        avalon: env!("CARGO_PKG_VERSION").to_owned(),
    };
    for (name, text) in [
        (LABEL, serde_json::to_string(&label)?.as_str()),
        (INTERFACE, interface),
    ] {
        zip.start_file(name, SimpleFileOptions::default())?;
        io::copy(&mut text.as_bytes(), &mut zip)?;
    }
    for name in OWN {
        put(&mut zip, &data.join(name), name)?;
    }
    zip.finish()?.sync_all()?;
    fs::rename(coming, file)
}

/// Puts a file in, or a folder with all that is in it; nothing if there is none.
fn put(zip: &mut ZipWriter<File>, path: &Path, name: &str) -> io::Result<()> {
    let about = match fs::metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        about => about?,
    };
    if about.is_dir() {
        for entry in fs::read_dir(path)? {
            let entry = entry?;
            let inner = format!("{name}/{}", entry.file_name().to_string_lossy());
            put(zip, &entry.path(), &inner)?;
        }
        return Ok(());
    }
    // Pictures and PDFs are packed as they are: once more would only take time.
    let packed = if name.ends_with(".json") {
        CompressionMethod::Deflated
    } else {
        CompressionMethod::Stored
    };
    let options = SimpleFileOptions::default()
        .compression_method(packed)
        .large_file(about.len() > u32::MAX.into());
    zip.start_file(name, options)?;
    io::copy(&mut File::open(path)?, zip)?;
    Ok(())
}

/// Lays the backup in `file` out beside what there is, whole and looked through.
fn stage(data: &Path, file: &Path) -> Result<(), String> {
    let staged = data.join(STAGED);
    clear(&staged).map_err(|e| e.to_string())?;
    let laid = lay_out(&staged, file);
    if laid.is_err() {
        let _ = clear(&staged);
    }
    laid
}

fn lay_out(staged: &Path, file: &Path) -> Result<(), String> {
    const NOT_ONE: &str = "this file is not a backup of avalon's";
    let mut zip = File::open(file)
        .map_err(|e| e.to_string())
        .and_then(|file| ZipArchive::new(file).map_err(|_| NOT_ONE.to_owned()))?;
    let label: Label = zip
        .by_name(LABEL)
        .ok()
        .and_then(|label| serde_json::from_reader(label).ok())
        .ok_or(NOT_ONE)?;
    if label.backup > FORMAT {
        return Err(format!(
            "this backup was made by a newer avalon ({})",
            label.avalon
        ));
    }
    let mut bytes = 0;
    for at in 0..zip.len() {
        let mut entry = zip.by_index(at).map_err(|e| e.to_string())?;
        let Some(name) = entry.enclosed_name().filter(|name| belongs(name)) else {
            continue;
        };
        bytes += entry.size();
        if bytes > MOST_BYTES {
            return Err(NOT_ONE.into());
        }
        let to = staged.join(name);
        let written = fs::create_dir_all(to.parent().unwrap_or(staged))
            .and_then(|()| File::create(&to))
            // Never more than it says it is.
            .and_then(|mut to| io::copy(&mut io::Read::take(&mut entry, MOST_BYTES), &mut to));
        written.map_err(|e| e.to_string())?;
    }
    // The heart of it is read once before anything is given up for it.
    Library::load(staged.join("library.json")).map_err(|e| e.to_string())?;
    Ok(())
}

/// Only what a backup holds is ever written, and only where it belongs.
fn belongs(name: &Path) -> bool {
    let mut parts = name.components();
    let first = match parts.next() {
        Some(Component::Normal(first)) => first.to_str().unwrap_or(""),
        _ => return false,
    };
    (OWN.contains(&first) || first == INTERFACE)
        && parts.all(|part| matches!(part, Component::Normal(_)))
}

/// At avalon's start, before anything is read: a backup the user has agreed to
/// takes the place of what there was. Returns what the interface kept.
pub fn take_over(data: &Path) -> Option<String> {
    let staged = data.join(STAGED);
    if !staged.exists() {
        return None;
    }
    let taken = if staged.join(AGREED).exists() {
        change_places(data, &staged)
    } else {
        Ok(None)
    };
    let _ = clear(&staged);
    taken.unwrap_or_else(|error| {
        log::note("backup", format!("could not be put back: {error}"));
        None
    })
}

fn change_places(data: &Path, staged: &Path) -> io::Result<Option<String>> {
    let interface = fs::read_to_string(staged.join(INTERFACE)).ok();
    let before = data.join(BEFORE);
    clear(&before)?;
    fs::create_dir_all(&before)?;
    let there = |dir: &Path| {
        OWN.into_iter()
            .filter(|name| dir.join(name).exists())
            .collect::<Vec<_>>()
    };
    let moved = there(data)
        .into_iter()
        .try_for_each(|name| fs::rename(data.join(name), before.join(name)))
        .and_then(|()| {
            there(staged)
                .into_iter()
                .try_for_each(|name| fs::rename(staged.join(name), data.join(name)))
        });
    if let Err(error) = moved {
        // Everything back as it was.
        for name in there(&before) {
            let _ = clear(&data.join(name));
            let _ = fs::rename(before.join(name), data.join(name));
        }
        return Err(error);
    }
    Ok(interface)
}

/// Removes a file, or a folder and all in it.
fn clear(path: &Path) -> io::Result<()> {
    let removed = if path.is_dir() {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    };
    match removed {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(error),
        _ => Ok(()),
    }
}

/// Has the interface find what it kept, before any of it runs. `once` names
/// this restoring: a page loaded again later keeps what has changed since.
pub fn script(interface: &str, once: u64) -> Option<String> {
    let kept: serde_json::Map<String, serde_json::Value> = serde_json::from_str(interface).ok()?;
    let kept: serde_json::Map<_, _> = kept
        .into_iter()
        .filter(|(key, value)| key.starts_with("avalon.") && value.is_string())
        .collect();
    let kept = serde_json::to_string(&kept).ok()?;
    Some(format!(
        "if (localStorage.restored !== '{once}') {{
            localStorage.restored = '{once}';
            for (const key of Object.keys(localStorage)) if (key.startsWith('avalon.')) localStorage.removeItem(key);
            for (const [key, value] of Object.entries({kept})) localStorage.setItem(key, value);
        }}"
    ))
}

/// The time, which no two restorings share.
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs())
}

fn data(app: &AppHandle) -> CommandResult<PathBuf> {
    app.path()
        .app_data_dir()
        .map_err(|e| CommandError::from(e.to_string()))
}

/// Saves a backup on the desktop; returns the file's name.
#[tauri::command(async)]
pub fn backup_save(app: AppHandle, when: String, interface: String) -> CommandResult<String> {
    let (file, name) = desktop::file(&app, "backup", &when, "zip").map_err(CommandError::from)?;
    save(&data(&app)?, &interface, &file).map_err(|e| {
        let _ = fs::remove_file(file.with_extension("part"));
        CommandError::from(format!("the backup could not be saved: {e}"))
    })?;
    Ok(name)
}

/// Lets the user pick a backup and lays it out; false if they picked none.
#[tauri::command(async)]
pub fn backup_open(app: AppHandle, title: String, files: String) -> CommandResult<bool> {
    let Some(file) = rfd::FileDialog::new()
        .set_title(title)
        .add_filter(files, &["zip"])
        .pick_file()
    else {
        return Ok(false);
    };
    stage(&data(&app)?, &file).map_err(CommandError::from)?;
    Ok(true)
}

/// Puts the backup that was laid out in place of what there is: avalon starts again.
#[tauri::command(async)]
pub fn backup_restore(app: AppHandle) -> CommandResult<()> {
    fs::write(data(&app)?.join(STAGED).join(AGREED), "")
        .map_err(|e| CommandError::from(format!("the backup could not be put back: {e}")))?;
    log::note("backup", "put back, avalon starts again");
    app.request_restart();
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use super::*;

    fn folder(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("avalon-backup-{name}-{}", std::process::id()));
        let _ = clear(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn write(dir: &Path, name: &str, text: &str) {
        let file = dir.join(name);
        fs::create_dir_all(file.parent().unwrap()).unwrap();
        fs::write(file, text).unwrap();
    }

    const LIBRARY: &str = r#"{"version":1,"games":["steam:240"]}"#;

    #[test]
    fn what_was_saved_comes_back_in_place_of_what_there_is() {
        let (old, new) = (folder("old"), folder("new"));
        write(&old, "library.json", LIBRARY);
        write(&old, "artwork/steam-240/cover-1.png", "a picture");
        write(&old, "screen.json", "this computer's");
        let file = old.join("backup.zip");
        save(&old, r#"{"avalon.settings":"{}"}"#, &file).unwrap();

        write(&new, "library.json", r#"{"version":1,"games":[]}"#);
        write(&new, "manuals/steam-1/0000.pdf", "of the new one");
        stage(&new, &file).unwrap();
        // Not before it is agreed to.
        assert_eq!(take_over(&new), None);
        assert!(new.join("manuals").exists());

        stage(&new, &file).unwrap();
        fs::write(new.join(STAGED).join(AGREED), "").unwrap();
        assert_eq!(take_over(&new).unwrap(), r#"{"avalon.settings":"{}"}"#);
        assert_eq!(
            fs::read_to_string(new.join("library.json")).unwrap(),
            LIBRARY
        );
        assert!(new.join("artwork/steam-240/cover-1.png").exists());
        assert!(!new.join("manuals").exists() && !new.join("screen.json").exists());
        assert!(new.join(BEFORE).join("manuals/steam-1/0000.pdf").exists());
        assert!(!new.join(STAGED).exists());
        assert_eq!(take_over(&new), None);
        clear(&old).unwrap();
        clear(&new).unwrap();
    }

    #[test]
    fn other_files_are_refused_and_nothing_is_written_elsewhere() {
        let dir = folder("bad");
        write(&dir, "library.json", LIBRARY);
        write(&dir, "a.zip", "not a zip");
        assert!(stage(&dir, &dir.join("a.zip")).is_err());

        let file = dir.join("b.zip");
        let mut zip = ZipWriter::new(File::create(&file).unwrap());
        for (name, text) in [
            (LABEL, r#"{"backup":1,"avalon":"4"}"#),
            ("library.json", LIBRARY),
            ("../outside.json", "x"),
            ("addons/evil/main.js", "x"),
        ] {
            zip.start_file(name, SimpleFileOptions::default()).unwrap();
            zip.write_all(text.as_bytes()).unwrap();
        }
        zip.finish().unwrap();
        stage(&dir, &file).unwrap();
        assert!(!dir.join("outside.json").exists());
        assert!(!dir.join(STAGED).join("addons").exists());
        clear(&dir).unwrap();
    }

    #[test]
    fn only_avalons_own_keys_are_given_to_the_interface() {
        let script = script(r#"{"avalon.settings":"{}","other":"x","avalon.n":5}"#, 1).unwrap();
        assert!(script.contains("avalon.settings") && !script.contains("other"));
        assert!(!script.contains("avalon.n"));
    }
}
