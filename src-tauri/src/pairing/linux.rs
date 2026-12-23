//! Linux pairs through BlueZ, and what comes with it: `bluetoothctl`.

use std::{
    process::{Child, Command, Stdio},
    sync::Arc,
    thread,
    time::Duration,
};

use super::{Bluetooth, Look, named_as_one};

const LOOK_AT: Duration = Duration::from_secs(1);

pub fn look(look: &Arc<Look>) -> Result<(), String> {
    let mut scan: Option<Child> = None;
    while look.going() {
        let on = says(&ask(&["show"])?, "Powered", "yes");
        let bluetooth = if on { Bluetooth::On } else { Bluetooth::Off };
        if super::locked(&look.told).bluetooth != bluetooth {
            look.bluetooth(bluetooth);
        }
        let ended = scan
            .as_mut()
            .is_none_or(|scan| !matches!(scan.try_wait(), Ok(None)));
        if on && ended {
            scan = Command::new("bluetoothctl")
                .args(["--timeout", "60", "scan", "on"])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .ok();
        }
        for (address, name) in devices(&ask(&["devices"])?) {
            let about = ask(&["info", &address])?;
            // Only what is heard now has a strength; the rest is remembered from earlier.
            if !about.contains("RSSI:") || !is_controller(&about, &name) {
                continue;
            }
            let known = says(&about, "Paired", "yes");
            if !known || says(&about, "Connected", "no") {
                look.found(&address, &name, known);
            }
        }
        thread::sleep(LOOK_AT);
    }
    if let Some(mut scan) = scan {
        let _ = scan.kill();
        let _ = scan.wait();
    }
    Ok(())
}

pub fn pair(address: &str, again: bool) -> Result<(), String> {
    if again {
        ask(&["remove", address])?;
        // It is heard anew before it can be paired.
        thread::sleep(Duration::from_secs(3));
    }
    ask(&["--agent", "NoInputNoOutput", "pair", address])?;
    // Trusted, it connects by itself from now on.
    ask(&["trust", address])?;
    ask(&["connect", address])?;
    if says(&ask(&["info", address])?, "Paired", "yes") {
        Ok(())
    } else {
        Err("bluetoothctl did not pair it".to_owned())
    }
}

pub fn turn_on() -> Result<(), String> {
    if says(&ask(&["power", "on"])?, "Changing power on", "succeeded")
        || says(&ask(&["show"])?, "Powered", "yes")
    {
        Ok(())
    } else {
        Err("bluetoothctl did not do it".to_owned())
    }
}

fn ask(what: &[&str]) -> Result<String, String> {
    let answer = Command::new("bluetoothctl")
        .args(what)
        .stdin(Stdio::null())
        .output()
        .map_err(|error| format!("bluetoothctl: {error}"))?;
    Ok(String::from_utf8_lossy(&answer.stdout).into_owned())
}

/// The devices it lists: `Device AA:BB:CC:DD:EE:FF Name`.
fn devices(list: &str) -> Vec<(String, String)> {
    list.lines()
        .filter_map(|line| line.trim().strip_prefix("Device ")?.split_once(' '))
        .map(|(address, name)| (address.to_owned(), name.trim().to_owned()))
        .collect()
}

/// Whether there is a line `name: value`.
fn says(answer: &str, name: &str, value: &str) -> bool {
    answer
        .lines()
        .filter_map(|line| line.trim().strip_prefix(name))
        .any(|rest| rest.trim_start_matches(':').trim() == value)
}

fn is_controller(about: &str, name: &str) -> bool {
    says(about, "Icon", "input-gaming") || named_as_one(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_are_read() {
        let list = "Device A0:B1:C2:D3:E4:F5 DualSense Wireless Controller\nDevice 00:11:22:33:44:55 Speaker\n";
        assert_eq!(
            devices(list)[0],
            (
                "A0:B1:C2:D3:E4:F5".to_owned(),
                "DualSense Wireless Controller".to_owned()
            )
        );
        let about = "Device A0:B1:C2:D3:E4:F5 (public)\n\tName: Pad\n\tIcon: input-gaming\n\tPaired: no\n\tConnected: no\n";
        assert!(is_controller(about, "Pad"));
        assert!(says(about, "Paired", "no") && !says(about, "Paired", "yes"));
        assert!(!is_controller("\tIcon: audio-card\n", "Speaker"));
        assert!(says(
            "Changing power on succeeded",
            "Changing power on",
            "succeeded"
        ));
    }
}
