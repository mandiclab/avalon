use std::{collections::BTreeMap, fs, path::Path};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::{Error, Result, ShelfTheme};

/// The file every addon has at the top of its folder.
pub const MANIFEST_FILE: &str = "addon.json";

/// What an addon says about itself, from its `addon.json`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    /// Stable, unique name: lowercase letters, digits and dashes (`my-addon`).
    pub id: String,
    /// Shown in the addon manager.
    pub name: String,
    pub version: String,
    /// Who made it.
    pub author: String,
    /// One or two sentences on what it does.
    #[serde(default)]
    pub description: String,
    /// Square picture (`icon.png`), relative to the addon folder.
    #[serde(default)]
    pub icon: Option<String>,
    /// Wide picture behind the addon's row (`banner.png`, 4:1).
    #[serde(default)]
    pub banner: Option<String>,
    /// The script avalon runs, relative to the addon folder.
    #[serde(default = "default_main")]
    pub main: String,
    /// What the user can set, shown in the addon's options menu.
    #[serde(default)]
    pub settings: Vec<Setting>,
    /// Themes it brings for the shelves on Home.
    #[serde(default)]
    pub shelf_themes: Vec<ShelfTheme>,
    /// What it brings for the quiet screen to show.
    #[serde(default)]
    pub savers: Vec<Saver>,
    /// What it says in other languages, by their codes (`sr`).
    #[serde(default)]
    pub languages: BTreeMap<String, Words>,
}

/// What of the manifest is shown, in another language. What is left out stays as it is.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Words {
    #[serde(default)]
    pub description: Option<String>,
    /// The names of its settings, by their ids.
    #[serde(default)]
    pub settings: BTreeMap<String, String>,
    /// The names of its savers, by their ids.
    #[serde(default)]
    pub savers: BTreeMap<String, String>,
}

/// Something for the quiet screen to show (Settings > Display > What it shows).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Saver {
    /// Unique in the addon: lowercase letters, digits and dashes.
    pub id: String,
    /// Shown where the user chooses it.
    pub name: String,
    /// A page that fills the screen, relative to the addon folder.
    pub page: String,
}

/// One thing the user can set for an addon. avalon draws it, keeps its value
/// and tells the addon (`avalon.on("settings")`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Setting {
    /// Stable name the addon reads the value by (`shuffle`).
    pub id: String,
    /// Named under it in the menu (`Shuffle`).
    pub name: String,
    /// Its symbol, a picture in the addon's folder (`icons/shuffle.svg`): drawn
    /// in one colour from its shape, so a white or black SVG suits best. avalon
    /// draws one of its own when there is none.
    #[serde(default)]
    pub icon: Option<String>,
    #[serde(flatten)]
    pub kind: SettingKind,
}

/// The kinds of settings, by `type` in `addon.json`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum SettingKind {
    /// On or off, drawn as a square with its symbol: filled white while on.
    Toggle {
        #[serde(default)]
        default: bool,
    },
}

impl Setting {
    /// Its value until the user sets one.
    pub fn default_value(&self) -> Value {
        match self.kind {
            SettingKind::Toggle { default } => default.into(),
        }
    }

    /// Whether `value` is one this setting can hold.
    pub fn accepts(&self, value: &Value) -> bool {
        match self.kind {
            SettingKind::Toggle { .. } => value.is_boolean(),
        }
    }
}

fn default_main() -> String {
    "main.js".to_owned()
}

impl Manifest {
    /// Reads and checks the manifest of the addon in `dir`.
    pub fn read(dir: &Path) -> Result<Self> {
        let path = dir.join(MANIFEST_FILE);
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Err(Error::NotAnAddon(dir.display().to_string()));
            }
            Err(e) => return Err(Error::io(&path, e)),
        };
        let manifest: Self = serde_json::from_str(&text).map_err(|e| Error::parse(&path, e))?;
        if !is_valid_id(&manifest.id) {
            return Err(Error::InvalidId(manifest.id));
        }
        if let Some(setting) = manifest.settings.iter().find(|s| !is_valid_id(&s.id)) {
            return Err(Error::InvalidId(setting.id.clone()));
        }
        if let Some(theme) = manifest.shelf_themes.iter().find(|t| !is_valid_id(&t.id)) {
            return Err(Error::InvalidId(theme.id.clone()));
        }
        if let Some(saver) = manifest.savers.iter().find(|s| !is_valid_id(&s.id)) {
            return Err(Error::InvalidId(saver.id.clone()));
        }
        Ok(manifest)
    }
}

pub(crate) fn is_valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
}
