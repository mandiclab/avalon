//! On Linux by `pactl`, which speaks to PipeWire (SteamOS and most others) and
//! to PulseAudio alike. A Mac says how loud it is through AppleScript; it has
//! no command for its outputs, so there they are not offered.

use std::process::Command;

use super::{Output, SPAN_DB, Sound};

/// What a program of the system's answers.
fn ask(program: &str, args: &[&str]) -> Result<String, String> {
    let answer = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("{program}: {e}"))?;
    if answer.status.success() {
        Ok(String::from_utf8_lossy(&answer.stdout).trim().to_owned())
    } else {
        Err(String::from_utf8_lossy(&answer.stderr).trim().to_owned())
    }
}

pub fn sound() -> Result<Sound, String> {
    if cfg!(target_os = "macos") {
        let muted = ask(
            "osascript",
            &["-e", "output muted of (get volume settings)"],
        )?;
        let level = ask(
            "osascript",
            &["-e", "output volume of (get volume settings)"],
        )?;
        let level = if muted == "true" {
            Some(0.0)
        } else {
            level.parse().ok()
        };
        return Ok(Sound {
            volume: level.map(|level: f32| level / 100.0),
            ..Sound::default()
        });
    }
    let chosen = ask("pactl", &["get-default-sink"])?;
    read(&ask("pactl", &["--format=json", "list", "sinks"])?, chosen)
}

/// What `pactl` says of the outputs.
fn read(answer: &str, chosen: String) -> Result<Sound, String> {
    let sinks: Vec<serde_json::Value> = serde_json::from_str(answer).map_err(|e| e.to_string())?;
    let text = |sink: &serde_json::Value, key: &str| sink[key].as_str().unwrap_or("").to_owned();
    let volume = sinks
        .iter()
        .find(|sink| text(sink, "name") == chosen)
        .and_then(|sink| {
            if sink["mute"].as_bool() == Some(true) {
                return Some(0.0);
            }
            let side = sink["volume"].as_object()?.values().next()?;
            let percent: f32 = side["value_percent"]
                .as_str()?
                .trim_end_matches('%')
                .parse()
                .ok()?;
            // It may have been set louder than the whole.
            Some(level_of(percent))
        });
    Ok(Sound {
        volume,
        outputs: sinks
            .iter()
            .map(|sink| Output {
                id: text(sink, "name"),
                name: text(sink, "description"),
            })
            .collect(),
        chosen: Some(chosen),
    })
}

/// PulseAudio's percents are cube roots of the gain: 60 dB for ten times as many.
fn percent_of(level: f32) -> f32 {
    if level <= 0.0 {
        return 0.0;
    }
    100.0 * 10f32.powf((level - 1.0) * SPAN_DB / 60.0)
}

fn level_of(percent: f32) -> f32 {
    if percent <= 0.0 {
        return 0.0;
    }
    (1.0 + 60.0 * (percent / 100.0).log10() / SPAN_DB).clamp(0.0, 1.0)
}

pub fn set_volume(level: f32) -> Result<(), String> {
    if cfg!(target_os = "macos") {
        let percent = (level * 100.0).round();
        let set = format!(
            "set volume output volume {percent} output muted {}",
            level == 0.0
        );
        return ask("osascript", &["-e", &set]).map(drop);
    }
    let percent = percent_of(level).round();
    const IN_USE: &str = "@DEFAULT_SINK@";
    ask(
        "pactl",
        &["set-sink-volume", IN_USE, &format!("{percent}%")],
    )?;
    if level > 0.0 {
        ask("pactl", &["set-sink-mute", IN_USE, "0"])?;
    }
    Ok(())
}

pub fn choose(id: &str) -> Result<(), String> {
    ask("pactl", &["set-default-sink", id]).map(drop)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_pactl_says() {
        let answer = r#"[
            {"index":1,"name":"hdmi","description":"The TV","mute":false,
             "volume":{"front-left":{"value":26214,"value_percent":"40%","db":"-23.88 dB"}}},
            {"index":2,"name":"usb","description":"Headphones","mute":true,"volume":{}}
        ]"#;
        let sound = read(answer, "hdmi".into()).unwrap();
        assert_eq!(sound.volume, Some(level_of(40.0)));
        for step in 0..=20 {
            let level = step as f32 / 20.0;
            assert!((level_of(percent_of(level).round()) - level).abs() < 0.025);
        }
        assert_eq!(sound.outputs[1].name, "Headphones");
        assert_eq!(read(answer, "usb".into()).unwrap().volume, Some(0.0));
    }
}
