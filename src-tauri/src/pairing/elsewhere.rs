//! A Mac pairs only in its own settings: they are opened.

use std::{process::Command, sync::Arc};

use super::{Bluetooth, Look};

pub fn look(look: &Arc<Look>) -> Result<(), String> {
    turn_on()?;
    look.bluetooth(Bluetooth::Settings);
    Ok(())
}

pub fn pair(_id: &str, _again: bool) -> Result<(), String> {
    Err("it is paired in the system's settings".to_owned())
}

pub fn turn_on() -> Result<(), String> {
    Command::new("open")
        .arg("x-apple.systempreferences:com.apple.BluetoothSettings")
        .status()
        .map(drop)
        .map_err(|error| error.to_string())
}
