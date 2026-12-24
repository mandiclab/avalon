//! What Steam tells everyone about a game, no key and no sign-in: its store
//! page (what it is, who made it, when, with what controller) and the notes of
//! its latest patch. Kept on disk ([`crate::cache`]), so a game's page has
//! them offline too once they were read.

use std::{collections::HashMap, time::Duration};

use avalon_core::{Controller, PatchNotes, Reach, StorePage};
use serde::Deserialize;

use crate::{
    cache::{self, Cache},
    text,
};

const PAGE: &str = "https://store.steampowered.com/api/appdetails";
const NEWS: &str = "https://api.steampowered.com/ISteamNews/GetNewsForApp/v2/";

/// A store page hardly ever changes; patches come any day.
const PAGE_FRESH: Duration = Duration::from_secs(14 * 24 * 60 * 60);
const NEWS_FRESH: Duration = Duration::from_secs(6 * 60 * 60);

/// Categories of a game that can be played with a controller in part or in full.
const PARTIAL_CONTROLLER: u32 = 18;
const FULL_CONTROLLER: u32 = 28;
/// And with those of the PS4 and the PS5, by cable and over Bluetooth.
const DUALSHOCK: [u32; 2] = [55, 56];
const DUALSENSE: [u32; 2] = [57, 58];

pub fn page(cache: &Cache, app_id: u32) -> Option<StorePage> {
    cache.get(&format!("store-{app_id}"), PAGE_FRESH, || {
        parse_page(&cache::fetch(&format!("{PAGE}?appids={app_id}&l=english"))?)
    })
}

/// The latest post its makers marked as patch notes; none if they never wrote any.
pub fn patch_notes(cache: &Cache, app_id: u32) -> Option<PatchNotes> {
    cache
        .get(&format!("patch-{app_id}"), NEWS_FRESH, || {
            parse_news(&cache::fetch(&format!(
                "{NEWS}?appid={app_id}&count=1&maxlength=0&tags=patchnotes"
            ))?)
        })
        .flatten()
}

#[derive(Deserialize)]
struct Answer {
    success: bool,
    data: Option<Data>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Data {
    short_description: String,
    developers: Vec<String>,
    release_date: Release,
    genres: Vec<Genre>,
    controller_support: Option<String>,
    categories: Vec<Category>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Release {
    coming_soon: bool,
    date: String,
}

#[derive(Deserialize)]
struct Genre {
    description: String,
}

#[derive(Deserialize)]
struct Category {
    id: u32,
}

/// The page in an answer; an empty one for a game the store no longer has.
fn parse_page(text: &str) -> Option<StorePage> {
    let answers: HashMap<String, Answer> = serde_json::from_str(text).ok()?;
    let answer = answers.into_values().next()?;
    let data = answer.data.filter(|_| answer.success).unwrap_or_default();
    let category = |id| data.categories.iter().any(|category| category.id == id);
    let full = data.controller_support.as_deref() == Some("full") || category(FULL_CONTROLLER);
    let controller = if full {
        Some(Controller::Full)
    } else {
        category(PARTIAL_CONTROLLER).then_some(Controller::Partial)
    };
    let reach = |[cable, bluetooth]: [u32; 2]| {
        if category(bluetooth) {
            Some(Reach::Bluetooth)
        } else {
            category(cable).then_some(Reach::Cable)
        }
    };
    let (dualshock, dualsense) = (reach(DUALSHOCK), reach(DUALSENSE));
    Some(StorePage {
        description: Some(text::from_html(&data.short_description)).filter(|text| !text.is_empty()),
        developers: data.developers,
        released: Some(data.release_date)
            .filter(|release| !release.coming_soon && !release.date.is_empty())
            .map(|release| release.date),
        genres: data
            .genres
            .into_iter()
            .map(|genre| genre.description)
            .collect(),
        controller,
        dualshock,
        dualsense,
    })
}

#[derive(Deserialize)]
struct News {
    appnews: Posts,
}

#[derive(Deserialize)]
struct Posts {
    #[serde(default)]
    newsitems: Vec<Post>,
}

#[derive(Deserialize)]
struct Post {
    title: String,
    contents: String,
    date: u64,
}

/// The post in an answer, or that there is none.
fn parse_news(text: &str) -> Option<Option<PatchNotes>> {
    let news: News = serde_json::from_str(text).ok()?;
    Some(
        news.appnews
            .newsitems
            .into_iter()
            .next()
            .map(|post| PatchNotes {
                title: post.title,
                date: post.date,
                text: text::from_bbcode(&post.contents),
            })
            .filter(|notes| !notes.text.is_empty()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_store_page() {
        let text = r#"{"12210":{"success":true,"data":{"name":"GTA IV",
            "short_description":"Niko &amp; friends.","developers":["Rockstar North"],
            "release_date":{"coming_soon":false,"date":"24 Mar, 2020"},
            "genres":[{"id":"1","description":"Action"}],
            "categories":[{"id":2,"description":"Single-player"},{"id":18,"description":"Partial"},
                {"id":55,"description":"DS4"},{"id":57,"description":"DS5"},{"id":58,"description":"DS5"}]}}}"#;
        assert_eq!(
            parse_page(text),
            Some(StorePage {
                description: Some("Niko & friends.".into()),
                developers: vec!["Rockstar North".into()],
                released: Some("24 Mar, 2020".into()),
                genres: vec!["Action".into()],
                controller: Some(Controller::Partial),
                dualshock: Some(Reach::Cable),
                dualsense: Some(Reach::Bluetooth),
            })
        );
    }

    #[test]
    fn a_game_gone_from_the_store_has_an_empty_page() {
        assert_eq!(
            parse_page(r#"{"1":{"success":false}}"#),
            Some(StorePage::default())
        );
        assert_eq!(parse_page("null"), None);
    }

    #[test]
    fn reads_patch_notes() {
        let text = r#"{"appnews":{"appid":1,"newsitems":[{"title":"Update","contents":"[p]Fixed it[/p]","date":5}]}}"#;
        assert_eq!(
            parse_news(text),
            Some(Some(PatchNotes {
                title: "Update".into(),
                date: 5,
                text: "Fixed it".into()
            }))
        );
        assert_eq!(
            parse_news(r#"{"appnews":{"appid":1,"newsitems":[]}}"#),
            Some(None)
        );
    }
}
