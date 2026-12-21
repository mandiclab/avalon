//! The disks of this computer, by the names the user knows them by.

use std::path::PathBuf;

/// Those there is something in: disks, sticks and folders of the network, with their names.
#[cfg(windows)]
pub fn all() -> Vec<(PathBuf, String)> {
    use windows::{
        Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW},
        core::HSTRING,
    };
    /// Removable, fixed, of the network (`DRIVE_*`): not discs.
    const DISKS: std::ops::RangeInclusive<u32> = 2..=4;

    // SAFETY: only asks.
    let there = unsafe { GetLogicalDrives() };
    (b'A'..=b'Z')
        .filter(|letter| there & (1 << (letter - b'A')) != 0)
        .map(|letter| {
            (
                char::from(letter),
                HSTRING::from(format!("{}:\\", char::from(letter))),
            )
        })
        // SAFETY: the name of a root, ending as it must.
        .filter(|(_, root)| DISKS.contains(&unsafe { GetDriveTypeW(root) }))
        .map(|(letter, root)| {
            let mut name = [0_u16; 261];
            // SAFETY: the buffer is as long as the slice says. Without a name it stays empty.
            let _ =
                unsafe { GetVolumeInformationW(&root, Some(&mut name), None, None, None, None) };
            let end = name.iter().position(|&unit| unit == 0).unwrap_or(0);
            let name = String::from_utf16_lossy(&name[..end]);
            let name = if name.is_empty() { "Disk" } else { &name };
            (
                PathBuf::from(root.to_os_string()),
                format!("{name} ({letter}:)"),
            )
        })
        .collect()
}

/// The user's home, and what is connected, where systems put it.
#[cfg(not(windows))]
pub fn all() -> Vec<(PathBuf, String)> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let user = home
        .as_ref()
        .and_then(|home| home.file_name())
        .unwrap_or_default();
    let media = PathBuf::from("/media");
    let roots = [
        media.join(user),
        PathBuf::from("/run/media").join(user),
        PathBuf::from("/mnt"),
        PathBuf::from("/Volumes"),
    ];
    let connected = roots.iter().flat_map(|root| {
        let entries = std::fs::read_dir(root).into_iter().flatten().flatten();
        entries.map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            (entry.path(), name)
        })
    });
    let connected: Vec<_> = connected.collect();
    let home = home.map(|home| (home, "Home".to_owned()));
    home.into_iter().chain(connected).collect()
}
