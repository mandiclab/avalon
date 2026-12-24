//! Avalon core: the source-agnostic heart of the launcher.
//!
//! - [`Game`] and friends describe a game independently of where it came from.
//! - [`GameSource`] is the contract every provider (Steam today, addons later) implements.
//! - [`Catalog`] aggregates sources and routes launches to the right one.
//! - [`Journal`] keeps what was played when, and [`Feed`] the news under the home row.
//! - [`Library`] is the user's own, persisted selection of games shown on the home screen.

mod catalog;
mod error;
mod feed;
mod game;
mod journal;
mod library;
mod source;

pub use catalog::Catalog;
pub use error::{Error, Result};
pub use feed::{Card, Clock, Feed, News, PlayedFor, calendar};
pub use game::{
    Achievement, Achievements, Artwork, Controller, Download, Game, GameDetails, GameId, Image,
    Manage, PatchNotes, Phase, Pictures, Price, Profile, Rarest, Reach, Screenshot, Shelf, Soon,
    Storage, StorePage, Trophy, Version, Wished, Wishlist, Within,
};
pub use journal::{Journal, Session};
pub use library::{ArrangedShelf, Library};
pub use source::GameSource;
