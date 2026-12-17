//! The media on this computer: the music, the films and the series in the
//! folders the user chose (their Music and Videos to begin with).
//!
//! What there is is told from the files alone: songs by their tags, films and
//! episodes by their names, as those are usually written (`name.rs`). What is
//! known of a film or a series besides (its poster, what it is about) is asked
//! of a public list, if the user lets avalon ask (`details.rs`).
//!
//! Knows nothing of Tauri. Playing is elsewhere: the songs in the interface, the
//! films in `src-tauri/src/film`.

mod details;
mod kept;
mod library;
mod music;
mod name;
mod pictures;
mod scan;
mod subtitles;
pub mod tags;
mod watched;

pub use details::{About, EpisodeAbout};
pub use library::{Clip, Episode, Film, Folder, Kind, Library, MediaLibrary, Season, Series};
pub use music::{Album, Song};
pub use subtitles::legacy_encoding;
pub use tags::Tags;
pub use watched::Watched;
