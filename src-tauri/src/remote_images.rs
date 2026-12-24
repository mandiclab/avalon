//! The `remote` URI scheme: remote artwork, downloaded once and served from
//! disk afterwards, so the launcher stays fast and works offline.
//!
//! The UI asks for `remote://localhost/<percent-encoded https URL>`
//! (`http://remote.localhost/...` on Windows), built by `convertFileSrc(url, "remote")`.

use std::{
    collections::HashSet,
    fs,
    path::PathBuf,
    sync::{Mutex, PoisonError},
    time::Duration,
};

use percent_encoding::percent_decode_str;
use tauri::http::{Response, StatusCode, Uri, header};

pub const SCHEME: &str = "remote";

const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(15);

pub struct RemoteImages {
    dir: PathBuf,
    agent: ureq::Agent,
    /// URLs that failed this session (missing art, offline), not retried until restart.
    failed: Mutex<HashSet<String>>,
}

impl RemoteImages {
    pub fn new(dir: PathBuf) -> Self {
        let agent = ureq::Agent::config_builder()
            .timeout_global(Some(DOWNLOAD_TIMEOUT))
            .build();
        Self {
            dir,
            agent: agent.into(),
            failed: Mutex::default(),
        }
    }

    /// Answers one protocol request. Blocking: call it off the main thread.
    pub fn respond(&self, uri: &Uri) -> Response<Vec<u8>> {
        let url = percent_decode_str(uri.path().trim_start_matches('/')).decode_utf8_lossy();
        match self.get(&url) {
            Some(bytes) => Response::builder()
                .header(header::CONTENT_TYPE, content_type(&url))
                .header(header::CACHE_CONTROL, "max-age=31536000, immutable")
                // avalon reads some of them, to draw them in one colour.
                .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
                .body(bytes),
            None => Response::builder()
                .status(StatusCode::NOT_FOUND)
                .body(Vec::new()),
        }
        .expect("static response parts are valid")
    }

    fn get(&self, url: &str) -> Option<Vec<u8>> {
        if !url.starts_with("https://") {
            return None;
        }
        let path = self.dir.join(cache_file_name(url));
        if let Ok(bytes) = fs::read(&path) {
            return Some(bytes);
        }
        if self.failed().contains(url) {
            return None;
        }
        match self.download(url) {
            Ok(bytes) => {
                // A failed cache write only costs a re-download next time.
                let _ = self.store(&path, &bytes);
                Some(bytes)
            }
            Err(_) => {
                self.failed().insert(url.to_owned());
                None
            }
        }
    }

    fn download(&self, url: &str) -> Result<Vec<u8>, ureq::Error> {
        self.agent.get(url).call()?.into_body().read_to_vec()
    }

    /// Writes atomically, so a half-downloaded file is never served.
    fn store(&self, path: &PathBuf, bytes: &[u8]) -> std::io::Result<()> {
        fs::create_dir_all(&self.dir)?;
        let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&tmp, bytes)?;
        fs::rename(&tmp, path)
    }

    fn failed(&self) -> std::sync::MutexGuard<'_, HashSet<String>> {
        self.failed.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Stable, filesystem-safe name: FNV-1a hash of the URL plus its extension.
pub fn cache_file_name(url: &str) -> String {
    let hash = url.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}.{}", extension(url))
}

fn extension(url: &str) -> &str {
    let path = url.split_once('?').map_or(url, |(path, _query)| path);
    path.rsplit_once('.')
        .map(|(_, ext)| ext)
        .filter(|ext| ext.len() <= 4 && ext.chars().all(|c| c.is_ascii_alphanumeric()))
        .unwrap_or("img")
}

fn content_type(url: &str) -> &'static str {
    match extension(url) {
        "png" => "image/png",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "ico" => "image/x-icon",
        _ => "image/jpeg",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cache_names_are_stable_and_keep_the_extension() {
        let url = "https://example.com/apps/10/library_hero_2x.jpg";
        assert_eq!(cache_file_name(url), cache_file_name(url));
        assert!(cache_file_name(url).ends_with(".jpg"));
        assert_ne!(
            cache_file_name(url),
            cache_file_name("https://example.com/other.jpg")
        );
    }
}
