//! Whether a game may be stopped in its place: only one that is played alone,
//! or with others in the same room. Over a network the others would be left
//! standing, and what guards an online game takes a stopped one for a cheat.

use std::{fs, path::Path};

/// Steam's own numbers for how a game is played.
mod category {
    pub const MULTIPLAYER: u32 = 1;
    pub const SINGLE_PLAYER: u32 = 2;
    pub const VAC: u32 = 8;
    pub const CO_OP: u32 = 9;
    pub const MMO: u32 = 20;
    pub const SHARED_SCREEN: u32 = 24;
    pub const CROSS_PLATFORM: u32 = 27;
    pub const ONLINE_PVP: u32 = 36;
    pub const SHARED_SCREEN_PVP: u32 = 37;
    pub const ONLINE_CO_OP: u32 = 38;
    pub const SHARED_SCREEN_CO_OP: u32 = 39;
    pub const LAN_PVP: u32 = 47;
    pub const LAN_CO_OP: u32 = 48;
    pub const PVP: u32 = 49;
}

/// Parts of the names of files and folders that anti-cheats leave in a game's folder.
const GUARDS: [&str; 16] = [
    "easyanticheat",
    "easy anti-cheat",
    "start_protected_game",
    "eaanticheat",
    "battleye",
    "beservice",
    "beclient",
    "punkbuster",
    "pbsvc",
    "equ8",
    "xigncode",
    "gameguard",
    "vgk.sys",
    "anticheat",
    "anti-cheat",
    "denuvo-anti",
];

/// How deep in the game's folder they are looked for, and among how many
/// things: they stand near the game's program, not among its levels.
const DEEP: usize = 4;
const MANY: usize = 20_000;

/// By what its store page says of how it is played. Nothing said is not alone.
pub fn by_categories(categories: &[u32]) -> bool {
    use category::*;
    let has = |any: &[u32]| any.iter().any(|one| categories.contains(one));
    let network = has(&[
        VAC,
        MMO,
        CROSS_PLATFORM,
        ONLINE_PVP,
        ONLINE_CO_OP,
        LAN_PVP,
        LAN_CO_OP,
    ]);
    let same_room = has(&[SHARED_SCREEN, SHARED_SCREEN_PVP, SHARED_SCREEN_CO_OP]);
    // Older pages say only "multi-player", which may mean over a network.
    let with_others = has(&[MULTIPLAYER, CO_OP, PVP]);
    !network && (!with_others || same_room) && (same_room || has(&[SINGLE_PLAYER]))
}

/// Whether an anti-cheat stands in the game's folder, or it cannot be told.
pub fn is_guarded(folder: &Path) -> bool {
    let mut seen = 0;
    looks_guarded(folder, DEEP, &mut seen).unwrap_or(true)
}

fn looks_guarded(folder: &Path, deep: usize, seen: &mut usize) -> Option<bool> {
    let mut inside = Vec::new();
    for entry in fs::read_dir(folder).ok()?.flatten() {
        *seen += 1;
        if *seen > MANY {
            return Some(false);
        }
        let name = entry.file_name().to_string_lossy().to_lowercase();
        if GUARDS.iter().any(|guard| name.contains(guard)) {
            return Some(true);
        }
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            inside.push(entry.path());
        }
    }
    if deep > 1 {
        for folder in inside {
            // One that cannot be opened says nothing.
            if looks_guarded(&folder, deep - 1, seen) == Some(true) {
                return Some(true);
            }
        }
    }
    Some(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_is_played_alone_or_in_one_room() {
        // A story; one with achievements and a controller; two on one screen.
        assert!(by_categories(&[2]));
        assert!(by_categories(&[2, 22, 28]));
        assert!(by_categories(&[2, 1, 9, 24, 39]));
        // Online, on a local network, guarded, or only "multi-player".
        assert!(!by_categories(&[2, 1, 36]));
        assert!(!by_categories(&[2, 9, 38, 39, 24]));
        assert!(!by_categories(&[2, 48]));
        assert!(!by_categories(&[2, 8]));
        assert!(!by_categories(&[2, 1]));
        // Nothing known.
        assert!(!by_categories(&[]));
    }

    #[test]
    fn finds_a_guard_beside_the_program() {
        let folder =
            std::env::temp_dir().join(format!("avalon-steam-guard-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(folder.join("Game/Binaries/Win64")).unwrap();
        assert!(!is_guarded(&folder));
        fs::create_dir_all(folder.join("Game/Binaries/Win64/BattlEye")).unwrap();
        assert!(is_guarded(&folder));
        fs::remove_dir_all(&folder).unwrap();
        // A folder that is not there tells nothing.
        assert!(is_guarded(&folder));
    }
}
