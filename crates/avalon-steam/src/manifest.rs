//! Library folders and app manifests.

use std::{
    fs,
    path::{Path, PathBuf},
};

use avalon_core::{Phase, Result};
use keyvalues_parser::Obj;

use crate::{kept::Kept, vdf};

/// An installed Steam app, as described by its `appmanifest_<appid>.acf`.
#[derive(Clone, Debug)]
pub struct InstalledApp {
    pub app_id: u32,
    pub name: String,
    pub last_played: Option<u64>,
}

/// `StateFlags` bits: there is something to download for it; it is fully installed.
const STATE_UPDATE_REQUIRED: u32 = 2;
const STATE_FULLY_INSTALLED: u32 = 4;

/// Apps that Steam installs as dependencies or tools, not games.
const TOOL_APP_IDS: &[u32] = &[
    228980,  // Steamworks Common Redistributables
    250820,  // SteamVR
    1070560, // Steam Linux Runtime 1.0 (scout)
    1391110, // Steam Linux Runtime 2.0 (soldier)
    1628350, // Steam Linux Runtime 3.0 (sniper)
];

/// Name prefixes of tool families with many app ids (one per Proton version, ...).
const TOOL_NAME_PREFIXES: &[&str] = &["Proton ", "Steam Linux Runtime", "Steamworks "];

impl InstalledApp {
    pub fn is_tool(&self) -> bool {
        TOOL_APP_IDS.contains(&self.app_id)
            || TOOL_NAME_PREFIXES
                .iter()
                .any(|prefix| self.name.starts_with(prefix))
    }
}

/// All `steamapps` directories, from `<root>/steamapps/libraryfolders.vdf`.
pub fn library_folders(root: &Path) -> Result<Vec<PathBuf>> {
    let path = root.join("steamapps").join("libraryfolders.vdf");
    let mut folders = vdf::with_file(&path, |obj| {
        let folders = obj
            .values()
            .flatten()
            .filter_map(|value| value.get_obj())
            .filter_map(|folder| vdf::str(folder, "path"))
            .map(|path| PathBuf::from(path).join("steamapps"))
            .collect::<Vec<_>>();
        Some(folders)
    })?;

    // The main install is always a library, even if the file omits it.
    let main = root.join("steamapps");
    if !folders.iter().any(|folder| same_dir(folder, &main)) {
        folders.insert(0, main);
    }
    Ok(folders)
}

/// What avalon reads of an app's manifest.
#[derive(Clone)]
pub struct Manifest {
    /// None for apps that are not (yet) fully installed.
    installed: Option<InstalledApp>,
    /// While it downloads, or waits to.
    download: Option<Downloading>,
    /// The app and what it takes up on the disk, in bytes.
    stored: Option<(u32, u64)>,
}

/// How far an app's download is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Downloading {
    pub app_id: u32,
    pub phase: Phase,
    /// Of all there is to do, from 0 to 1.
    pub progress: f32,
    /// Bytes that have come, of all that are to come.
    pub downloaded: u64,
    pub size: u64,
}

/// Fully installed apps in one `steamapps` folder. Unreadable manifests are skipped:
/// one broken file must not hide the rest of the library.
pub fn installed_apps(folder: &Path, kept: &Kept<Manifest>) -> Vec<InstalledApp> {
    app_manifests(folder, kept)
        .filter_map(|manifest| manifest.installed)
        .collect()
}

/// What an installed app takes up here.
pub struct OnDisk {
    /// Bytes, if Steam wrote them down.
    pub size: Option<u64>,
    /// Unix timestamp (seconds) of its last update.
    pub updated: Option<u64>,
}

/// How `app_id` sits on this computer, if it is installed.
pub fn on_disk(root: &Path, app_id: u32) -> Option<OnDisk> {
    let name = format!("appmanifest_{app_id}.acf");
    library_folders(root).ok()?.iter().find_map(|folder| {
        vdf::with_file(&folder.join(&name), |state| {
            let number = |key| {
                vdf::str(state, key)
                    .and_then(|value| value.parse::<u64>().ok())
                    .filter(|&value| value > 0)
            };
            Some(OnDisk {
                size: number("SizeOnDisk"),
                updated: number("LastUpdated"),
            })
        })
        .ok()
    })
}

/// The folder `app_id` is installed in.
pub fn folder_of(root: &Path, app_id: u32) -> Option<PathBuf> {
    let name = format!("appmanifest_{app_id}.acf");
    library_folders(root).ok()?.iter().find_map(|folder| {
        vdf::with_file(&folder.join(&name), |state| {
            Some(folder.join("common").join(vdf::str(state, "installdir")?))
        })
        .ok()
    })
}

/// What every app in one `steamapps` folder takes up there.
pub fn stored(folder: &Path, kept: &Kept<Manifest>) -> Vec<(u32, u64)> {
    app_manifests(folder, kept)
        .filter_map(|manifest| manifest.stored)
        .collect()
}

/// Apps in one `steamapps` folder that are being downloaded (installed or
/// updated), or are to be. Steam writes the byte counts into the manifest while
/// it downloads and then while it stages the files.
pub fn downloads(folder: &Path, kept: &Kept<Manifest>) -> Vec<Downloading> {
    app_manifests(folder, kept)
        .filter_map(|manifest| manifest.download)
        .collect()
}

fn app_manifests(folder: &Path, kept: &Kept<Manifest>) -> impl Iterator<Item = Manifest> {
    fs::read_dir(folder)
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.ok())
        .filter(|entry| entry.file_name().to_str().is_some_and(is_app_manifest))
        .filter_map(|entry| kept.listed(&entry, read_manifest))
}

fn is_app_manifest(name: &str) -> bool {
    name.starts_with("appmanifest_") && name.ends_with(".acf")
}

fn read_manifest(path: &Path) -> Option<Manifest> {
    vdf::with_file(path, |state| {
        Some(Manifest {
            installed: installed(state),
            download: download(state),
            stored: stored_app(state),
        })
    })
    .ok()
}

fn installed(state: &Obj) -> Option<InstalledApp> {
    let flags: u32 = vdf::str(state, "StateFlags")?.parse().ok()?;
    if flags & STATE_FULLY_INSTALLED == 0 {
        return None;
    }
    Some(InstalledApp {
        app_id: vdf::str(state, "appid")?.parse().ok()?,
        name: vdf::str(state, "name")?.to_owned(),
        last_played: vdf::str(state, "LastPlayed")
            .and_then(|value| value.parse().ok())
            .filter(|&timestamp| timestamp > 0),
    })
}

fn stored_app(state: &Obj) -> Option<(u32, u64)> {
    let size = number(state, "SizeOnDisk");
    (size > 0).then_some((vdf::str(state, "appid")?.parse().ok()?, size))
}

fn number(state: &Obj, key: &str) -> u64 {
    vdf::str(state, key)
        .and_then(|value| value.parse().ok())
        .unwrap_or(0)
}

fn download(state: &Obj) -> Option<Downloading> {
    let app_id = vdf::str(state, "appid")?.parse().ok()?;
    let size = number(state, "BytesToDownload");
    let downloaded = number(state, "BytesDownloaded").min(size);
    let total = size + number(state, "BytesToStage");
    let done = downloaded + number(state, "BytesStaged");
    if done < total {
        return Some(Downloading {
            app_id,
            phase: match () {
                () if done == 0 => Phase::Waiting,
                () if downloaded < size => Phase::Downloading,
                () => Phase::Installing,
            },
            progress: done as f32 / total as f32,
            downloaded,
            size,
        });
    }
    // Steam knows there is something new, but has not begun with it.
    let waits = total == 0 && number(state, "StateFlags") as u32 & STATE_UPDATE_REQUIRED != 0;
    waits.then_some(Downloading {
        app_id,
        phase: Phase::Waiting,
        progress: 0.0,
        downloaded: 0,
        size: 0,
    })
}

fn same_dir(a: &Path, b: &Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(a), Ok(b)) => a == b,
        _ => a == b,
    }
}
