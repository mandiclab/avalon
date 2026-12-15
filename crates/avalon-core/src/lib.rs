//! Avalon core: the source-agnostic heart of the launcher.
//!
//! - [`Game`] and friends describe a game independently of where it came from.
//! - [`GameSource`] is the contract every provider (Steam today, addons later) implements.
//! - [`Catalog`] aggregates sources and routes launches to the right one.
//! - [`Library`] is the user's own, persisted selection of games shown on the home screen.

mod catalog;
mod error;
mod game;
mod library;
mod source;

pub use catalog::Catalog;
pub use error::{Error, Result};
pub use game::{
    Achievement, Achievements, Artwork, Controller, Download, Game, GameDetails, GameId, Image,
    Manage, PatchNotes, Profile, Screenshot, Shelf, StorePage, Version,
};
pub use library::{ArrangedShelf, Library};
pub use source::GameSource;
