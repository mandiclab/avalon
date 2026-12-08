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
pub use game::{Artwork, Game, GameId, Image};
pub use library::Library;
pub use source::GameSource;
