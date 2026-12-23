//! What was asked of Steam's public pages, kept on disk: asked again only once
//! it has aged, and still there when Steam cannot be reached.

use std::{fs, path::PathBuf, time::Duration};

use serde::{Serialize, de::DeserializeOwned};

/// How long Steam is waited for.
const TIMEOUT: Duration = Duration::from_secs(6);

/// A folder of answers, one file each. Without a folder nothing is kept.
#[derive(Default)]
pub struct Cache {
    dir: Option<PathBuf>,
}

impl Cache {
    pub fn at(dir: PathBuf) -> Self {
        Self { dir: Some(dir) }
    }

    /// The answer called `name`: the kept one while it is younger than
    /// `fresh`, else a new one from `ask`, else (Steam cannot be reached) the
    /// kept one however old.
    pub fn get<T: Serialize + DeserializeOwned>(
        &self,
        name: &str,
        fresh: Duration,
        ask: impl FnOnce() -> Option<T>,
    ) -> Option<T> {
        let file = self.file(name);
        let kept = || self.kept(name);
        let young = file
            .as_ref()
            .and_then(|file| fs::metadata(file).ok()?.modified().ok()?.elapsed().ok())
            .is_some_and(|age| age < fresh);
        if young && let Some(answer) = kept() {
            return Some(answer);
        }
        let Some(answer) = ask() else {
            return kept();
        };
        // A failed write only costs asking again.
        if let (Some(dir), Some(file)) = (&self.dir, &file)
            && let Ok(text) = serde_json::to_string(&answer)
        {
            let tmp = file.with_extension(format!("{}.tmp", std::process::id()));
            let _ = fs::create_dir_all(dir)
                .and_then(|()| fs::write(&tmp, text))
                .and_then(|()| fs::rename(&tmp, file));
        }
        Some(answer)
    }

    /// The answer called `name` as it was kept, however old; nothing is asked.
    pub fn kept<T: DeserializeOwned>(&self, name: &str) -> Option<T> {
        serde_json::from_str(&fs::read_to_string(self.file(name)?).ok()?).ok()
    }

    fn file(&self, name: &str) -> Option<PathBuf> {
        Some(self.dir.as_ref()?.join(format!("{name}.json")))
    }
}

/// The text at a public address of Steam's, if it answers in time.
pub fn fetch(url: &str) -> Option<String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(TIMEOUT))
        .build()
        .into();
    agent.get(url).call().ok()?.body_mut().read_to_string().ok()
}

/// Where a public address of Steam's sends on to, without following it there.
pub fn redirect(url: &str) -> Option<String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(TIMEOUT))
        .max_redirects(0)
        .max_redirects_will_error(false)
        .build()
        .into();
    let answer = agent.get(url).call().ok()?;
    let to = answer.headers().get("location")?.to_str().ok()?;
    Some(to.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_answers_and_falls_back_to_old_ones() {
        let dir = std::env::temp_dir().join(format!("avalon-cache-{}", std::process::id()));
        let cache = Cache::at(dir.clone());
        let day = Duration::from_secs(86_400);

        assert_eq!(cache.get::<u32>("a", day, || None), None);
        assert_eq!(cache.get("a", day, || Some(1)), Some(1));
        assert_eq!(cache.get("a", day, || Some(2)), Some(1));
        assert_eq!(cache.get("a", Duration::ZERO, || Some(3)), Some(3));
        assert_eq!(cache.get::<u32>("a", Duration::ZERO, || None), Some(3));
        assert_eq!(cache.kept::<u32>("a"), Some(3));
        assert_eq!(cache.kept::<u32>("b"), None);

        fs::remove_dir_all(dir).unwrap();
    }
}
