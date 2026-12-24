//! The media on this computer: the music, the films and the series in the
//! folders the user added, each for what they said is in it.
//!
//! What there is is told from the files alone: songs by their tags, films and
//! episodes by their names, as those are usually written (`name.rs`). What is
//! known of a film or a series besides (its poster, what it is about) is asked
//! of a public list, if the user lets avalon ask (`details.rs`).
//!
//! The songs of the games are apart from all that (`game_music.rs`).
//!
//! Knows nothing of Tauri. Playing is elsewhere: the songs in the interface, the
//! films in `src-tauri/src/film`.

mod details;
pub mod game_music;
mod intros;
mod kept;
mod library;
mod music;
mod name;
mod pictures;
mod places;
pub mod playlists;
mod scan;
mod sound;
mod subtitles;
pub mod tags;
mod tickets;
mod watched;

pub use details::{About, EpisodeAbout};
pub use intros::{Heard, Intros, LISTENED_S, Sight, Titles};
pub use library::{
    Clip, Episode, Film, Folder, Hidden, Kind, Library, MediaLibrary, Season, Series, Source,
};
pub use music::{Album, Song};
pub use places::{Place, folders_in};
pub use sound::RATE;
pub use subtitles::legacy_encoding;
pub use tags::{Format, Tags};
pub use tickets::Ticket;
pub use watched::Watched;
