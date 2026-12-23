//! The signed-in player's own screenshots of a game, taken with Steam:
//! `userdata/<account>/760/remote/<appid>/screenshots`, with a small copy of
//! each under the same name in `thumbnails`.

use std::{
    fs,
    path::{Path, PathBuf},
};

use avalon_core::{Image, Screenshot};

/// Where Steam keeps every game's screenshots, which the UI may read from.
pub fn dir(userdata: &Path) -> PathBuf {
    userdata.join("760").join("remote")
}

/// The game's screenshots, the newest first.
pub fn read(userdata: &Path, app_id: u32) -> Vec<Screenshot> {
    let folder = dir(userdata).join(app_id.to_string()).join("screenshots");
    let Ok(entries) = fs::read_dir(&folder) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .filter_map(|entry| entry.ok()?.file_name().into_string().ok())
        .filter(|name| name.ends_with(".jpg") || name.ends_with(".png"))
        .collect();
    // Named by when they were taken (`20261211190756_1.jpg`).
    names.sort_by(|a, b| b.cmp(a));
    names
        .into_iter()
        .map(|name| {
            let image = folder.join(&name);
            let small = folder.join("thumbnails").join(&name);
            Screenshot {
                thumbnail: Image::File(if small.is_file() {
                    small
                } else {
                    image.clone()
                }),
                image: Image::File(image),
                taken: taken(&name),
            }
        })
        .collect()
}

/// Those of every game that has any.
pub fn all(userdata: &Path) -> Vec<(u32, Vec<Screenshot>)> {
    let Ok(games) = fs::read_dir(dir(userdata)) else {
        return Vec::new();
    };
    games
        .filter_map(|game| game.ok()?.file_name().to_str()?.parse().ok())
        .map(|app_id| (app_id, read(userdata, app_id)))
        .filter(|(_, shots)| !shots.is_empty())
        .collect()
}

/// The local time in a screenshot's name.
fn taken(name: &str) -> Option<String> {
    let digits = name
        .get(..14)
        .filter(|digits| digits.bytes().all(|byte| byte.is_ascii_digit()))?;
    let part = |from: usize, to: usize| &digits[from..to];
    Some(format!(
        "{}-{}-{}T{}:{}:{}",
        part(0, 4),
        part(4, 6),
        part(6, 8),
        part(8, 10),
        part(10, 12),
        part(12, 14)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_newest_first() {
        let userdata = std::env::temp_dir().join(format!("avalon-shots-{}", std::process::id()));
        let folder = dir(&userdata).join("10").join("screenshots");
        fs::create_dir_all(folder.join("thumbnails")).unwrap();
        for name in ["20261129132222_1.jpg", "20261211190756_1.jpg"] {
            fs::write(folder.join(name), "").unwrap();
        }
        fs::write(folder.join("thumbnails").join("20261211190756_1.jpg"), "").unwrap();

        let shots = read(&userdata, 10);
        assert_eq!(shots.len(), 2);
        assert_eq!(shots[0].taken.as_deref(), Some("2026-12-11T19:07:56"));
        assert_ne!(shots[0].thumbnail, shots[0].image);
        assert_eq!(shots[1].thumbnail, shots[1].image);
        assert!(read(&userdata, 20).is_empty());
        assert_eq!(all(&userdata), [(10, shots)]);

        fs::remove_dir_all(userdata).unwrap();
    }
}
