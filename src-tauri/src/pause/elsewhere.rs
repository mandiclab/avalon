//! Linux and a Mac stop a program with a signal, and have it go on with
//! another. avalon does not see their windows, so the game's programs are
//! known by what Steam starts them with, or by the folder they are in.

use std::process::Command;
#[cfg(target_os = "linux")]
use std::{fs, path::Path};

use avalon_core::GameId;

pub struct Stopped(Vec<u32>);

pub fn stop(id: &GameId, _process: u32) -> Result<Stopped, String> {
    let programs = programs(id.key());
    if programs.is_empty() {
        return Err("its program was not found".to_owned());
    }
    if signal("-STOP", &programs) {
        Ok(Stopped(programs))
    } else {
        signal("-CONT", &programs);
        Err("the system does not allow it".to_owned())
    }
}

impl Drop for Stopped {
    fn drop(&mut self) {
        signal("-CONT", &self.0);
    }
}

fn signal(which: &str, programs: &[u32]) -> bool {
    Command::new("kill")
        .arg(which)
        .args(programs.iter().map(u32::to_string))
        .status()
        .is_ok_and(|status| status.success())
}

/// Steam tells everything it starts for a game which one it is.
#[cfg(target_os = "linux")]
fn programs(app_id: &str) -> Vec<u32> {
    fs::read_dir("/proc")
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| entry.file_name().to_str()?.parse().ok())
        .filter(|id: &u32| {
            fs::read(Path::new("/proc").join(id.to_string()).join("environ"))
                .is_ok_and(|with| started_for(&with, app_id))
        })
        .collect()
}

#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn started_for(environment: &[u8], app_id: &str) -> bool {
    let wanted = format!("SteamAppId={app_id}");
    environment
        .split(|byte| *byte == 0)
        .any(|one| one == wanted.as_bytes())
}

#[cfg(not(target_os = "linux"))]
fn programs(_app_id: &str) -> Vec<u32> {
    Command::new("ps")
        .args(["-axo", "pid=,command="])
        .output()
        .map(|answer| in_games_folder(&String::from_utf8_lossy(&answer.stdout)))
        .unwrap_or_default()
}

/// Of `ps`, a program a line, those that are in Steam's folder of games.
#[cfg_attr(target_os = "linux", allow(dead_code))]
fn in_games_folder(list: &str) -> Vec<u32> {
    list.lines()
        .filter(|line| line.contains("/steamapps/common/"))
        .filter_map(|line| line.split_whitespace().next()?.parse().ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_games_programs_are_known() {
        assert!(started_for(b"HOME=/x\0SteamAppId=620\0A=b", "620"));
        assert!(!started_for(b"SteamAppId=6200\0", "620"));
        let list = "  1 /sbin/launchd\n 812 /Users/x/Library/Application Support/Steam/steamapps/common/Portal 2/portal2_osx -game portal2\n";
        assert_eq!(in_games_folder(list), [812]);
    }
}
