//! The computer's own sound: how loud it is, and what it comes out of. Both
//! belong to the system, not to avalon: what is set here stays set after it.

#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as system;
// Its reading of an answer can be tried anywhere.
#[cfg(any(not(windows), test))]
#[cfg_attr(windows, allow(dead_code))]
mod elsewhere;
#[cfg(not(windows))]
use elsewhere as system;

use serde::Serialize;

use crate::commands::{CommandError, CommandResult};

/// Something sound can come out of.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Output {
    id: String,
    name: String,
}

/// How far below all there is the first sound is, in decibels. Each step of the
/// volume is as many of them as any other, which is what sounds even to the ear;
/// a system's own percents are not. avalon's own volumes go the same way
/// (ui/src/lib/loudness.ts).
const SPAN_DB: f32 = 40.0;

#[derive(Debug, Default, Serialize)]
pub struct Sound {
    /// 0 to 1 (0 while it is muted); none where it cannot be read.
    volume: Option<f32>,
    /// What there is to choose from; empty where it cannot be chosen.
    outputs: Vec<Output>,
    /// The id of the one in use.
    chosen: Option<String>,
}

#[tauri::command(async)]
pub fn sound() -> CommandResult<Sound> {
    system::sound().map_err(failed)
}

/// Sets how loud the computer is; more than nothing also takes the mute off.
#[tauri::command(async)]
pub fn sound_volume(level: f32) -> CommandResult<()> {
    system::set_volume(level.clamp(0.0, 1.0)).map_err(failed)
}

/// Has all sound come out of another output; how loud that one is comes back with the rest.
#[tauri::command(async)]
pub fn sound_output(id: String) -> CommandResult<Sound> {
    system::choose(&id).map_err(failed)?;
    system::sound().map_err(failed)
}

/// How loud it is, 0 to 1; none where that cannot be read.
pub fn level() -> Option<f32> {
    system::sound().ok().and_then(|sound| sound.volume)
}

/// Sets it, as `sound_volume` does.
pub fn turn(level: f32) {
    let _ = system::set_volume(level.clamp(0.0, 1.0));
}

fn failed(error: impl std::fmt::Display) -> CommandError {
    CommandError::from(format!("the computer's sound does not answer: {error}"))
}
