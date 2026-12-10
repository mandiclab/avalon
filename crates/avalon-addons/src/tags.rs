//! What a song file says about itself: its title, artist, album, length and
//! cover picture, read from its tags (ID3, Vorbis comments, MP4 atoms...).
//! An addon may ask for these of its own files only (`Addons::file` finds them).

use std::path::Path;

use lofty::picture::{Picture, PictureType};
use lofty::prelude::*;
use serde::Serialize;

/// A song's tags; anything the file does not say is left out.
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Tags {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub artist: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub album: Option<String>,
    /// Its place on the album.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub track: Option<u32>,
    /// Its length in seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub duration: Option<f64>,
    /// It carries a picture (its cover), served by `picture`.
    pub picture: bool,
}

/// The tags of the song at `path`; none at all if it cannot be read.
pub fn read(path: &Path) -> Tags {
    let Ok(file) = lofty::read_from_path(path) else {
        return Tags::default();
    };
    let duration = file.properties().duration().as_secs_f64();
    let mut tags = Tags {
        duration: (duration > 0.0).then_some(duration),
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
        tags.track = tag.track();
        tags.picture = !tag.pictures().is_empty();
    }
    tags
}

/// The song's cover picture (the front cover, or else the first one) and its
/// MIME type, if it has one.
pub fn picture(path: &Path) -> Option<(Vec<u8>, &'static str)> {
    let file = lofty::read_from_path(path).ok()?;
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
    fn pictures_are_told_by_their_bytes() {
        assert_eq!(mime(&[0x89, b'P', b'N', b'G', 0]), "image/png");
        assert_eq!(mime(&[0xff, 0xd8, 0xff]), "image/jpeg");
    }
}
