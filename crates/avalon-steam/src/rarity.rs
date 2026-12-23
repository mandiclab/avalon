//! How rare each achievement of a game is: the share of all its players who
//! have it, from Steam's public numbers (no key, no sign-in). Kept on disk
//! ([`crate::cache`]); never asked and offline, there is simply no rarity.

use std::{collections::HashMap, time::Duration};

use serde::Deserialize;

use crate::cache::{self, Cache};

const URL: &str =
    "https://api.steampowered.com/ISteamUserStats/GetGlobalAchievementPercentagesForApp/v2/";
/// The shares move slowly.
const FRESH: Duration = Duration::from_secs(24 * 60 * 60);

/// The share of players who have each achievement of `app_id`, in percent.
pub fn of(cache: &Cache, app_id: u32) -> HashMap<String, f32> {
    cache
        .get(&name(app_id), FRESH, || {
            parse(&cache::fetch(&format!("{URL}?gameid={app_id}"))?)
        })
        .unwrap_or_default()
}

/// The same as it was last heard, without asking: empty if it never was.
pub fn known(cache: &Cache, app_id: u32) -> HashMap<String, f32> {
    cache.kept(&name(app_id)).unwrap_or_default()
}

fn name(app_id: u32) -> String {
    format!("rarity-{app_id}")
}

#[derive(Deserialize)]
struct Answer {
    achievementpercentages: Percentages,
}

#[derive(Deserialize)]
struct Percentages {
    #[serde(default)]
    achievements: Vec<Share>,
}

#[derive(Deserialize)]
struct Share {
    name: String,
    /// A number, or a number written as text (as the v2 answer has it).
    percent: serde_json::Value,
}

fn parse(text: &str) -> Option<HashMap<String, f32>> {
    let answer = serde_json::from_str::<Answer>(text).ok()?;
    let shares = answer
        .achievementpercentages
        .achievements
        .into_iter()
        .filter_map(|share| {
            let percent = match &share.percent {
                serde_json::Value::Number(number) => number.as_f64()?,
                serde_json::Value::String(text) => text.parse().ok()?,
                _ => return None,
            };
            Some((share.name, percent as f32))
        })
        .collect();
    Some(shares)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_both_kinds_of_percent() {
        let text = r#"{"achievementpercentages":{"achievements":[{"name":"A","percent":"81.9"},{"name":"B","percent":4.5}]}}"#;
        let shares = parse(text).unwrap();
        assert_eq!(shares["A"], 81.9);
        assert_eq!(shares["B"], 4.5);
    }
}
