//! Small JSON files this crate keeps.

use std::{fs, io, path::Path};

use serde::{Serialize, de::DeserializeOwned};

/// What the file holds; nothing if it is not there or cannot be understood.
pub fn read<T: DeserializeOwned>(path: &Path) -> Option<T> {
    serde_json::from_str(&fs::read_to_string(path).ok()?).ok()
}

/// Writes atomically, so a file is never left half-written.
pub fn write<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    fs::write(&tmp, serde_json::to_string(value)?)?;
    fs::rename(tmp, path)
}
