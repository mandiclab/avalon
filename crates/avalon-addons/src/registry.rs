use std::{
    collections::BTreeMap,
    fs,
    path::{Component, Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{Error, Manifest, Result};

/// An installed addon, as the addon manager shows it.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Addon {
    #[serde(flatten)]
    pub manifest: Manifest,
    pub enabled: bool,
    /// It has code to run; one that only brings shelf themes has none.
    pub runs: bool,
    /// The value of each of its settings: the user's, or the default.
    pub values: BTreeMap<String, Value>,
    /// Its folder on disk.
    pub path: PathBuf,
    /// Run from where it is being made, not from a copy (for addon makers).
    pub linked: bool,
    /// Comes with avalon: it is switched off, not uninstalled.
    pub built_in: bool,
}

/// An addon that comes with avalon.
pub struct BuiltIn {
    pub id: String,
    /// Everything avalon brings of it, by its path inside the addon.
    pub files: Vec<(PathBuf, &'static [u8])>,
}

/// The installed addons. Installed copies live in `<data>/addons/<id>`; the
/// list, with each one's on/off switch, is saved in `<data>/addons.json`.
pub struct Addons {
    dir: PathBuf,
    file: PathBuf,
    entries: Vec<Entry>,
    built_in: Vec<BuiltIn>,
}

/// On-disk format. `version` leaves room for future migrations.
#[derive(Serialize, Deserialize)]
struct RegistryFile {
    version: u32,
    addons: Vec<Entry>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Entry {
    id: String,
    enabled: bool,
    /// Only for linked addons: the folder they are made in.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    linked: Option<PathBuf>,
    /// The settings the user changed (see `Manifest::settings`).
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    settings: BTreeMap<String, Value>,
}

const FORMAT_VERSION: u32 = 1;

impl Addons {
    /// Loads the list from `data_dir`, or starts empty.
    pub fn load(data_dir: &Path) -> Result<Self> {
        let file = data_dir.join("addons.json");
        let entries = match fs::read_to_string(&file) {
            Ok(text) => {
                let saved: RegistryFile =
                    serde_json::from_str(&text).map_err(|e| Error::parse(&file, e))?;
                saved.addons
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(e) => return Err(Error::io(&file, e)),
        };
        let mut addons = Self {
            dir: data_dir.join("addons"),
            file,
            entries,
            built_in: Vec::new(),
        };
        addons.follow_renamed()?;
        Ok(addons)
    }

    /// Lays out the addons that come with avalon, each like any installed copy:
    /// in a folder of its own, where the user may put files too. A new one is
    /// switched on, and one from an older avalon gets its new files; what else
    /// is in its folder is never touched. One linked by its maker stays that.
    pub fn bring(&mut self, built_in: Vec<BuiltIn>) -> Result<()> {
        self.built_in = built_in;
        let mut new = Vec::new();
        for addon in &self.built_in {
            let entry = self.entry(&addon.id);
            if entry.is_some_and(|entry| entry.linked.is_some()) {
                continue;
            }
            lay_out(addon, &self.dir.join(&addon.id))?;
            if entry.is_none() {
                new.push(Entry {
                    id: addon.id.clone(),
                    enabled: true,
                    linked: None,
                    settings: BTreeMap::new(),
                });
            }
        }
        if new.is_empty() {
            return Ok(());
        }
        // Ahead of those the user installs.
        self.entries.splice(0..0, new);
        self.save()
    }

    /// Comes with avalon, and is not linked to where it is being made.
    fn is_built_in(&self, entry: &Entry) -> bool {
        entry.linked.is_none() && self.built_in.iter().any(|addon| addon.id == entry.id)
    }

    /// A linked addon whose maker changed its id since it was linked keeps its
    /// place, switch and settings under the new id.
    fn follow_renamed(&mut self) -> Result<()> {
        let mut renamed = false;
        for entry in &mut self.entries {
            let Some(folder) = &entry.linked else {
                continue;
            };
            let Ok(manifest) = Manifest::read(folder) else {
                continue;
            };
            if manifest.id != entry.id {
                entry.id = manifest.id;
                renamed = true;
            }
        }
        if renamed {
            self.save()?;
        }
        Ok(())
    }

    /// Every installed addon whose folder is still readable, in install order.
    pub fn list(&self) -> Vec<Addon> {
        self.entries
            .iter()
            .filter_map(|entry| {
                let path = self.folder(entry);
                let manifest = Manifest::read(&path).ok()?;
                // A saved value the addon no longer takes falls back to its default.
                let values = manifest
                    .settings
                    .iter()
                    .map(|setting| {
                        let value = entry
                            .settings
                            .get(&setting.id)
                            .filter(|value| setting.accepts(value))
                            .cloned()
                            .unwrap_or_else(|| setting.default_value());
                        (setting.id.clone(), value)
                    })
                    .collect();
                Some(Addon {
                    runs: path.join(&manifest.main).is_file(),
                    manifest,
                    enabled: entry.enabled,
                    values,
                    path,
                    linked: entry.linked.is_some(),
                    built_in: self.is_built_in(entry),
                })
            })
            .collect()
    }

    /// Copies the addon in `from` into avalon and switches it on.
    pub fn install(&mut self, from: &Path) -> Result<Addon> {
        let manifest = Manifest::read(from)?;
        if self.entry(&manifest.id).is_some() {
            return Err(Error::AlreadyInstalled(manifest.id));
        }
        let target = self.dir.join(&manifest.id);
        if target.exists() {
            fs::remove_dir_all(&target).map_err(|e| Error::io(&target, e))?;
        }
        copy_dir(from, &target)?;
        self.add(Entry {
            id: manifest.id,
            enabled: true,
            linked: None,
            settings: BTreeMap::new(),
        })
    }

    /// Runs the addon straight from `from`, where it is being made, so every
    /// change shows on the next start. Switched on; linking it again (even
    /// under a new id) keeps its settings.
    pub fn link(&mut self, from: &Path) -> Result<Addon> {
        let manifest = Manifest::read(from)?;
        let same = |entry: &Entry| entry.id == manifest.id || entry.linked.as_deref() == Some(from);
        let settings = self
            .entries
            .iter()
            .find(|entry| same(entry))
            .map(|entry| entry.settings.clone())
            .unwrap_or_default();
        self.entries.retain(|entry| !same(entry));
        self.add(Entry {
            id: manifest.id,
            enabled: true,
            linked: Some(from.to_path_buf()),
            settings,
        })
    }

    /// Sets one of an addon's settings, if it has it and `value` fits it.
    pub fn set_setting(&mut self, id: &str, setting: &str, value: Value) -> Result<()> {
        let manifest = Manifest::read(&self.path(id)?)?;
        let fits = manifest
            .settings
            .iter()
            .any(|known| known.id == setting && known.accepts(&value));
        if !fits {
            return Err(Error::InvalidSetting {
                addon: id.to_owned(),
                setting: setting.to_owned(),
            });
        }
        let entry = self
            .entries
            .iter_mut()
            .find(|entry| entry.id == id)
            .ok_or_else(|| Error::Unknown(id.to_owned()))?;
        entry.settings.insert(setting.to_owned(), value);
        self.save()
    }

    pub fn set_enabled(&mut self, id: &str, enabled: bool) -> Result<()> {
        let entry = self
            .entries
            .iter_mut()
            .find(|entry| entry.id == id)
            .ok_or_else(|| Error::Unknown(id.to_owned()))?;
        entry.enabled = enabled;
        self.save()
    }

    /// Removes the addon, and its copy with everything in it. A linked
    /// addon's own folder is never touched. One that comes with avalon stays;
    /// linked, it is again the one avalon brings.
    pub fn uninstall(&mut self, id: &str) -> Result<()> {
        let entry = self
            .entry(id)
            .cloned()
            .ok_or_else(|| Error::Unknown(id.to_owned()))?;
        if self.is_built_in(&entry) {
            return Err(Error::BuiltIn(id.to_owned()));
        }
        if entry.linked.is_none() {
            let path = self.folder(&entry);
            if path.exists() {
                fs::remove_dir_all(&path).map_err(|e| Error::io(&path, e))?;
            }
        }
        self.entries.retain(|other| other.id != id);
        self.save()?;
        let built_in = std::mem::take(&mut self.built_in);
        self.bring(built_in)
    }

    /// The folder of an installed addon.
    pub fn path(&self, id: &str) -> Result<PathBuf> {
        self.entry(id)
            .map(|entry| self.folder(entry))
            .ok_or_else(|| Error::Unknown(id.to_owned()))
    }

    /// The file at `relative` inside an addon, refusing anything that would
    /// reach outside its folder.
    pub fn file(&self, id: &str, relative: &str) -> Result<PathBuf> {
        let root = self.path(id)?;
        let relative = Path::new(relative);
        if relative
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
        {
            return Err(Error::Unknown(format!("{id}/{}", relative.display())));
        }
        Ok(root.join(relative))
    }

    /// Names of the files in an addon's sub-folder, sorted.
    pub fn files(&self, id: &str, relative: &str) -> Result<Vec<String>> {
        self.names(id, relative, |path| path.is_file())
    }

    /// Names of the folders in an addon's sub-folder, sorted.
    pub fn folders(&self, id: &str, relative: &str) -> Result<Vec<String>> {
        self.names(id, relative, |path| path.is_dir())
    }

    /// Makes a folder inside an addon (with any missing above it), refusing
    /// anything that would reach outside its folder. Already there: nothing to do.
    pub fn make_folder(&self, id: &str, relative: &str) -> Result<()> {
        let dir = self.file(id, relative)?;
        fs::create_dir_all(&dir).map_err(|e| Error::io(&dir, e))
    }

    /// Names of what is in an addon's sub-folder and passes `keep`, sorted;
    /// none if the folder does not exist.
    fn names(&self, id: &str, relative: &str, keep: fn(&Path) -> bool) -> Result<Vec<String>> {
        let dir = if relative.is_empty() {
            self.path(id)?
        } else {
            self.file(id, relative)?
        };
        let Ok(entries) = fs::read_dir(&dir) else {
            return Ok(Vec::new());
        };
        let mut names: Vec<String> = entries
            .filter_map(|entry| entry.ok())
            .filter(|entry| keep(&entry.path()))
            .filter_map(|entry| entry.file_name().into_string().ok())
            .collect();
        names.sort();
        Ok(names)
    }

    fn add(&mut self, entry: Entry) -> Result<Addon> {
        let id = entry.id.clone();
        self.entries.push(entry);
        self.save()?;
        self.list()
            .into_iter()
            .find(|addon| addon.manifest.id == id)
            .ok_or(Error::Unknown(id))
    }

    fn entry(&self, id: &str) -> Option<&Entry> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    fn folder(&self, entry: &Entry) -> PathBuf {
        entry
            .linked
            .clone()
            .unwrap_or_else(|| self.dir.join(&entry.id))
    }

    /// Writes atomically: a crash mid-write never leaves a broken list.
    fn save(&self) -> Result<()> {
        if let Some(dir) = self.file.parent() {
            fs::create_dir_all(dir).map_err(|e| Error::io(dir, e))?;
        }
        let saved = RegistryFile {
            version: FORMAT_VERSION,
            addons: self.entries.clone(),
        };
        let text = serde_json::to_string_pretty(&saved).map_err(|e| Error::parse(&self.file, e))?;
        let temp = self.file.with_extension("json.tmp");
        fs::write(&temp, text).map_err(|e| Error::io(&temp, e))?;
        fs::rename(&temp, &self.file).map_err(|e| Error::io(&self.file, e))
    }
}

/// Writes the files of `addon` that are not in `dir` yet, or are others there.
fn lay_out(addon: &BuiltIn, dir: &Path) -> Result<()> {
    for (file, bytes) in &addon.files {
        let target = dir.join(file);
        if fs::read(&target).is_ok_and(|there| there == *bytes) {
            continue;
        }
        if let Some(parent) = target.parent() {
            fs::create_dir_all(parent).map_err(|e| Error::io(parent, e))?;
        }
        fs::write(&target, bytes).map_err(|e| Error::io(&target, e))?;
    }
    Ok(())
}

fn copy_dir(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to).map_err(|e| Error::io(to, e))?;
    for entry in fs::read_dir(from).map_err(|e| Error::io(from, e))? {
        let entry = entry.map_err(|e| Error::io(from, e))?;
        let source = entry.path();
        let target = to.join(entry.file_name());
        if source.is_dir() {
            copy_dir(&source, &target)?;
        } else {
            fs::copy(&source, &target).map_err(|e| Error::io(&source, e))?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn addon_folder(root: &Path, id: &str) -> PathBuf {
        let dir = root.join(format!("source-{id}"));
        fs::create_dir_all(dir.join("songs")).unwrap();
        fs::write(
            dir.join("addon.json"),
            format!(r#"{{ "id": "{id}", "name": "Test", "version": "1.0.0", "author": "Me" }}"#),
        )
        .unwrap();
        fs::write(dir.join("main.js"), "").unwrap();
        fs::write(dir.join("songs").join("b.flac"), "").unwrap();
        fs::write(dir.join("songs").join("a.mp3"), "").unwrap();
        dir
    }

    #[test]
    fn installs_switches_and_uninstalls() {
        let root = std::env::temp_dir().join(format!("avalon-addons-{}", std::process::id()));
        let data = root.join("data");
        let source = addon_folder(&root, "test-addon");

        let mut addons = Addons::load(&data).unwrap();
        let addon = addons.install(&source).unwrap();
        assert!(addon.enabled);
        assert_eq!(addon.manifest.main, "main.js");
        assert!(matches!(
            addons.install(&source),
            Err(Error::AlreadyInstalled(_))
        ));
        assert_eq!(
            addons.files("test-addon", "songs").unwrap(),
            ["a.mp3", "b.flac"]
        );
        assert!(addons.file("test-addon", "../escape").is_err());

        addons.set_enabled("test-addon", false).unwrap();
        let reloaded = Addons::load(&data).unwrap();
        assert!(!reloaded.list()[0].enabled);

        addons.uninstall("test-addon").unwrap();
        assert!(addons.list().is_empty());
        assert!(!data.join("addons").join("test-addon").exists());
        assert!(source.exists());

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn keeps_settings_and_lists_folders() {
        let root = std::env::temp_dir().join(format!("avalon-addons-set-{}", std::process::id()));
        let source = addon_folder(&root, "tuned");
        fs::write(
            source.join("addon.json"),
            r#"{ "id": "tuned", "name": "Test", "version": "1.0.0", "author": "Me",
                 "settings": [{ "id": "shuffle", "name": "Shuffle", "type": "toggle" }] }"#,
        )
        .unwrap();
        fs::create_dir_all(source.join("songs").join("Game")).unwrap();
        let data = root.join("data");
        let mut addons = Addons::load(&data).unwrap();
        addons.link(&source).unwrap();

        assert_eq!(addons.list()[0].values["shuffle"], Value::Bool(false));
        assert!(addons.set_setting("tuned", "shuffle", Value::from(1)).is_err());
        assert!(addons.set_setting("tuned", "volume", Value::Bool(true)).is_err());
        addons.set_setting("tuned", "shuffle", Value::Bool(true)).unwrap();
        addons.link(&source).unwrap();
        let reloaded = Addons::load(&data).unwrap();
        assert_eq!(reloaded.list()[0].values["shuffle"], Value::Bool(true));
        assert_eq!(addons.folders("tuned", "songs").unwrap(), ["Game"]);
        assert_eq!(addons.files("tuned", "songs").unwrap(), ["a.mp3", "b.flac"]);
        addons.make_folder("tuned", "songs/Other Game/theme").unwrap();
        addons.make_folder("tuned", "songs/Other Game/theme").unwrap();
        assert_eq!(addons.folders("tuned", "songs").unwrap(), ["Game", "Other Game"]);
        assert!(addons.make_folder("tuned", "../outside").is_err());
        assert!(!root.join("outside").exists());

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn reads_shelf_themes() {
        let root = std::env::temp_dir().join(format!("avalon-addons-theme-{}", std::process::id()));
        let source = root.join("pack");
        fs::create_dir_all(&source).unwrap();
        let write = |themes: &str| {
            fs::write(
                source.join("addon.json"),
                format!(
                    r#"{{ "id": "pack", "name": "Pack", "version": "1.0.0", "author": "Me", "shelfThemes": [{themes}] }}"#
                ),
            )
            .unwrap();
        };
        write(
            r#"{ "id": "box", "name": "Box", "scene": "box.html",
                 "case": { "width": 130, "height": 190, "depth": 14, "art": [0, 20, 130, 170],
                           "disc": { "diameter": 120, "center": [65, 95] } } }"#,
        );
        let mut addons = Addons::load(&root.join("data")).unwrap();
        let addon = addons.link(&source).unwrap();
        assert!(!addon.runs); // no main.js
        let theme = &addon.manifest.shelf_themes[0];
        assert_eq!(theme.art, 1.0);
        assert_eq!(theme.case.as_ref().unwrap().size, 1.0);

        write(r#"{ "id": "Not valid", "name": "Box" }"#);
        assert!(addons.link(&source).is_err());

        fs::remove_dir_all(root).unwrap();
    }

    fn built_in(manifest: &'static str) -> Vec<BuiltIn> {
        let files = vec![(PathBuf::from("addon.json"), manifest.as_bytes()), (PathBuf::from("icons/one.svg"), b"<svg/>".as_slice())];
        vec![BuiltIn { id: "own".to_owned(), files }]
    }

    #[test]
    fn brings_its_own_and_keeps_what_the_user_put_there() {
        const FIRST: &str = r#"{ "id": "own", "name": "Own", "version": "1.0.0", "author": "Us" }"#;
        const SECOND: &str = r#"{ "id": "own", "name": "Own", "version": "1.1.0", "author": "Us" }"#;
        let root = std::env::temp_dir().join(format!("avalon-addons-own-{}", std::process::id()));
        let data = root.join("data");
        let source = addon_folder(&root, "theirs");

        let mut addons = Addons::load(&data).unwrap();
        addons.install(&source).unwrap();
        addons.bring(built_in(FIRST)).unwrap();
        let own = &addons.list()[0];
        assert!(own.enabled && own.built_in);
        assert!(!addons.list()[1].built_in);
        assert!(matches!(addons.uninstall("own"), Err(Error::BuiltIn(_))));
        addons.make_folder("own", "music/Game").unwrap();
        let song = data.join("addons/own/music/Game/song.mp3");
        fs::write(&song, "la").unwrap();
        addons.set_enabled("own", false).unwrap();

        // A newer avalon: its new files, the user's songs and switch as they were.
        let mut addons = Addons::load(&data).unwrap();
        addons.bring(built_in(SECOND)).unwrap();
        let list = addons.list();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].manifest.version, "1.1.0");
        assert!(!list[0].enabled);
        assert_eq!(fs::read_to_string(&song).unwrap(), "la");

        // Linked by its maker it is theirs; unlinked, avalon's again.
        let making = addon_folder(&root, "own");
        addons.link(&making).unwrap();
        addons.bring(built_in(SECOND)).unwrap();
        assert!(addons.list().iter().any(|addon| addon.linked && !addon.built_in));
        addons.uninstall("own").unwrap();
        assert!(addons.list()[0].built_in);
        assert!(making.exists() && song.exists());

        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn linked_addons_stay_where_they_are() {
        let root = std::env::temp_dir().join(format!("avalon-addons-link-{}", std::process::id()));
        let source = addon_folder(&root, "linked");
        let mut addons = Addons::load(&root.join("data")).unwrap();

        let addon = addons.link(&source).unwrap();
        assert!(addon.linked);
        assert_eq!(addon.path, source);
        // Its maker gives it a new id: it follows, once and for all.
        fs::write(
            source.join("addon.json"),
            r#"{ "id": "renamed", "name": "Test", "version": "1.0.0", "author": "Me" }"#,
        )
        .unwrap();
        let mut addons = Addons::load(&root.join("data")).unwrap();
        assert_eq!(addons.list()[0].manifest.id, "renamed");
        addons.link(&source).unwrap();
        assert_eq!(addons.list().len(), 1);
        addons.uninstall("renamed").unwrap();
        assert!(source.join("addon.json").exists());

        fs::remove_dir_all(root).unwrap();
    }
}
