//! Steam store data that is not on disk: gameplay screenshots, used as extra
//! backdrop images. Public endpoint, no key or sign-in needed.

use std::{
    collections::HashMap,
    sync::{Mutex, PoisonError},
    time::Duration,
};

const APP_DETAILS: &str = "https://store.steampowered.com/api/appdetails";
const TIMEOUT: Duration = Duration::from_secs(10);
/// Enough variety for a long stay on one game without flooding the cache.
const MAX_SCREENSHOTS: usize = 8;

pub struct Store {
    agent: ureq::Agent,
    /// Answers for this session, failures included, so the store is asked once per game.
    screenshots: Mutex<HashMap<u32, Vec<String>>>,
}

impl Store {
    pub fn new() -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(TIMEOUT))
            .build();
        Self {
            agent: agent.into(),
            screenshots: Mutex::default(),
        }
    }

    /// Full-size (1920x1080) screenshot URLs of the app; empty when offline or unknown.
    pub fn screenshots(&self, app_id: u32) -> Vec<String> {
        if let Some(cached) = self.cache().get(&app_id) {
            return cached.clone();
        }
        let urls = self.fetch_screenshots(app_id).unwrap_or_default();
        self.cache().insert(app_id, urls.clone());
        urls
    }

    fn fetch_screenshots(&self, app_id: u32) -> Option<Vec<String>> {
        let url = format!("{APP_DETAILS}?appids={app_id}");
        let body = self
            .agent
            .get(&url)
            .call()
            .ok()?
            .into_body()
            .read_to_string()
            .ok()?;
        Some(parse_screenshots(&body, app_id))
    }

    fn cache(&self) -> std::sync::MutexGuard<'_, HashMap<u32, Vec<String>>> {
        self.screenshots
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

/// `{"<appid>": {"success": true, "data": {"screenshots": [{"path_full": "..."}]}}}`
fn parse_screenshots(body: &str, app_id: u32) -> Vec<String> {
    let Ok(json) = serde_json::from_str::<serde_json::Value>(body) else {
        return Vec::new();
    };
    json[app_id.to_string()]["data"]["screenshots"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|shot| shot["path_full"].as_str().map(str::to_owned))
        .take(MAX_SCREENSHOTS)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_full_size_screenshots() {
        let body = r#"{"10":{"success":true,"data":{"screenshots":[
            {"id":0,"path_thumbnail":"https://x/t0.jpg","path_full":"https://x/f0.jpg"},
            {"id":1,"path_thumbnail":"https://x/t1.jpg","path_full":"https://x/f1.jpg"}]}}}"#;
        assert_eq!(
            parse_screenshots(body, 10),
            ["https://x/f0.jpg", "https://x/f1.jpg"]
        );
        assert!(parse_screenshots(r#"{"10":{"success":false}}"#, 10).is_empty());
        assert!(parse_screenshots("not json", 10).is_empty());
    }
}
