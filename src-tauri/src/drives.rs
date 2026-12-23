//! The disks of this computer, by the names the user knows them by.

use std::path::{Path, PathBuf};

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

/// The disk a folder is on, by its root; none if it is not connected.
#[cfg(windows)]
pub fn root_of(folder: &Path) -> Option<PathBuf> {
    let root = folder.ancestors().last()?;
    root.exists().then(|| root.to_path_buf())
}

/// The disk a folder is on, by where it is mounted; none if it is not connected.
#[cfg(unix)]
pub fn root_of(folder: &Path) -> Option<PathBuf> {
    use std::os::unix::fs::MetadataExt;

    let device = |path: &Path| path.metadata().ok().map(|data| data.dev());
    let own = device(folder)?;
    folder
        .ancestors()
        .take_while(|path| device(path) == Some(own))
        .last()
        .map(Path::to_path_buf)
}

/// What the user knows the disk at `root` by.
pub fn name_of(root: &Path) -> String {
    if let Some((_, name)) = all().into_iter().find(|(path, _)| path == root) {
        return name;
    }
    root.file_name().map_or_else(
        || "Disk".to_owned(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// How large the disk at `root` is, and how much of it is free for the user, in bytes.
#[cfg(windows)]
pub fn room(root: &Path) -> Option<(u64, u64)> {
    use windows::{Win32::Storage::FileSystem::GetDiskFreeSpaceExW, core::HSTRING};

    let (mut size, mut free) = (0, 0);
    let root = HSTRING::from(root.as_os_str());
    // SAFETY: both numbers outlive the call.
    unsafe { GetDiskFreeSpaceExW(&root, Some(&mut free), Some(&mut size), None) }.ok()?;
    Some((size, free))
}

/// How large the disk at `root` is, and how much of it is free for the user, in bytes.
#[cfg(unix)]
pub fn room(root: &Path) -> Option<(u64, u64)> {
    use std::{ffi::CString, mem::MaybeUninit, os::unix::ffi::OsStrExt};

    let root = CString::new(root.as_os_str().as_bytes()).ok()?;
    let mut stat = MaybeUninit::<libc::statvfs>::uninit();
    // SAFETY: the path ends in a zero; the numbers are read only once they were written.
    let stat = unsafe {
        if libc::statvfs(root.as_ptr(), stat.as_mut_ptr()) != 0 {
            return None;
        }
        stat.assume_init()
    };
    // As wide as the system makes them: not the same on every one.
    #[allow(clippy::unnecessary_cast)]
    let [block, all, free] = [
        stat.f_frsize as u64,
        stat.f_blocks as u64,
        stat.f_bavail as u64,
    ];
    Some((all * block, free * block))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_the_disk_of_a_folder() {
        let folder = std::env::temp_dir();
        let root = root_of(&folder).unwrap();
        assert!(folder.starts_with(&root));
        let (size, free) = room(&root).unwrap();
        assert!(size > 0 && free <= size);
        assert!(!name_of(&root).is_empty());
        assert_eq!(
            root_of(&folder.join("not").join("there")).is_some(),
            cfg!(windows)
        );
    }
}
