use serde::{Deserialize, Serialize};

/// A look for a shelf on Home, brought by an addon (`shelfThemes` in its
/// `addon.json`). It is only described here: avalon draws it. Files are paths
/// in the addon's folder.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ShelfTheme {
    /// Unique in the addon: lowercase letters, digits and dashes.
    pub id: String,
    /// Shown where the user chooses a theme.
    pub name: String,
    /// A page that fills the screen behind the shelf.
    #[serde(default)]
    pub scene: Option<String>,
    /// How strongly the chosen game's own art shows over the scene, 0 to 1.
    #[serde(default = "whole")]
    pub art: f32,
    /// A picture that names the shelf, drawn small above it.
    #[serde(default)]
    pub mark: Option<String>,
    /// What the games stand in; plain covers without it.
    #[serde(default)]
    pub case: Option<Case>,
}

/// A box a game stands in, with every length in millimetres, as the real one
/// is measured. It opens like a book, on its left.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Case {
    pub width: f32,
    pub height: f32,
    pub depth: f32,
    /// Its height on the shelf, 1 being that of a plain cover.
    #[serde(default = "whole")]
    pub size: f32,
    /// How far its corners are rounded where it opens, away from the spine.
    #[serde(default)]
    pub round: f32,
    /// The colour it is moulded in, seen where no picture covers it (CSS).
    #[serde(default = "dark")]
    pub plastic: String,
    /// Where the game's cover lies on the front: left, top, width, height.
    pub art: [f32; 4],
    /// Drawn over the cover on the front: the band, the plastic, its shine.
    #[serde(default)]
    pub front: Option<String>,
    #[serde(default)]
    pub spine: Option<String>,
    #[serde(default)]
    pub title: Option<SpineTitle>,
    /// Inside the lid, seen once it is open.
    #[serde(default)]
    pub lid: Option<String>,
    /// The half the disc lies in.
    #[serde(default)]
    pub tray: Option<String>,
    #[serde(default)]
    pub disc: Option<Disc>,
}

/// The game's name on the spine, written from the top down.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SpineTitle {
    /// Where it stands on the spine: from the top, and how long it may be.
    pub top: f32,
    pub length: f32,
    /// A CSS colour.
    pub ink: String,
    /// The height of its letters' line; a name too long for its room is
    /// written smaller. By the box's depth unless given.
    #[serde(default)]
    pub size: Option<f32>,
    /// CSS: a family (of the computer's own fonts) and a weight. avalon's
    /// own unless given.
    #[serde(default)]
    pub font: Option<String>,
    #[serde(default)]
    pub weight: Option<u16>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Disc {
    pub diameter: f32,
    /// Its middle in the tray, from the top left.
    pub center: [f32; 2],
    /// What is printed on it under `face`.
    #[serde(default)]
    pub print: Print,
    /// Drawn over the print: the rim, the hub, the small words.
    #[serde(default)]
    pub face: Option<String>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Print {
    /// The game's art, with its logo.
    #[default]
    Art,
    /// The game's logo alone, on whatever colour `face` leaves it.
    Logo,
}

fn whole() -> f32 {
    1.0
}

fn dark() -> String {
    "#101114".to_owned()
}
