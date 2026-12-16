//! Achievements unlocked per game, from the cache the Steam client keeps for
//! its library pages: `userdata/<account>/config/librarycache/<appid>.json`.
//! Read from disk like everything else: no sign-in and no API key needed.
//!
//! Each file is a list of `[name, { data }]` pairs; the one named
//! `"achievements"` carries `nAchieved` and `nTotal`.

use std::{collections::HashMap, fs, path::Path};

use avalon_core::Achievements;
use serde::Deserialize;

use crate::kept::Kept;

/// Achievements per app id. With several Steam accounts on the computer an app
/// keeps the account that unlocked the most. Games without achievements and
/// unreadable files are left out: progress only decorates, it never blocks.
pub fn read(root: &Path, kept: &Kept<Option<Achievements>>) -> HashMap<u32, Achievements> {
    let mut found: HashMap<u32, Achievements> = HashMap::new();
    let Ok(accounts) = fs::read_dir(root.join("userdata")) else {
        return found;
    };
    for account in accounts.filter_map(|entry| entry.ok()) {
        let Ok(files) = fs::read_dir(account.path().join("config").join("librarycache")) else {
            continue;
        };
        for file in files.filter_map(|entry| entry.ok()) {
            let Some(app_id) = Path::new(&file.file_name())
                .file_stem()
                .and_then(|stem| stem.to_str()?.parse::<u32>().ok())
            else {
                continue;
            };
            let progress = kept.listed(&file, |path| Some(parse(&fs::read_to_string(path).ok()?)));
            let Some(progress) = progress.flatten() else {
                continue;
            };
            found
                .entry(app_id)
                .and_modify(|best| {
                    if progress.unlocked > best.unlocked {
                        *best = progress;
                    }
                })
                .or_insert(progress);
        }
    }
    found
}

#[derive(Deserialize)]
struct Counts {
    #[serde(rename = "nAchieved")]
    achieved: u32,
    #[serde(rename = "nTotal")]
    total: u32,
}

#[derive(Deserialize)]
struct Section {
    data: Counts,
}

/// The achievement counts in one library cache file, if the game has any.
fn parse(text: &str) -> Option<Achievements> {
    let sections: Vec<(String, serde_json::Value)> = serde_json::from_str(text).ok()?;
    let (_, value) = sections
        .into_iter()
        .find(|(name, _)| name == "achievements")?;
    let counts = serde_json::from_value::<Section>(value).ok()?.data;
    (counts.total > 0).then_some(Achievements {
        unlocked: counts.achieved.min(counts.total),
        total: counts.total,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_counts() {
        let text = r#"[["achievementmap",{"version":5,"data":"[]"}],
            ["achievements",{"version":2,"data":{"vecHighlight":[],"nTotal":51,"nAchieved":14}}]]"#;
        assert_eq!(
            parse(text),
            Some(Achievements {
                unlocked: 14,
                total: 51
            })
        );
    }

    #[test]
    fn games_without_achievements_have_none() {
        let text = r#"[["achievements",{"version":2,"data":{"nTotal":0,"nAchieved":0}}]]"#;
        assert_eq!(parse(text), None);
        assert_eq!(parse(r#"[["descriptions",{"version":1,"data":{}}]]"#), None);
    }
}
