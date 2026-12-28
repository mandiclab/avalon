//! Where there is no web engine to build on, pages open in the user's own browser.

use std::path::{Path, PathBuf};

use serde_json::Value;
use tauri::AppHandle;

use super::{Go, Hush, Key, Leave, Mouse, Order, Playing, Tab, Target};
use crate::commands::{CommandError, CommandResult};

/// Opens it outside of avalon; true: there is nothing more to do.
pub fn elsewhere(url: &str) -> bool {
    if url.starts_with("https://") || url.starts_with("http://") {
        let _ = open::that_detached(url);
    }
    true
}

pub fn shield(_dir: &Path) -> Result<PathBuf, String> {
    Err("not here".to_owned())
}

pub fn begin(
    _app: &AppHandle,
    _dir: &Path,
    _shield: Option<PathBuf>,
    _target: &Target,
    _top: i32,
) -> CommandResult<()> {
    Err(CommandError::from(
        "The browser works on Windows only".to_owned(),
    ))
}

pub fn go(_to: Go) -> bool {
    false
}

pub fn forget(_dir: &Path) -> Result<(), String> {
    Ok(())
}

pub fn lay_out(_top: i32, _bottom: i32) {}
pub fn visit(_url: &str) {}
pub fn mouse(_mouse: &Mouse) {}
pub fn key(_key: &Key) {}
pub fn tell(_task: &Value) {}
pub fn zoom(_factor: f64) {}
pub fn answer(_yes: bool) {}
pub fn playing() -> Option<Playing> {
    None
}
pub fn tabs() -> Vec<Tab> {
    Vec::new()
}
pub fn close(_tab: u32) {}
pub fn front() -> Option<Playing> {
    None
}
pub fn order(_order: Order) {}
pub fn hush(_why: Hush, _on: bool) {}
pub fn leave(_how: Leave, _music: &[String]) {}
pub fn end() {}
