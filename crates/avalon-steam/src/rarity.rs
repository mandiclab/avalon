//! How rare each achievement of a game is: the share of all its players who
//! have it, from Steam's public numbers (no key, no sign-in). Asked once per
//! game per run of avalon; without the network there is simply no rarity.

use std::{
    collections::HashMap,
    sync::{Mutex, OnceLock, PoisonError},
    time::Duration,
};

use serde::Deserialize;

const URL: &str =
    "https://api.steampowered.com/ISteamUserStats/GetGlobalAchievementPercentagesForApp/v2/";
const TIMEOUT: Duration = Duration::from_secs(6);

/// Each game's rarity table, by achievement id, once asked (empty if it could not be had).
fn cache() -> &'static Mutex<HashMap<u32, HashMap<String, f32>>> {
    static CACHE: OnceLock<Mutex<HashMap<u32, HashMap<String, f32>>>> = OnceLock::new();
    CACHE.get_or_init(Mutex::default)
}

/// The share of players who have each achievement of `app_id`, in percent.
pub fn of(app_id: u32) -> HashMap<String, f32> {
    if let Some(known) = cache()
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&app_id)
    {
        return known.clone();
    }
    let found = fetch(app_id).unwrap_or_default();
    // A failed ask is only remembered when it got an answer (a game without
    // achievements); offline, the next page asks again.
    if !found.is_empty() {
        cache()
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .insert(app_id, found.clone());
    }
    found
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

fn fetch(app_id: u32) -> Option<HashMap<String, f32>> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(TIMEOUT))
        .build()
        .into();
    let text = agent
        .get(format!("{URL}?gameid={app_id}"))
        .call()
        .ok()?
        .body_mut()
        .read_to_string()
        .ok()?;
    Some(parse(&text))
}

fn parse(text: &str) -> HashMap<String, f32> {
    let Ok(answer) = serde_json::from_str::<Answer>(text) else {
        return HashMap::new();
    };
    answer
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
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_both_kinds_of_percent() {
        let text = r#"{"achievementpercentages":{"achievements":[{"name":"A","percent":"81.9"},{"name":"B","percent":4.5}]}}"#;
        let shares = parse(text);
        assert_eq!(shares["A"], 81.9);
        assert_eq!(shares["B"], 4.5);
    }
}
