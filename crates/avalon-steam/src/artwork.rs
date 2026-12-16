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
    collections::HashSet,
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

/// What is in a folder, listed once: asking the disk for each picture's file by
/// its name, for every game, takes many times longer.
struct Folder {
    path: PathBuf,
    files: HashSet<String>,
    folders: Vec<String>,
}

impl Folder {
    /// An empty one if it is not there.
    fn list(path: PathBuf) -> Self {
        let (mut files, mut folders) = (HashSet::new(), Vec::new());
        for entry in fs::read_dir(&path).into_iter().flatten().flatten() {
            let (Ok(kind), Ok(name)) = (entry.file_type(), entry.file_name().into_string()) else {
                continue;
            };
            if kind.is_dir() || (kind.is_symlink() && entry.path().is_dir()) {
                folders.push(name);
            } else {
                files.insert(name);
            }
        }
        Self {
            path,
            files,
            folders,
        }
    }

    fn file(&self, name: &str) -> Option<PathBuf> {
        self.files.contains(name).then(|| self.path.join(name))
    }
}

pub fn cache_dir(steam_root: &Path) -> PathBuf {
    steam_root.join("appcache").join("librarycache")
}

/// The art Steam has on this computer.
pub struct Cached(Folder);

impl Cached {
    /// The library cache as it is now.
    pub fn list(steam_root: &Path) -> Self {
        Self(Folder::list(cache_dir(steam_root)))
    }

    /// App ids that have a folder in it.
    pub fn app_ids(&self) -> impl Iterator<Item = u32> {
        self.0.folders.iter().filter_map(|name| name.parse().ok())
    }

    pub fn find(&self, app_id: u32) -> Artwork {
        let app = Folder::list(self.0.path.join(app_id.to_string()));
        let hashed: Vec<Folder> = app
            .folders
            .iter()
            .map(|name| Folder::list(app.path.join(name)))
            .collect();

        let candidates = |kind: &Kind| {
            let local = kind.names.iter().find_map(|name| {
                app.file(name)
                    .or_else(|| hashed.iter().find_map(|folder| folder.file(name)))
                    .or_else(|| self.0.file(&format!("{app_id}_{name}")))
            });
            // Art that the client keeps in a hashed folder is the current version;
            // the CDN serves that same version under the same hash.
            let version = local
                .as_deref()
                .and_then(|path| asset_version(&app.path, path))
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
}

/// Art the user set themselves in Steam (Set custom artwork), kept per account
/// in `userdata/<account>/config/grid`: `<appid>p` is the cover, `<appid>_hero`
/// the background, `<appid>_logo` the logo.
pub struct Custom(Folder);

impl Custom {
    pub fn list(grid_dir: PathBuf) -> Self {
        Self(Folder::list(grid_dir))
    }

    /// Puts the user's art before everything else, wherever they set some.
    pub fn dress(&self, artwork: &mut Artwork, app_id: u32) {
        for (images, suffix) in [
            (&mut artwork.cover, "p"),
            (&mut artwork.hero, "_hero"),
            (&mut artwork.logo, "_logo"),
        ] {
            let own = ["png", "jpg", "jpeg", "webp"]
                .iter()
                .find_map(|extension| self.0.file(&format!("{app_id}{suffix}.{extension}")));
            if let Some(own) = own {
                images.insert(0, Image::File(own));
            }
        }
    }
}

/// Name of the hashed folder `<appid>/<hash>/` holding `file`, if it is in one.
fn asset_version<'a>(app_dir: &Path, file: &'a Path) -> Option<&'a str> {
    let folder = file.parent()?;
    (folder.parent()? == app_dir)
        .then(|| folder.file_name()?.to_str())
        .flatten()
}
