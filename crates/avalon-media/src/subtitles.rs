//! Subtitles in a file beside the film. Old ones do not say in which letters
//! they are written, and the player would take them all for English.

use std::{fs, path::Path};

/// Enough of a file to tell.
const READ: usize = 64 * 1024;

/// How the subtitles beside `film` are written, when that is not UTF-8:
/// central European (č, ć, đ) or Cyrillic. None: the player knows best.
pub fn legacy_encoding(film: &Path) -> Option<&'static str> {
    let stem = film.file_stem()?.to_str()?.to_lowercase();
    fs::read_dir(film.parent()?)
        .ok()?
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            let name = path
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or_default()
                .to_lowercase();
            name.starts_with(&stem) && (name.ends_with(".srt") || name.ends_with(".sub"))
        })
        .find_map(|path| {
            let mut bytes = fs::read(path).ok()?;
            bytes.truncate(READ);
            encoding_of(&bytes)
        })
}

fn encoding_of(bytes: &[u8]) -> Option<&'static str> {
    // Cut in the middle of a letter, UTF-8 is still UTF-8.
    match std::str::from_utf8(bytes) {
        Ok(_) => return None,
        Err(error) if error.error_len().is_none() => return None,
        Err(_) => {}
    }
    if bytes.starts_with(&[0xff, 0xfe]) || bytes.starts_with(&[0xfe, 0xff]) {
        return None;
    }
    let high = bytes.iter().filter(|&&byte| byte >= 0xc0).count();
    let plain = bytes
        .iter()
        .filter(|byte| byte.is_ascii_alphabetic())
        .count();
    // Whole words of other letters.
    if high > plain {
        return Some("Windows-1251");
    }
    // đ (ð in western files, where only Icelandic has it) with č or ć.
    let has = |letters: &[u8]| bytes.iter().any(|byte| letters.contains(byte));
    (has(&[0xf0, 0xd0]) && has(&[0xe8, 0xc8, 0xe6, 0xc6])).then_some("Windows-1250")
}

#[cfg(test)]
mod tests {
    use super::encoding_of;

    #[test]
    fn old_files_are_told_by_their_letters() {
        assert_eq!(encoding_of("Šta će biti, đače?".as_bytes()), None);
        // "Šta će biti, đače?"
        assert_eq!(
            encoding_of(b"\x8ata \xe6e biti, \xf0a\xe8e?"),
            Some("Windows-1250")
        );
        // "Шта ће бити"
        assert_eq!(
            encoding_of(b"\xd8\xf2\xe0 \x9b\xe5 \xe1\xe8\xf2\xe8"),
            Some("Windows-1251")
        );
        // "Où est-il, très cher?"
        assert_eq!(encoding_of(b"O\xf9 est-il, tr\xe8s cher?"), None);
    }
}
