//! What a song file says about itself: its title, artist, album, length and
//! cover picture, read from its tags (ID3, Vorbis comments, MP4 atoms...).
//! The user's own music is read by these, the songs of the games and those of addons.

use std::path::Path;

use lofty::file::{FileType, TaggedFile};
use lofty::picture::{Picture, PictureType};
use lofty::prelude::*;
use serde::{Deserialize, Serialize};

/// How the sound of a song is kept in its file.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Format {
    /// "FLAC", "MP3", "AAC"...
    pub kind: String,
    /// Nothing was left out to make it small.
    pub lossless: bool,
    /// Kilobits a second.
    pub kbps: Option<u32>,
    /// Samples a second.
    pub rate: Option<u32>,
    /// Bits in a sample, where the file has them.
    pub bits: Option<u8>,
}

/// A song's tags; anything the file does not say is left out.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "camelCase")]
pub struct Tags {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub artist: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub album: Option<String>,
    /// Whose the album is, where its songs have artists of their own.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub album_artist: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub year: Option<u32>,
    /// Which of the album's discs it is on.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub disc: Option<u32>,
    /// Its place on the album.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub track: Option<u32>,
    /// Its length in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub format: Option<Format>,
    /// It carries a picture (its cover), served by `picture`.
    pub picture: bool,
}

/// The tags of the song at `path`; none at all if it cannot be read.
pub fn read(path: &Path) -> Tags {
    lofty::read_from_path(path).map_or_else(|_| Tags::default(), |file| tags_of(&file))
}

/// Its tags and its cover picture, the file read only once.
pub fn read_with_picture(path: &Path) -> (Tags, Option<(Vec<u8>, &'static str)>) {
    lofty::read_from_path(path).map_or_else(
        |_| Default::default(),
        |file| (tags_of(&file), picture_of(&file)),
    )
}

fn tags_of(file: &TaggedFile) -> Tags {
    let duration = file.properties().duration().as_secs_f64();
    let mut tags = Tags {
        duration: (duration > 0.0).then_some(duration),
        format: format_of(file),
        ..Tags::default()
    };
    if let Some(tag) = file.primary_tag().or_else(|| file.first_tag()) {
        let text = |value: Option<std::borrow::Cow<'_, str>>| {
            value
                .map(|value| value.trim().to_owned())
                .filter(|value| !value.is_empty())
        };
        tags.title = text(tag.title());
        tags.artist = text(tag.artist());
        tags.album = text(tag.album());
        tags.album_artist = text(
            tag.get_string(ItemKey::AlbumArtist)
                .map(std::borrow::Cow::from),
        );
        tags.year = tag.date().map(|date| u32::from(date.year));
        tags.disc = tag.disk();
        tags.track = tag.track();
        tags.picture = !tag.pictures().is_empty();
    }
    tags
}

fn format_of(file: &TaggedFile) -> Option<Format> {
    let sound = file.properties();
    let bits = sound.bit_depth();
    let (kind, lossless) = match file.file_type() {
        FileType::Flac => ("FLAC", true),
        FileType::Wav => ("WAV", true),
        FileType::Aiff => ("AIFF", true),
        FileType::Ape => ("APE", true),
        FileType::WavPack => ("WavPack", true),
        // Two kinds of sound come in the same file: only one of them has bits.
        FileType::Mp4 if bits.is_some() => ("ALAC", true),
        FileType::Mp4 | FileType::Aac => ("AAC", false),
        FileType::Mpeg => ("MP3", false),
        FileType::Opus => ("Opus", false),
        FileType::Vorbis => ("Vorbis", false),
        FileType::Mpc => ("Musepack", false),
        FileType::Speex => ("Speex", false),
        _ => return None,
    };
    Some(Format {
        kind: kind.to_owned(),
        lossless,
        kbps: sound.audio_bitrate().filter(|kbps| *kbps > 0),
        rate: sound.sample_rate().filter(|rate| *rate > 0),
        bits: bits.filter(|bits| lossless && *bits > 0),
    })
}

/// The song's cover picture (the front cover, or else the first one) and its
/// MIME type, if it has one.
pub fn picture(path: &Path) -> Option<(Vec<u8>, &'static str)> {
    picture_of(&lofty::read_from_path(path).ok()?)
}

fn picture_of(file: &TaggedFile) -> Option<(Vec<u8>, &'static str)> {
    let tag = file.primary_tag().or_else(|| file.first_tag())?;
    let pictures = tag.pictures();
    let chosen: &Picture = pictures
        .iter()
        .find(|picture| picture.pic_type() == PictureType::CoverFront)
        .or_else(|| pictures.first())?;
    Some((chosen.data().to_vec(), mime(chosen.data())))
}

/// What a picture is, from its first bytes (tags often say it wrongly, or not at all).
fn mime(data: &[u8]) -> &'static str {
    if data.starts_with(b"\x89PNG") {
        "image/png"
    } else if data.starts_with(b"GIF") {
        "image/gif"
    } else if data.starts_with(b"RIFF") && data.get(8..12) == Some(b"WEBP") {
        "image/webp"
    } else if data.starts_with(b"BM") {
        "image/bmp"
    } else {
        "image/jpeg"
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unreadable_files_have_no_tags() {
        let path = std::env::temp_dir().join(format!("avalon-tags-{}.mp3", std::process::id()));
        std::fs::write(&path, b"not a song").unwrap();
        assert_eq!(read(&path), Tags::default());
        assert!(picture(&path).is_none());
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn a_song_says_how_its_sound_is_kept() {
        const RATE: u32 = 96_000;
        let sound = vec![0u8; 6 * 960];
        let mut song = b"RIFF".to_vec();
        song.extend((36 + sound.len() as u32).to_le_bytes());
        song.extend(b"WAVEfmt ");
        song.extend(16u32.to_le_bytes());
        song.extend([1, 0, 2, 0]);
        song.extend(RATE.to_le_bytes());
        song.extend((RATE * 6).to_le_bytes());
        song.extend([6, 0, 24, 0]);
        song.extend(b"data");
        song.extend((sound.len() as u32).to_le_bytes());
        song.extend(sound);
        let path = std::env::temp_dir().join(format!("avalon-format-{}.wav", std::process::id()));
        std::fs::write(&path, song).unwrap();
        let format = read(&path).format.unwrap();
        std::fs::remove_file(path).unwrap();
        assert_eq!((format.kind.as_str(), format.lossless), ("WAV", true));
        assert_eq!((format.rate, format.bits), (Some(RATE), Some(24)));
    }

    #[test]
    fn pictures_are_told_by_their_bytes() {
        assert_eq!(mime(&[0x89, b'P', b'N', b'G', 0]), "image/png");
        assert_eq!(mime(&[0xff, 0xd8, 0xff]), "image/jpeg");
    }
}
