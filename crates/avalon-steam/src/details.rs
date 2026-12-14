//! More about a game for its page, from the cache the Steam client keeps for
//! its own library pages (`userdata/<account>/config/librarycache/<appid>.json`):
//! the store's description and who made it. From disk: no sign-in, offline too.

use std::{fs, path::Path};

use avalon_core::GameDetails;
use serde::Deserialize;

/// What the signed-in account's cache says about `app_id`, if it has anything.
pub fn read(userdata: &Path, app_id: u32) -> Option<GameDetails> {
    let text = fs::read_to_string(
        userdata
            .join("config")
            .join("librarycache")
            .join(format!("{app_id}.json")),
    )
    .ok()?;
    parse(&text)
}

#[derive(Deserialize, Default)]
#[serde(default)]
struct Descriptions {
    #[serde(rename = "strFullDescription")]
    full: String,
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
    #[serde(rename = "rgPublishers")]
    publishers: Vec<Named>,
    #[serde(rename = "rgFranchises")]
    franchises: Vec<Named>,
}

fn parse(text: &str) -> Option<GameDetails> {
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
    let description = [descriptions.full, descriptions.snippet]
        .into_iter()
        .map(|text| plain(&text))
        .find(|text| !text.is_empty());
    let names = |list: Vec<Named>| {
        list.into_iter()
            .map(|named| named.name)
            .filter(|name| !name.is_empty())
            .collect::<Vec<_>>()
    };
    let details = GameDetails {
        description,
        developers: names(associations.developers),
        publishers: names(associations.publishers),
        franchise: names(associations.franchises).into_iter().next(),
    };
    (details != GameDetails::default()).then_some(details)
}

/// The store's text without its markup: line breaks and paragraphs kept,
/// tags dropped, the usual entities written out, blank runs squeezed.
fn plain(html: &str) -> String {
    let mut text = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(open) = rest.find('<') {
        text.push_str(&rest[..open]);
        let Some(close) = rest[open..].find('>') else {
            rest = "";
            break;
        };
        let tag = rest[open + 1..open + close]
            .trim_start_matches('/')
            .to_ascii_lowercase();
        let name = tag
            .split(|c: char| c.is_whitespace() || c == '/')
            .next()
            .unwrap_or("");
        if matches!(name, "br" | "p" | "h1" | "h2" | "h3" | "li" | "ul" | "div") {
            text.push('\n');
        }
        rest = &rest[open + close + 1..];
    }
    text.push_str(rest);
    let text = text
        .replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", " ")
        .replace('\r', "");
    // Paragraphs: lines with words, one blank line between them.
    text.split('\n')
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_description_and_makers() {
        let text = r#"[["descriptions",{"version":1,"data":{"strFullDescription":"<h2>Story</h2>Heists &amp; more.<br><br>Los Santos.","strSnippet":"Short"}}],
            ["associations",{"version":2,"data":{"rgDevelopers":[{"strName":"Rockstar North","strURL":null}],"rgPublishers":[],"rgFranchises":[{"strName":"GTA","strURL":null}]}}]]"#;
        let details = parse(text).unwrap();
        assert_eq!(
            details.description.as_deref(),
            Some("Story\n\nHeists & more.\n\nLos Santos.")
        );
        assert_eq!(details.developers, vec!["Rockstar North"]);
        assert_eq!(details.franchise.as_deref(), Some("GTA"));
    }

    #[test]
    fn nothing_known_is_none() {
        assert_eq!(parse(r#"[["achievements",{"data":{}}]]"#), None);
    }
}
