//! The player's wishlist, from Steam's public pages: no key and no sign-in,
//! only the account's number. A private wishlist reads as an empty one.
//!
//! What each game on it costs, until when, what it is called and what it looks
//! like comes from the store, for the country the store takes this computer to
//! be in. Kept on disk ([`crate::cache`]).

use std::time::Duration;

use avalon_core::{Artwork, GameId, Image, Price, Soon, Wished, Wishlist, Within};
use percent_encoding::{NON_ALPHANUMERIC, utf8_percent_encode};
use serde::Deserialize;

use crate::{
    SOURCE_NAME,
    cache::{self, Cache},
};

const LIST: &str = "https://api.steampowered.com/IWishlistService/GetWishlist/v1/";
const ITEMS: &str = "https://api.steampowered.com/IStoreBrowseService/GetItems/v1/";
/// A small page of the store: every one says which country it is shown for.
const STORE: &str = "https://store.steampowered.com/about/";
const ART: &str = "https://shared.steamstatic.com/store_item_assets/";

const FRESH: Duration = Duration::from_secs(6 * 60 * 60);
const COUNTRY_FRESH: Duration = Duration::from_secs(7 * 24 * 60 * 60);

/// A subscription in the store, which names it only by its number.
const EA_PLAY: u32 = 1_289_670;

/// Games asked about at once.
const AT_ONCE: usize = 50;
/// Games looked at: the first this many the player would want.
const MOST: usize = 500;

pub fn read(cache: &Cache, steam_id: u64) -> Option<Wishlist> {
    cache.get(&format!("wished-{steam_id}"), FRESH, || {
        let country = cache.get("country", COUNTRY_FRESH, || {
            parse_country(&cache::fetch(STORE)?)
        })?;
        let entries = parse_list(&cache::fetch(&format!("{LIST}?steamid={steam_id}"))?)?;
        let mut games = Vec::new();
        for entries in entries.chunks(AT_ONCE) {
            games.extend(parse_items(
                &cache::fetch(&items_address(entries, &country))?,
                entries,
            )?);
        }
        Some(Wishlist { country, games })
    })
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
struct Entry {
    appid: u32,
    /// Its place, from 1; 0 when the player never put it in one.
    #[serde(default)]
    priority: u32,
}

fn items_address(entries: &[Entry], country: &str) -> String {
    let ids: Vec<_> = entries
        .iter()
        .map(|entry| serde_json::json!({ "appid": entry.appid }))
        .collect();
    let asked = serde_json::json!({
        "ids": ids,
        "context": { "language": "english", "country_code": country },
        "data_request": {
            "include_assets": true,
            "include_release": true,
            "include_all_purchase_options": true,
        },
    });
    let asked = asked.to_string();
    format!(
        "{ITEMS}?input_json={}",
        utf8_percent_encode(&asked, NON_ALPHANUMERIC)
    )
}

/// `COUNTRY&quot;:&quot;RS&quot;` in a page of the store.
fn parse_country(page: &str) -> Option<String> {
    let (_, rest) = page.split_once("COUNTRY&quot;:&quot;")?;
    rest.get(..2)
        .filter(|code| code.bytes().all(|byte| byte.is_ascii_uppercase()))
        .map(str::to_owned)
}

/// The list in an answer, those put in a place first, then the rest as they are.
fn parse_list(text: &str) -> Option<Vec<Entry>> {
    #[derive(Deserialize)]
    struct Answer {
        response: List,
    }
    #[derive(Deserialize)]
    struct List {
        #[serde(default)]
        items: Vec<Entry>,
    }
    let mut entries = serde_json::from_str::<Answer>(text).ok()?.response.items;
    entries.sort_by_key(|entry| match entry.priority {
        0 => u32::MAX,
        place => place,
    });
    entries.truncate(MOST);
    Some(entries)
}

#[derive(Deserialize)]
struct Answer {
    response: Items,
}

#[derive(Deserialize)]
struct Items {
    #[serde(default)]
    store_items: Vec<Item>,
}

#[derive(Deserialize)]
struct Item {
    #[serde(default)]
    appid: u32,
    /// Not there: the store no longer has it, or not in this country.
    name: Option<String>,
    #[serde(default)]
    assets: Assets,
    #[serde(default)]
    release: Release,
    #[serde(default)]
    is_free: bool,
    /// The game itself, at what the store shows for it. The least of all ways
    /// to pay is not it: there are passes, add-ons and points among them.
    best_purchase_option: Option<Offer>,
    #[serde(default)]
    purchase_options: Vec<Way>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Assets {
    /// `steam/apps/<appid>/${FILENAME}?t=...`
    asset_url_format: Option<String>,
    header: Option<String>,
    library_capsule: Option<String>,
    library_hero: Option<String>,
    library_hero_2x: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Release {
    steam_release_date: Option<u64>,
    is_coming_soon: bool,
    /// How its date is to be written: `date_full`, `date_month`, `date_quarter`,
    /// `date_year`, or a text without one (`text_tba`, `text_comingsoon`).
    coming_soon_display: String,
}

impl Release {
    /// Out: since when; else when it is to be.
    fn when(&self) -> (Option<u64>, Option<Soon>) {
        if !self.is_coming_soon {
            return (self.steam_release_date, None);
        }
        let within = match self.coming_soon_display.as_str() {
            "date_full" => Some(Within::Day),
            "date_month" => Some(Within::Month),
            "date_quarter" => Some(Within::Quarter),
            "date_year" => Some(Within::Year),
            _ => None,
        };
        let soon = within.zip(self.steam_release_date);
        let soon = soon.map(|(within, at)| Soon {
            at: Some(at),
            within,
        });
        (None, Some(soon.unwrap_or_default()))
    }
}

/// One of the ways to have it.
#[derive(Deserialize)]
struct Way {
    /// The subscription it comes with.
    free_with_master_sub_appid: Option<u32>,
}

#[derive(Deserialize)]
struct Offer {
    #[serde(default)]
    final_price_in_cents: String,
    #[serde(default)]
    formatted_final_price: String,
    formatted_original_price: Option<String>,
    #[serde(default)]
    discount_pct: u32,
    #[serde(default)]
    active_discounts: Vec<Discount>,
}

#[derive(Deserialize)]
struct Discount {
    discount_end_date: Option<u64>,
}

fn parse_items(text: &str, entries: &[Entry]) -> Option<Vec<Wished>> {
    let items = serde_json::from_str::<Answer>(text)
        .ok()?
        .response
        .store_items;
    let wished = items.into_iter().filter_map(|item| {
        let place = entries.iter().find(|entry| entry.appid == item.appid)?;
        let (released, soon) = item.release.when();
        Some(Wished {
            game: GameId::new(SOURCE_NAME, &item.appid.to_string()),
            title: item.name?,
            artwork: artwork(item.appid, item.assets),
            rank: Some(place.priority).filter(|&place| place > 0),
            released,
            soon,
            subscription: item
                .purchase_options
                .iter()
                .find_map(|way| way.free_with_master_sub_appid)
                .map(|app_id| match app_id {
                    EA_PLAY => "EA Play".to_owned(),
                    _ => "Subscription".to_owned(),
                }),
            price: item.best_purchase_option.and_then(price),
            free: item.is_free,
        })
    });
    Some(wished.collect())
}

fn artwork(app_id: u32, assets: Assets) -> Artwork {
    let address = |file: Option<&String>| {
        let path = assets.asset_url_format.as_ref()?;
        Some(Image::Url(format!(
            "{ART}{}",
            path.replace("${FILENAME}", file?)
        )))
    };
    let images = |files: &[&Option<String>]| {
        files
            .iter()
            .filter_map(|file| address(file.as_ref()))
            .collect()
    };
    Artwork {
        cover: images(&[&assets.library_capsule]),
        hero: images(&[
            &assets.library_hero_2x,
            &assets.library_hero,
            &assets.header,
        ]),
        logo: vec![Image::Url(format!("{ART}steam/apps/{app_id}/logo.png"))],
        custom: false,
    }
}

fn price(offer: Offer) -> Option<Price> {
    Some(Price {
        cents: offer.final_price_in_cents.parse().ok()?,
        before: offer
            .formatted_original_price
            .unwrap_or_else(|| offer.formatted_final_price.clone()),
        now: offer.formatted_final_price,
        percent: offer.discount_pct,
        ends: offer
            .active_discounts
            .iter()
            .filter_map(|discount| discount.discount_end_date)
            .min(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_country_and_the_list() {
        assert_eq!(
            parse_country("{&quot;COUNTRY&quot;:&quot;RS&quot;,&quot;x"),
            Some("RS".into())
        );
        assert_eq!(parse_country("<html>"), None);

        let text = r#"{"response":{"items":[{"appid":1,"priority":0,"date_added":5},
            {"appid":2,"priority":2},{"appid":3,"priority":1}]}}"#;
        let ids: Vec<u32> = parse_list(text).unwrap().iter().map(|e| e.appid).collect();
        assert_eq!(ids, [3, 2, 1]);
        // Private, or nothing on it.
        assert_eq!(parse_list(r#"{"response":{}}"#), Some(Vec::new()));
        assert_eq!(parse_list("nothing"), None);
    }

    #[test]
    fn reads_what_games_cost() {
        let entry = |appid, priority| Entry { appid, priority };
        let text = r#"{"response":{"store_items":[
            {"appid":10,"name":"Bully","assets":{"asset_url_format":"steam/apps/10/${FILENAME}?t=1","library_hero":"hero.jpg"},
             "release":{"steam_release_date":7},
             "best_purchase_option":{"packageid":7,"final_price_in_cents":"349","formatted_final_price":"3,49€",
                "formatted_original_price":"9,99€","discount_pct":65,"active_discounts":[{"discount_end_date":90}]},
             "purchase_options":[{"packageid":6,"final_price_in_cents":"0","formatted_final_price":"0,00€","is_free_license":true}]},
            {"appid":20,"name":"Later","release":{"steam_release_date":99,"is_coming_soon":true,"coming_soon_display":"date_quarter"}},
            {"id":30,"success":15},
            {"appid":40,"name":"Some day","release":{"steam_release_date":99,"is_coming_soon":true,"coming_soon_display":"text_tba"}},
            {"appid":50,"name":"Free","is_free":true,"release":{"steam_release_date":7}},
            {"appid":60,"name":"Gone","unlisted":true,"release":{"steam_release_date":7}},
            {"appid":70,"name":"Subscribed","release":{"steam_release_date":7},"purchase_options":[
               {"packageid":8,"final_price_in_cents":"0","formatted_final_price":"0,00€","free_with_master_sub_appid":1289670},
               {"packageid":9,"final_price_in_cents":"99","formatted_final_price":"0,99€"}]}]}}"#;
        let entries =
            [10, 20, 30, 40, 50, 60, 70].map(|appid| entry(appid, u32::from(appid == 10)));
        let wished = parse_items(text, &entries).unwrap();
        assert_eq!(wished.len(), 6);
        assert_eq!(wished[0].rank, Some(1));
        assert_eq!(wished[0].released, Some(7));
        assert_eq!(
            wished[0].artwork.hero,
            [Image::Url(format!("{ART}steam/apps/10/hero.jpg?t=1"))]
        );
        assert_eq!(
            wished[0].price,
            Some(Price {
                now: "3,49€".into(),
                cents: 349,
                before: "9,99€".into(),
                percent: 65,
                ends: Some(90),
            })
        );
        assert_eq!((wished[1].released, &wished[1].price), (None, &None));
        let quarter = Soon {
            at: Some(99),
            within: Within::Quarter,
        };
        assert_eq!(wished[1].soon, Some(quarter));
        // A date that is not to be shown is none.
        assert_eq!(wished[2].soon, Some(Soon::default()));
        assert!(wished[3].free && wished[3].soon.is_none());
        assert_eq!(
            (wished[4].free, wished[4].soon, &wished[4].price),
            (false, None, &None)
        );
        assert_eq!(wished[5].price, None);
        assert_eq!(wished[5].subscription.as_deref(), Some("EA Play"));
    }
}
