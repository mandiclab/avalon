//! The Steam account signed in on this computer, from `config/loginusers.vdf`:
//! its name, its profile picture (`config/avatarcache/<steamid64>.png`) and its
//! own data folder (`userdata/<account id>`). Read from disk, no sign-in needed.

use std::path::{Path, PathBuf};

use avalon_core::{Image, Profile};

use crate::vdf;

/// SteamID64 = this base + the account id that names the `userdata` folder.
const STEAM_ID64_BASE: u64 = 76_561_197_960_265_728;

pub struct Account {
    steam_id: u64,
    name: String,
}

impl Account {
    /// The account Steam signs in with: the one marked most recent, else the
    /// one that signed in last.
    pub fn current(root: &Path) -> Option<Self> {
        let path = root.join("config").join("loginusers.vdf");
        vdf::with_file(&path, |users| {
            let accounts = users.iter().filter_map(|(id, values)| {
                let user = values.first()?.get_obj()?;
                let flag = |key| vdf::str(user, key) == Some("1");
                let timestamp: u64 = vdf::str(user, "Timestamp")
                    .or_else(|| vdf::str(user, "timestamp"))
                    .and_then(|t| t.parse().ok())
                    .unwrap_or(0);
                let account = Account {
                    steam_id: id.parse().ok()?,
                    name: vdf::str(user, "PersonaName")?.to_owned(),
                };
                Some(((flag("MostRecent"), timestamp), account))
            });
            accounts
                .max_by_key(|(rank, _)| *rank)
                .map(|(_, account)| account)
        })
        .ok()
    }

    /// The 64-bit Steam id.
    pub fn steam_id(&self) -> u64 {
        self.steam_id
    }

    /// The short account number Steam names the account's files by.
    pub fn account_id(&self) -> u64 {
        self.steam_id.saturating_sub(STEAM_ID64_BASE)
    }

    /// The account's own folder in `userdata`.
    pub fn userdata(&self, root: &Path) -> PathBuf {
        root.join("userdata").join(self.account_id().to_string())
    }

    pub fn profile(&self, root: &Path) -> Profile {
        let avatar = root
            .join("config")
            .join("avatarcache")
            .join(format!("{}.png", self.steam_id));
        Profile {
            name: self.name.clone(),
            avatar: avatar.is_file().then_some(Image::File(avatar)),
        }
    }
}

/// Where profile pictures are kept, which the UI may read from.
pub fn avatar_dir(root: &Path) -> PathBuf {
    root.join("config").join("avatarcache")
}
