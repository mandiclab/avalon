//! Addons in the app: the addon manager's commands and the `addon` protocol
//! that serves each addon to its sandbox in the interface.
//!
//! Only built with the `addons` feature (see Cargo.toml).

mod protocol;

use std::{
    path::{Path, PathBuf},
    sync::{Mutex, MutexGuard, PoisonError},
};

use avalon_addons::{Addon, Addons, BuiltIn};
use avalon_media::Tags;
use include_dir::{Dir, DirEntry, include_dir};
use tauri::{Manager, Runtime, State};

use crate::{commands::CommandError, log};

type CommandResult<T> = Result<T, CommandError>;

impl From<avalon_addons::Error> for CommandError {
    fn from(error: avalon_addons::Error) -> Self {
        Self::from(error.to_string())
    }
}

/// The addons that come with avalon, each a folder named by its id (`addons`
/// in the repository, filled by `scripts/take-addon.mjs`).
static BUILT_IN: Dir<'_> = include_dir!("$CARGO_MANIFEST_DIR/../addons");

fn built_in() -> Vec<BuiltIn> {
    let addon = |dir: &'static Dir<'_>| BuiltIn {
        id: dir.path().to_string_lossy().into_owned(),
        files: files_in(dir)
            .filter_map(|(path, bytes)| Some((path.strip_prefix(dir.path()).ok()?.into(), bytes)))
            .collect(),
    };
    BUILT_IN.dirs().map(addon).collect()
}

/// Every file in `dir` and in the folders in it.
fn files_in(dir: &'static Dir<'_>) -> Box<dyn Iterator<Item = (&'static Path, &'static [u8])>> {
    Box::new(dir.entries().iter().flat_map(|entry| match entry {
        DirEntry::Dir(dir) => files_in(dir),
        DirEntry::File(file) => Box::new(std::iter::once((file.path(), file.contents()))),
    }))
}

pub struct AddonState(Mutex<Addons>);

/// Adds the addon protocol to the app.
pub fn register<R: Runtime>(builder: tauri::Builder<R>) -> tauri::Builder<R> {
    builder.register_asynchronous_uri_scheme_protocol(
        protocol::SCHEME,
        |ctx, request, responder| {
            let app = ctx.app_handle().clone();
            tauri::async_runtime::spawn_blocking(move || {
                let state = app.state::<AddonState>();
                // The list is only held to find the file, never while reading it.
                responder.respond(protocol::respond(|| lock(&state), &request));
            });
        },
    )
}

/// Loads the installed addons, and lays out those that come with avalon. Call once from the app's setup.
pub fn setup<R: Runtime>(app: &tauri::App<R>) -> Result<(), Box<dyn std::error::Error>> {
    let mut addons = Addons::load(&app.path().app_data_dir()?)?;
    if let Err(error) = addons.bring(built_in()) {
        // The disk is full, or a file is held: avalon starts all the same.
        log::note(
            "addons",
            format!("those that come with avalon could not be laid out: {error}"),
        );
    }
    app.manage(AddonState(Mutex::new(addons)));
    Ok(())
}

/// The installed addons in one line, for a report.
pub fn names(app: &tauri::AppHandle) -> String {
    let name = |addon: Addon| {
        let off = if addon.enabled { "" } else { " (off)" };
        format!("{} {}{off}", addon.manifest.id, addon.manifest.version)
    };
    let names: Vec<_> = lock(&app.state::<AddonState>())
        .list()
        .into_iter()
        .map(name)
        .collect();
    names.join(", ")
}

#[tauri::command(async)]
pub fn addons_list(state: State<'_, AddonState>) -> Vec<Addon> {
    lock(&state).list()
}

/// Lets the user pick an addon folder and installs it. `None` if they cancel.
/// While developing (debug builds) the folder is linked instead of copied, so
/// changes to it show on the next start.
#[tauri::command(async)]
pub fn addons_install(state: State<'_, AddonState>) -> CommandResult<Option<Addon>> {
    let Some(folder) = rfd::FileDialog::new()
        .set_title("Choose an addon folder")
        .pick_folder()
    else {
        return Ok(None);
    };
    let mut addons = lock(&state);
    let addon = if cfg!(debug_assertions) {
        addons.link(&folder)?
    } else {
        addons.install(&folder)?
    };
    Ok(Some(addon))
}

#[tauri::command(async)]
pub fn addons_set_enabled(
    state: State<'_, AddonState>,
    id: String,
    enabled: bool,
) -> CommandResult<()> {
    Ok(lock(&state).set_enabled(&id, enabled)?)
}

#[tauri::command(async)]
pub fn addons_uninstall(state: State<'_, AddonState>, id: String) -> CommandResult<()> {
    Ok(lock(&state).uninstall(&id)?)
}

/// Opens the addon's folder in the file manager (to put files in it).
#[tauri::command(async)]
pub fn addons_open_folder(state: State<'_, AddonState>, id: String) -> CommandResult<()> {
    let path: PathBuf = lock(&state).path(&id)?;
    open::that_detached(&path).map_err(|e| CommandError::from(e.to_string()))
}

/// Names of the files in one of an addon's folders (asked by the addon).
#[tauri::command(async)]
pub fn addons_files(
    state: State<'_, AddonState>,
    id: String,
    dir: String,
) -> CommandResult<Vec<String>> {
    Ok(lock(&state).files(&id, &dir)?)
}

/// Names of the folders in one of an addon's folders (asked by the addon).
#[tauri::command(async)]
pub fn addons_folders(
    state: State<'_, AddonState>,
    id: String,
    dir: String,
) -> CommandResult<Vec<String>> {
    Ok(lock(&state).folders(&id, &dir)?)
}

/// Makes a folder inside an addon (asked by the addon).
#[tauri::command(async)]
pub fn addons_make_folder(
    state: State<'_, AddonState>,
    id: String,
    dir: String,
) -> CommandResult<()> {
    Ok(lock(&state).make_folder(&id, &dir)?)
}

/// What one of an addon's songs says about itself (asked by the addon). The
/// file is read without holding the addons.
#[tauri::command(async)]
pub fn addons_tags(state: State<'_, AddonState>, id: String, file: String) -> CommandResult<Tags> {
    let path = lock(&state).file(&id, &file)?;
    Ok(avalon_media::tags::read(&path))
}

/// Sets one of an addon's settings (from its options menu).
#[tauri::command(async)]
pub fn addons_set_setting(
    state: State<'_, AddonState>,
    id: String,
    setting: String,
    value: serde_json::Value,
) -> CommandResult<()> {
    Ok(lock(&state).set_setting(&id, &setting, value)?)
}

/// A panic while holding the lock cannot leave the list half-written (saves
/// are atomic), so a poisoned lock is safe to keep using.
fn lock(state: &AddonState) -> MutexGuard<'_, Addons> {
    state.0.lock().unwrap_or_else(PoisonError::into_inner)
}
