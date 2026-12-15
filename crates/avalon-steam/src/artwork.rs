//! Game artwork from Steam's local library cache and the Steam CDN.
//!
//! Steam keeps the art it shows in its own library under
//! `appcache/librarycache`. Depending on the client version a file lives at
//! `<appid>/<file>`, in a hashed subfolder `<appid>/<hash>/<file>`, or (older
//! clients) at `<appid>_<file>` directly in the cache.
//!
//! The local hero is only 1920x620, too soft when stretched over a TV, so the
//! CDN's 3840x1240 version comes first; the local file covers offline use.

use std::{
    fs,
    path::{Path, PathBuf},
};

use avalon_core::{Artwork, Image};

const CDN: &str = "https://shared.steamstatic.com/store_item_assets/steam/apps";

/// Where one kind of art can be found, in order of preference.
struct Kind {
    /// Higher resolution CDN-only file, tried before anything local.
    remote_hd: Option<&'static str>,
    /// Local file names; the first is also the standard CDN name.
    names: &'static [&'static str],
}

// Newer clients call the portrait cover `library_capsule.jpg`.
const COVER: Kind = Kind {
    remote_hd: None,
    names: &["library_600x900.jpg", "library_capsule.jpg"],
};
const HERO: Kind = Kind {
    remote_hd: Some("library_hero_2x.jpg"),
    names: &["library_hero.jpg"],
};
const LOGO: Kind = Kind {
    remote_hd: None,
    names: &["logo.png"],
};

pub fn cache_dir(steam_root: &Path) -> PathBuf {
    steam_root.join("appcache").join("librarycache")
}

pub fn find(cache_dir: &Path, app_id: u32) -> Artwork {
    let app_dir = cache_dir.join(app_id.to_string());
    let subdirs = subdirectories(&app_dir);

    let candidates = |kind: &Kind| {
        let local = kind.names.iter().find_map(|name| {
            std::iter::once(app_dir.join(name))
                .chain(subdirs.iter().map(|dir| dir.join(name)))
                .chain(std::iter::once(cache_dir.join(format!("{app_id}_{name}"))))
                .find(|path| path.is_file())
        });
        // Art that the client keeps in a hashed folder is the current version;
        // the CDN serves that same version under the same hash.
        let version = local
            .as_deref()
            .and_then(|path| asset_version(&app_dir, path))
            .map(str::to_owned);
        let cdn = |name: &str| {
            Image::Url(match &version {
                Some(version) => format!("{CDN}/{app_id}/{version}/{name}"),
                None => format!("{CDN}/{app_id}/{name}"),
            })
        };
        kind.remote_hd
            .map(cdn)
            .into_iter()
            .chain(Some(local.map_or_else(|| cdn(kind.names[0]), Image::File)))
            .collect()
    };

    Artwork {
        cover: candidates(&COVER),
        hero: candidates(&HERO),
        logo: candidates(&LOGO),
        custom: false,
    }
}

/// Art the user set themselves in Steam (Set custom artwork), kept per account
/// in `userdata/<account>/config/grid`: `<appid>p` is the cover, `<appid>_hero`
/// the background, `<appid>_logo` the logo. It comes before everything else.
pub fn with_custom(mut artwork: Artwork, grid_dir: &Path, app_id: u32) -> Artwork {
    let custom = |suffix: &str| {
        ["png", "jpg", "jpeg", "webp"]
            .iter()
            .map(|extension| grid_dir.join(format!("{app_id}{suffix}.{extension}")))
            .find(|path| path.is_file())
            .map(Image::File)
    };
    for (images, suffix) in [
        (&mut artwork.cover, "p"),
        (&mut artwork.hero, "_hero"),
        (&mut artwork.logo, "_logo"),
    ] {
        if let Some(image) = custom(suffix) {
            images.insert(0, image);
        }
    }
    artwork
}

/// Name of the hashed folder `<appid>/<hash>/` holding `file`, if it is in one.
fn asset_version<'a>(app_dir: &Path, file: &'a Path) -> Option<&'a str> {
    let folder = file.parent()?;
    (folder.parent()? == app_dir)
        .then(|| folder.file_name()?.to_str())
        .flatten()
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
