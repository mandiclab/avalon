//! avalon's own new versions: it looks for one, and once the user says so
//! downloads it and puts it in its place. Tauri's updater does the work; where
//! to look, and the key every version is signed with, are in one place, under
//! `plugins.updater` in tauri.conf.json. Without a key there nothing is looked
//! for. The key's other half, which signs, is only on the author's computer.
//!
//! Not in the Steam edition: there Steam does this.

use std::sync::{Arc, Mutex, PoisonError};

use serde::Serialize;
use tauri::{AppHandle, Manager, State, ipc::Channel};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::{
    commands::{CommandError, CommandResult},
    log,
    screens::Screens,
};

/// A new version that was found, and once it was downloaded, its installer.
#[derive(Default)]
pub struct Updates(Mutex<Option<(Update, Vec<u8>)>>);

impl Updates {
    fn lock(&self) -> std::sync::MutexGuard<'_, Option<(Update, Vec<u8>)>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[derive(Serialize)]
pub struct Own {
    version: String,
    /// New ones can be looked for, and put in this one's place.
    renewable: bool,
}

#[tauri::command]
pub fn update_own(app: AppHandle) -> Own {
    let key = app
        .config()
        .plugins
        .0
        .get("updater")
        .and_then(|updater| updater["pubkey"].as_str())
        .is_some_and(|key| !key.is_empty());
    Own {
        version: app.package_info().version.to_string(),
        renewable: key && replaceable(),
    }
}

/// On Linux only the AppImage can be; what came as a package, its system renews.
fn replaceable() -> bool {
    !cfg!(target_os = "linux") || std::env::var_os("APPIMAGE").is_some()
}

/// Looks for a new version; its number if there is one.
#[tauri::command]
pub async fn update_look(
    app: AppHandle,
    updates: State<'_, Updates>,
) -> CommandResult<Option<String>> {
    let handle = app.clone();
    let updater = app
        .updater_builder()
        // On Windows avalon ends as the installer starts, without its usual goodbye.
        .on_before_exit(move || {
            handle.state::<Arc<Screens>>().close();
            log::note("update", "avalon makes way for its new version");
            log::end();
        })
        .build()
        .map_err(failed)?;
    let found = updater.check().await.map_err(failed)?;
    let version = found.as_ref().map(|update| update.version.clone());
    *updates.lock() = found.map(|update| (update, Vec::new()));
    Ok(version)
}

/// Downloads the one that was found, and makes sure it is its author's.
/// `progress` hears how much of it has come, in percent.
#[tauri::command]
pub async fn update_get(updates: State<'_, Updates>, progress: Channel<u64>) -> CommandResult<()> {
    let update = match &*updates.lock() {
        // Downloaded before, but something else was begun meanwhile.
        Some((_, installer)) if !installer.is_empty() => return Ok(()),
        Some((update, _)) => update.clone(),
        None => return Err(failed("there is none")),
    };
    let (mut come, mut told) = (0, 0);
    let installer = update
        .download(
            |more, all| {
                come += more as u64;
                let percent = all.map_or(0, |all| come * 100 / all.max(1));
                if percent > told {
                    told = percent;
                    let _ = progress.send(percent);
                }
            },
            || {},
        )
        .await
        .map_err(failed)?;
    *updates.lock() = Some((update, installer));
    Ok(())
}

/// Puts it in avalon's place, and avalon starts again as the new one.
#[tauri::command(async)]
pub fn update_put(app: AppHandle, updates: State<'_, Updates>) -> CommandResult<()> {
    let mut found = updates.lock();
    let Some((update, installer)) = found.as_mut().filter(|(_, bytes)| !bytes.is_empty()) else {
        return Err(failed("it was not downloaded"));
    };
    // On Windows this does not come back: the installer starts the new one.
    if let Err(error) = update.install(&*installer) {
        // Downloaded anew the next time it is asked for.
        installer.clear();
        return Err(failed(error));
    }
    app.request_restart();
    Ok(())
}

fn failed(what: impl ToString) -> CommandError {
    CommandError::from(format!("avalon could not be updated: {}", what.to_string()))
}
