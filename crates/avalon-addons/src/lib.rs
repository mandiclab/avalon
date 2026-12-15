//! Avalon addons.
//!
//! An addon is a folder with an `addon.json` manifest, its art and its code
//! (see `ADDONS.md` in the repository). This crate knows the format and keeps
//! track of the installed addons; running them is up to the interface, which
//! loads each one in its own sandbox.
//!
//! Everything about addons lives here, in `src-tauri/src/addons` and in
//! `ui/src/addons`, behind the `addons` feature, so an edition without them
//! (the Steam one) leaves them out entirely.

mod error;
mod manifest;
mod registry;
mod shelf_theme;
pub mod tags;

pub use error::{Error, Result};
pub use manifest::{Manifest, Setting, SettingKind};
pub use registry::{Addon, Addons};
pub use shelf_theme::{Case, Disc, Print, ShelfTheme, SpineTitle};
pub use tags::Tags;
