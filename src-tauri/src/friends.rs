//! Steam friends, for those who turn them on: the player's own Web API key,
//! kept in a file of avalon's on this computer (never shown to the interface
//! again once saved, never sent anywhere but Steam), and the friends asked
//! with it, at most once every half minute.

use std::{
    fs,
    path::PathBuf,
    sync::Mutex,
    time::{Duration, Instant},
};

use avalon_steam::{
    SteamSource,
    friends::{self, Friend},
};
use tauri::{AppHandle, Manager, State};

use crate::commands::{CommandError, CommandResult};

/// Asked again no sooner than this.
const FRESH: Duration = Duration::from_secs(30);

/// The friends last asked for, and when.
#[derive(Default)]
pub struct FriendsCache(Mutex<Option<(Instant, Vec<Friend>)>>);

fn key_file(app: &AppHandle) -> CommandResult<PathBuf> {
    let dir = app
        .path()
        .app_config_dir()
        .map_err(|e| CommandError::from(e.to_string()))?;
    Ok(dir.join("steam-web-api-key"))
}

fn saved_key(app: &AppHandle) -> Option<String> {
    let text = fs::read_to_string(key_file(app).ok()?).ok()?;
    friends::find_key(&text)
}

fn steam_id() -> CommandResult<u64> {
    SteamSource::discover()
        .and_then(|steam| steam.steam_id())
        .ok_or_else(|| CommandError::from("Sign in to Steam on this computer first".to_owned()))
}

/// Whether a key is saved.
#[tauri::command]
pub fn steam_key_saved(app: AppHandle) -> bool {
    saved_key(&app).is_some()
}

/// Opens Steam's page where a key is made, in the browser.
#[tauri::command]
pub fn steam_key_page() {
    friends::open_key_page();
}

/// Saves the key found in `text` (what was pasted), once Steam accepts it.
#[tauri::command(async)]
pub fn steam_key_save(
    app: AppHandle,
    cache: State<'_, FriendsCache>,
    text: Option<String>,
) -> CommandResult<()> {
    let text = match text {
        Some(text) => text,
        None => clipboard::text().unwrap_or_default(),
    };
    let key = friends::find_key(&text).ok_or_else(|| {
        CommandError::from("There's no key on the clipboard. Copy it from Steam's page".to_owned())
    })?;
    let list = friends::list(&key, steam_id()?).map_err(|e| CommandError::from(e.to_string()))?;
    let file = key_file(&app)?;
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir).map_err(|e| CommandError::from(e.to_string()))?;
    }
    fs::write(&file, &key).map_err(|e| CommandError::from(e.to_string()))?;
    *cache.0.lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), list));
    Ok(())
}

/// Forgets the key.
#[tauri::command(async)]
pub fn steam_key_remove(app: AppHandle, cache: State<'_, FriendsCache>) -> CommandResult<()> {
    let file = key_file(&app)?;
    if file.exists() {
        fs::remove_file(file).map_err(|e| CommandError::from(e.to_string()))?;
    }
    *cache.0.lock().unwrap_or_else(|e| e.into_inner()) = None;
    Ok(())
}

/// The friends, in a game first; null without a key.
#[tauri::command(async)]
pub fn friends(
    app: AppHandle,
    cache: State<'_, FriendsCache>,
) -> CommandResult<Option<Vec<Friend>>> {
    let Some(key) = saved_key(&app) else {
        return Ok(None);
    };
    if let Some((when, list)) = cache.0.lock().unwrap_or_else(|e| e.into_inner()).as_ref()
        && when.elapsed() < FRESH
    {
        return Ok(Some(list.clone()));
    }
    let list = friends::list(&key, steam_id()?).map_err(|e| CommandError::from(e.to_string()))?;
    *cache.0.lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), list.clone()));
    Ok(Some(list))
}

/// The text on the clipboard, for the key pasted with the controller's A.
#[cfg(windows)]
mod clipboard {
    use std::ffi::c_void;

    const CF_UNICODETEXT: u32 = 13;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn OpenClipboard(owner: *mut c_void) -> i32;
        fn CloseClipboard() -> i32;
        fn GetClipboardData(format: u32) -> *mut c_void;
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GlobalLock(memory: *mut c_void) -> *mut c_void;
        fn GlobalUnlock(memory: *mut c_void) -> i32;
    }

    pub fn text() -> Option<String> {
        // SAFETY: the clipboard is opened and closed around the read; the
        // handle's memory is only read while locked, up to its terminating 0.
        unsafe {
            if OpenClipboard(std::ptr::null_mut()) == 0 {
                return None;
            }
            let handle = GetClipboardData(CF_UNICODETEXT);
            let text = if handle.is_null() {
                None
            } else {
                let start = GlobalLock(handle) as *const u16;
                if start.is_null() {
                    None
                } else {
                    let mut length = 0;
                    while *start.add(length) != 0 && length < 1 << 16 {
                        length += 1;
                    }
                    let text = String::from_utf16_lossy(std::slice::from_raw_parts(start, length));
                    GlobalUnlock(handle);
                    Some(text)
                }
            };
            CloseClipboard();
            text
        }
    }
}

/// Elsewhere the key is pasted with the keyboard (the interface sends it).
#[cfg(not(windows))]
mod clipboard {
    pub fn text() -> Option<String> {
        None
    }
}
