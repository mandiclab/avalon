//! Game artwork from Steam's local library cache, with the Steam CDN as fallback.
//!
//! Steam keeps the art it shows in its own library under
//! `appcache/librarycache`. Depending on the client version a file lives at
//! `<appid>/<file>`, in a hashed subfolder `<appid>/<hash>/<file>`, or (older
//! clients) at `<appid>_<file>` directly in the cache.

use std::{
    fs,
    path::{Path, PathBuf},
};

use avalon_core::{Artwork, Image};

// Candidate file names per kind, preferred first. Newer clients call the
// portrait cover `library_capsule.jpg`; the first name is also the CDN name.
const COVER: &[&str] = &["library_600x900.jpg", "library_capsule.jpg"];
const HERO: &[&str] = &["library_hero.jpg"];
const LOGO: &[&str] = &["logo.png"];

const CDN: &str = "https://shared.steamstatic.com/store_item_assets/steam/apps";

pub fn cache_dir(steam_root: &Path) -> PathBuf {
    steam_root.join("appcache").join("librarycache")
}

pub fn find(cache_dir: &Path, app_id: u32) -> Artwork {
    let app_dir = cache_dir.join(app_id.to_string());
    let subdirs = subdirectories(&app_dir);
    let image = |names: &[&str]| {
        let local = names.iter().find_map(|name| {
            std::iter::once(app_dir.join(name))
                .chain(subdirs.iter().map(|dir| dir.join(name)))
                .chain(std::iter::once(cache_dir.join(format!("{app_id}_{name}"))))
                .find(|path| path.is_file())
        });
        Some(match local {
            Some(path) => Image::File(path),
            None => Image::Url(format!("{CDN}/{app_id}/{}", names[0])),
        })
    };
    Artwork {
        cover: image(COVER),
        hero: image(HERO),
        logo: image(LOGO),
    }
}

fn subdirectories(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .filter_map(|entry| entry.ok())
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect()
}
