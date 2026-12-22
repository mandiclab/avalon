//! Files avalon makes for the user go on the desktop, where they are seen at once.

use std::path::PathBuf;

use tauri::{AppHandle, Manager};

/// Where a new file of the kind `what` goes, and its name. `when` is the time
/// here, for the name.
pub fn file(
    app: &AppHandle,
    what: &str,
    when: &str,
    extension: &str,
) -> Result<(PathBuf, String), String> {
    let paths = app.path();
    let folder = paths
        .desktop_dir()
        .ok()
        .filter(|desktop| desktop.is_dir())
        .or_else(|| paths.home_dir().ok())
        .ok_or("there is no folder for it")?;
    let when: String = when
        .chars()
        .filter(|c| c.is_ascii_digit() || matches!(c, ' ' | '-'))
        .collect();
    let name = format!("avalon {what} {when}.{extension}");
    Ok((folder.join(&name), name))
}
