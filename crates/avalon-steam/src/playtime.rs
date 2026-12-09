//! Time played per game, from each account's
//! `userdata/<account>/config/localconfig.vdf`
//! (`UserLocalConfigStore > Software > Valve > Steam > apps > <appid> > Playtime`,
//! in minutes). Read from disk like everything else: no sign-in needed.

use std::{collections::HashMap, fs, path::Path};

use keyvalues_parser::{Obj, Value};

use crate::vdf;

/// Minutes played per app id. With several Steam accounts on the computer an
/// app keeps the highest value, so a game is as bright as its most played copy.
/// Unreadable files are skipped: playtime only decorates, it never blocks.
pub fn read(root: &Path) -> HashMap<u32, u64> {
    let mut minutes = HashMap::new();
    let Ok(accounts) = fs::read_dir(root.join("userdata")) else {
        return minutes;
    };
    for account in accounts.filter_map(|entry| entry.ok()) {
        let path = account.path().join("config").join("localconfig.vdf");
        let Ok(apps) = vdf::with_file(&path, |store| Some(app_playtimes(store))) else {
            continue;
        };
        for (app_id, played) in apps {
            let entry = minutes.entry(app_id).or_insert(0);
            *entry = (*entry).max(played);
        }
    }
    minutes
}

fn app_playtimes(store: &Obj) -> Vec<(u32, u64)> {
    let apps = ["Software", "Valve", "Steam", "apps"]
        .iter()
        .try_fold(store, |obj, key| child(obj, key));
    let Some(apps) = apps else {
        return Vec::new();
    };
    apps.iter()
        .filter_map(|(key, values)| {
            let app_id = key.parse().ok()?;
            let app = values.first()?.get_obj()?;
            let played = vdf::str(app, "Playtime")?.parse().ok()?;
            Some((app_id, played))
        })
        .collect()
}

/// Nested object under `key`; Steam is not consistent about the case of these keys.
fn child<'a>(obj: &'a Obj, key: &str) -> Option<&'a Obj<'a>> {
    obj.iter()
        .find(|(name, _)| name.eq_ignore_ascii_case(key))
        .and_then(|(_, values)| values.first())
        .and_then(Value::get_obj)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_highest_playtime_across_accounts() {
        let root = std::env::temp_dir().join(format!("avalon-playtime-{}", std::process::id()));
        let config = |account: &str, apps: &str| {
            let dir = root.join("userdata").join(account).join("config");
            fs::create_dir_all(&dir).unwrap();
            let text = format!(
                "\"UserLocalConfigStore\"\n{{\n\"software\" {{ \"Valve\" {{ \"Steam\" {{ \"apps\" {{ {apps} }} }} }} }}\n}}\n"
            );
            fs::write(dir.join("localconfig.vdf"), text).unwrap();
        };
        config(
            "1",
            r#""10" { "Playtime" "120" } "70" { "LastPlayed" "5" }"#,
        );
        config("2", r#""10" { "Playtime" "30" } "80" { "Playtime" "7" }"#);

        let minutes = read(&root);
        assert_eq!(minutes.get(&10), Some(&120));
        assert_eq!(minutes.get(&80), Some(&7));
        assert_eq!(minutes.get(&70), None);

        fs::remove_dir_all(root).unwrap();
    }
}
