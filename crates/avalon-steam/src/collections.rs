//! The account's own collections (the shelves of the Steam library), from the
//! client's local copy of its cloud settings:
//! `userdata/<account>/config/cloudstorage/cloud-storage-namespace-1.json`.
//!
//! The file is a list of `[key, entry]` pairs. Collections are the keys
//! `user-collections.<id>`; their `value` is JSON text with `name` and the app
//! ids `added` to it. Deleted entries, Steam's own "Hidden" collection and
//! dynamic collections (a saved filter, with no games of their own) are skipped.

use std::{fs, path::Path};

use avalon_core::{GameId, Shelf};
use serde::Deserialize;

use crate::SOURCE_NAME;

const PREFIX: &str = "user-collections.";
const STEAM_HIDDEN: &str = "hidden";

#[derive(Deserialize)]
struct Entry {
    #[serde(default)]
    value: Option<String>,
    #[serde(default)]
    is_deleted: bool,
}

#[derive(Deserialize)]
struct Collection {
    id: String,
    name: String,
    #[serde(default)]
    added: Vec<u32>,
    #[serde(default, rename = "filterSpec")]
    filter: Option<serde_json::Value>,
}

/// The collections stored in `userdata` (one account's folder). Unreadable
/// files give none: shelves only arrange, they never block.
pub fn read(userdata: &Path) -> Vec<Shelf> {
    let path = userdata
        .join("config")
        .join("cloudstorage")
        .join("cloud-storage-namespace-1.json");
    fs::read_to_string(path)
        .ok()
        .map(|text| parse(&text))
        .unwrap_or_default()
}

fn parse(text: &str) -> Vec<Shelf> {
    let Ok(entries) = serde_json::from_str::<Vec<(String, Entry)>>(text) else {
        return Vec::new();
    };
    entries
        .into_iter()
        .filter(|(key, entry)| key.starts_with(PREFIX) && !entry.is_deleted)
        .filter_map(|(_, entry)| serde_json::from_str::<Collection>(&entry.value?).ok())
        .filter(|collection| collection.id != STEAM_HIDDEN && collection.filter.is_none())
        .filter(|collection| !collection.added.is_empty())
        .map(|collection| Shelf {
            id: format!("{SOURCE_NAME}:{}", collection.id),
            name: collection.name,
            games: collection
                .added
                .iter()
                .map(|app_id| GameId::new(SOURCE_NAME, &app_id.to_string()))
                .collect(),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_static_collections() {
        let text = r#"[
            ["user-collections.favorite", {"key":"x","value":"{\"id\":\"favorite\",\"name\":\"Favorites\",\"added\":[10],\"removed\":[]}"}],
            ["user-collections.hidden", {"key":"x","value":"{\"id\":\"hidden\",\"name\":\"Hidden\",\"added\":[20],\"removed\":[]}"}],
            ["user-collections.uc-a", {"key":"x","value":"{\"id\":\"uc-a\",\"name\":\"Mafia\",\"added\":[50130,360430],\"removed\":[]}"}],
            ["user-collections.uc-b", {"key":"x","is_deleted":true}],
            ["user-collections.uc-c", {"key":"x","value":"{\"id\":\"uc-c\",\"name\":\"Empty\",\"added\":[],\"removed\":[]}"}],
            ["user-collections.uc-d", {"key":"x","value":"{\"id\":\"uc-d\",\"name\":\"Dynamic\",\"filterSpec\":{}}"}],
            ["collection-bootstrap-complete", {"key":"x","value":"true"}]
        ]"#;
        let shelves = parse(text);
        let names: Vec<_> = shelves.iter().map(|s| s.name.as_str()).collect();
        assert_eq!(names, ["Favorites", "Mafia"]);
        assert_eq!(shelves[1].id, "steam:uc-a");
        assert_eq!(
            shelves[1].games,
            [
                GameId::new("steam", "50130"),
                GameId::new("steam", "360430")
            ]
        );
    }
}
