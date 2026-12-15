//! Finding the Steam installation on each platform.

use std::path::PathBuf;

/// Root of the local Steam installation (the directory containing `steamapps`).
pub fn steam_root() -> Option<PathBuf> {
    candidates()
        .into_iter()
        .find(|dir| dir.join("steamapps").is_dir())
}

#[cfg(windows)]
fn candidates() -> Vec<PathBuf> {
    use winreg::{
        RegKey,
        enums::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE},
    };

    let read = |hive, key: &str, value: &str| {
        RegKey::predef(hive)
            .open_subkey(key)
            .ok()?
            .get_value::<String, _>(value)
            .ok()
    };
    [
        read(HKEY_CURRENT_USER, r"Software\Valve\Steam", "SteamPath"),
        read(
            HKEY_LOCAL_MACHINE,
            r"SOFTWARE\WOW6432Node\Valve\Steam",
            "InstallPath",
        ),
        Some(r"C:\Program Files (x86)\Steam".to_owned()),
    ]
    .into_iter()
    .flatten()
    .map(PathBuf::from)
    .collect()
}

#[cfg(target_os = "macos")]
fn candidates() -> Vec<PathBuf> {
    let Some(home) = std::env::home_dir() else {
        return Vec::new();
    };
    vec![home.join("Library/Application Support/Steam")]
}

#[cfg(all(unix, not(target_os = "macos")))]
fn candidates() -> Vec<PathBuf> {
    let Some(home) = std::env::home_dir() else {
        return Vec::new();
    };
    vec![
        home.join(".steam/steam"),
        home.join(".local/share/Steam"),
        home.join(".var/app/com.valvesoftware.Steam/.local/share/Steam"), // Flatpak
        home.join("snap/steam/common/.local/share/Steam"),                // Snap
    ]
}

/// The app Steam has running right now (`RunningAppID` in the registry, which
/// Steam keeps current from the moment a game starts until it has closed).
#[cfg(windows)]
pub fn running_app() -> Option<u32> {
    use winreg::{RegKey, enums::HKEY_CURRENT_USER};

    RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\Valve\Steam")
        .ok()?
        .get_value::<u32, _>("RunningAppID")
        .ok()
        .filter(|&app_id| app_id != 0)
}

#[cfg(not(windows))]
pub fn running_app() -> Option<u32> {
    None
}
