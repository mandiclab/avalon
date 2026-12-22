//! uBlock Origin Lite, as its makers publish it: fetched from their releases on
//! GitHub when the browser is first opened, checked against the fingerprint
//! GitHub gives for it, and looked for anew once a day. (The full uBlock Origin
//! no longer runs in Chromium, which the web engine is built on.)
//!
//! It stays in one folder: the web engine knows an extension by its path. So a
//! new version waits beside it until the browser is opened the next time.

use std::{
    fs,
    io::{Cursor, Read},
    path::{Path, PathBuf},
    thread,
    time::{Duration, SystemTime},
};

use serde::Deserialize;
use sha2::{Digest, Sha256};

const LATEST: &str = "https://api.github.com/repos/uBlockOrigin/uBOL-home/releases/latest";
const DOWNLOADS: &str = "https://github.com/uBlockOrigin/uBOL-home/releases/download/";
const PACKAGE: &str = ".chromium.zip";
const TIMEOUT: Duration = Duration::from_secs(60);
const LOOK_AGAIN: Duration = Duration::from_secs(24 * 60 * 60);
/// More than it ever was; what is bigger is something else.
const MAX_SIZE: u64 = 64 * 1024 * 1024;

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    digest: Option<String>,
    browser_download_url: String,
}

#[derive(Deserialize)]
struct Manifest {
    version: String,
}

pub struct Ublock {
    /// `current` is in use, `next` waits to take its place.
    dir: PathBuf,
}

impl Ublock {
    pub fn new(dir: PathBuf) -> Self {
        Self { dir }
    }

    /// The version in use, if it is there.
    pub fn version(&self) -> Option<String> {
        version_in(&self.current())
    }

    /// Its folder, ready for the web engine: fetched now if it never was, or the
    /// newer one that was waiting. Blocking; only while no page is open.
    pub fn ready(&self) -> Result<PathBuf, String> {
        let (current, next) = (self.current(), self.next());
        if version_in(&next).is_some() {
            // Still held by a browser that is closing: it waits for the next time.
            if !current.exists() || fs::remove_dir_all(&current).is_ok() {
                fs::rename(&next, &current).map_err(|e| e.to_string())?;
            }
        }
        if version_in(&current).is_none() {
            let release = latest()?;
            self.fetch(&release)?;
            let _ = fs::remove_dir_all(&current);
            fs::rename(&next, &current).map_err(|e| e.to_string())?;
            self.looked();
        } else if self.is_old() {
            let waiting = Self::new(self.dir.clone());
            thread::spawn(move || waiting.look_for_newer());
        }
        Ok(current)
    }

    fn look_for_newer(&self) {
        let Ok(release) = latest() else { return };
        if self.version().as_deref() == Some(&release.tag_name) || self.fetch(&release).is_ok() {
            self.looked();
        }
    }

    /// Puts a release into `next`, whole or not at all.
    fn fetch(&self, release: &Release) -> Result<(), String> {
        let asset = release
            .assets
            .iter()
            .find(|asset| asset.name.ends_with(PACKAGE))
            .ok_or("uBlock Origin Lite has no package for this browser")?;
        if !asset.browser_download_url.starts_with(DOWNLOADS) {
            return Err("uBlock Origin Lite is not where it should be".into());
        }
        let expected = asset
            .digest
            .as_deref()
            .and_then(|digest| digest.strip_prefix("sha256:"))
            .ok_or("uBlock Origin Lite came without its fingerprint")?;
        let package = get(&asset.browser_download_url)?;
        if !hex(&Sha256::digest(&package)).eq_ignore_ascii_case(expected) {
            return Err("uBlock Origin Lite did not arrive whole".into());
        }
        let coming = self.dir.join("coming");
        let _ = fs::remove_dir_all(&coming);
        fs::create_dir_all(&coming).map_err(|e| e.to_string())?;
        zip::ZipArchive::new(Cursor::new(package))
            .and_then(|mut archive| archive.extract(&coming))
            .map_err(|e| e.to_string())?;
        version_in(&coming).ok_or("uBlock Origin Lite's package is not an extension")?;
        let _ = fs::remove_dir_all(self.next());
        fs::rename(&coming, self.next()).map_err(|e| e.to_string())
    }

    fn current(&self) -> PathBuf {
        self.dir.join("current")
    }

    fn next(&self) -> PathBuf {
        self.dir.join("next")
    }

    /// The file has something in it: Windows leaves the time of an empty one as it
    /// was when nothing is written into it again.
    fn looked(&self) {
        let _ = fs::write(self.dir.join("looked"), "looked");
    }

    fn is_old(&self) -> bool {
        fs::metadata(self.dir.join("looked"))
            .and_then(|file| file.modified())
            .ok()
            .and_then(|at| SystemTime::now().duration_since(at).ok())
            .is_none_or(|age| age >= LOOK_AGAIN)
    }
}

fn version_in(dir: &Path) -> Option<String> {
    let manifest = fs::read(dir.join("manifest.json")).ok()?;
    let manifest: Manifest = serde_json::from_slice(&manifest).ok()?;
    Some(manifest.version)
}

fn latest() -> Result<Release, String> {
    serde_json::from_slice(&get(LATEST)?).map_err(|e| e.to_string())
}

fn get(url: &str) -> Result<Vec<u8>, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(TIMEOUT))
        .user_agent("avalon")
        .build()
        .into();
    let mut bytes = Vec::new();
    agent
        .get(url)
        .call()
        .map_err(|e| e.to_string())?
        .into_body()
        .into_reader()
        .take(MAX_SIZE)
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    Ok(bytes)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fingerprint_is_written_as_github_writes_it() {
        assert_eq!(hex(&[0, 10, 255]), "000aff");
    }

    #[test]
    fn a_folder_without_a_manifest_is_no_extension() {
        assert_eq!(version_in(Path::new("nowhere")), None);
    }
}
