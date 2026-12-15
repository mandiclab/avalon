//! More about a game for its page, all from disk: no sign-in, offline too.
//! - what it is and who made it: the cache the Steam client keeps for its own
//!   library pages (`userdata/<account>/config/librarycache/<appid>.json`)
//! - its size and last update here: its manifest ([`crate::manifest`])
//! - whether its saves are in Steam Cloud: `userdata/<account>/<appid>/remotecache.vdf`
//! - the player's screenshots ([`crate::screenshots`])

use std::{fs, path::Path};

use avalon_core::GameDetails;
use keyvalues_parser::Value;
use serde::Deserialize;

use crate::{manifest, screenshots, text, vdf};

/// Everything the disk knows about `app_id`; what it does not know is left out.
pub fn read(root: &Path, userdata: &Path, app_id: u32) -> GameDetails {
    let cache = userdata
        .join("config")
        .join("librarycache")
        .join(format!("{app_id}.json"));
    let (description, developers) = fs::read_to_string(cache)
        .ok()
        .and_then(|text| about(&text))
        .unwrap_or_default();
    let installed = manifest::on_disk(root, app_id);
    GameDetails {
        description,
        developers,
        size: installed.as_ref().and_then(|app| app.size),
        updated: installed.as_ref().and_then(|app| app.updated),
        cloud: in_cloud(&userdata.join(app_id.to_string()).join("remotecache.vdf")),
        screenshots: screenshots::read(userdata, app_id),
    }
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Descriptions {
    #[serde(rename = "strSnippet")]
    snippet: String,
}

#[derive(Deserialize)]
struct Named {
    #[serde(rename = "strName")]
    name: String,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Associations {
    #[serde(rename = "rgDevelopers")]
    developers: Vec<Named>,
}

/// The short description and the developers in a library page's cache.
fn about(text: &str) -> Option<(Option<String>, Vec<String>)> {
    let sections: Vec<(String, serde_json::Value)> = serde_json::from_str(text).ok()?;
    let data = |name: &str| {
        sections
            .iter()
            .find(|(section, _)| section == name)
            .and_then(|(_, value)| value.get("data").cloned())
    };
    let descriptions: Descriptions = data("descriptions")
        .and_then(|value| serde_json::from_value(value).ok())
        .unwrap_or_default();
    let associations: Associations = data("associations")
        .and_then(|value| serde_json::from_value(value).ok())
        .unwrap_or_default();
    Some((
        Some(text::from_html(&descriptions.snippet)).filter(|text| !text.is_empty()),
        associations
            .developers
            .into_iter()
            .map(|named| named.name)
            .filter(|name| !name.is_empty())
            .collect(),
    ))
}

/// Whether Steam Cloud holds files of the game: its list names each of them.
fn in_cloud(list: &Path) -> bool {
    vdf::with_file(list, |files| {
        Some(files.values().flatten().any(|file| {
            file.get_obj()
                .and_then(|file| file.get("remotetime")?.first().and_then(Value::get_str))
                .is_some_and(|time| time != "0")
        }))
    })
    .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_description_and_makers() {
        let text = r#"[["descriptions",{"version":1,"data":{"strFullDescription":"Long","strSnippet":"Heists &amp; more."}}],
            ["associations",{"version":2,"data":{"rgDevelopers":[{"strName":"Rockstar North","strURL":null}],"rgPublishers":[]}}]]"#;
        assert_eq!(
            about(text),
            Some((
                Some("Heists & more.".to_owned()),
                vec!["Rockstar North".to_owned()]
            ))
        );
        assert_eq!(
            about(r#"[["achievements",{"data":{}}]]"#),
            Some((None, Vec::new()))
        );
    }

    #[test]
    fn saves_are_in_the_cloud_once_uploaded() {
        let file = std::env::temp_dir().join(format!("avalon-cloud-{}.vdf", std::process::id()));
        let list = |remotetime: &str| {
            format!(
                "\"10\"\n{{\n\"ChangeNumber\" \"1\"\n\"save.dat\" {{ \"remotetime\" \"{remotetime}\" }}\n}}\n"
            )
        };
        fs::write(&file, list("1688159288")).unwrap();
        assert!(in_cloud(&file));
        fs::write(&file, list("0")).unwrap();
        assert!(!in_cloud(&file));
        fs::remove_file(&file).unwrap();
        assert!(!in_cloud(&file));
    }
}
