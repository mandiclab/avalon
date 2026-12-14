//! The player's Steam friends: who is online and what they are playing.
//!
//! Steam keeps the friends list on its servers, not on this computer, so this
//! is the one thing that asks the Steam Web API, with the player's own key
//! (made once at steamcommunity.com/dev/apikey). A key can only read public
//! profile data: it cannot sign in, buy or change anything. avalon never asks
//! for a password.

use std::time::Duration;

use avalon_core::Image;
use serde::{Deserialize, Serialize};

/// Where a key is made.
pub const KEY_PAGE: &str = "https://steamcommunity.com/dev/apikey";
const API: &str = "https://api.steampowered.com";
const TIMEOUT: Duration = Duration::from_secs(8);
/// Player summaries are asked in groups of at most this many.
const SUMMARIES_AT_ONCE: usize = 100;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Friend {
    pub steam_id: String,
    pub name: String,
    pub avatar: Option<Image>,
    pub status: Status,
    /// The game they are in, by name, if any.
    pub playing: Option<String>,
    /// Its Steam app id, if Steam knows it.
    pub playing_app_id: Option<u32>,
    /// Unix seconds when last online (for those offline), if known.
    pub last_online: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Status {
    Offline,
    Online,
    Busy,
    Away,
}

/// Why the friends could not be had.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FriendsError {
    /// Steam refused the key (mistyped, or revoked).
    BadKey,
    /// The friends list is not public, so even its owner's key cannot read it.
    Private,
    /// Steam could not be reached.
    Offline,
}

impl std::fmt::Display for FriendsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::BadKey => "Steam didn't accept this key",
            Self::Private => {
                "Your friends list is private on Steam. Make it public to see friends here"
            }
            Self::Offline => "Can't reach Steam right now",
        })
    }
}

/// Opens the page where a key is made, in the default browser.
pub fn open_key_page() {
    let _ = open::that_detached(KEY_PAGE);
}

/// The first Web API key in `text` (32 hexadecimal digits), as pasted: the
/// page around it may come along.
pub fn find_key(text: &str) -> Option<String> {
    text.split(|c: char| !c.is_ascii_hexdigit())
        .find(|word| word.len() == 32)
        .map(str::to_ascii_uppercase)
}

/// The friends of the account `steam_id`, asked with `key`: in a game first,
/// then online, then the rest, each group by name.
pub fn list(key: &str, steam_id: u64) -> Result<Vec<Friend>, FriendsError> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(TIMEOUT))
        .http_status_as_error(false)
        .build()
        .into();
    let get = |url: String| -> Result<String, FriendsError> {
        let mut response = agent.get(url).call().map_err(|_| FriendsError::Offline)?;
        match response.status().as_u16() {
            200 => response
                .body_mut()
                .read_to_string()
                .map_err(|_| FriendsError::Offline),
            401 => Err(FriendsError::Private),
            403 => Err(FriendsError::BadKey),
            _ => Err(FriendsError::Offline),
        }
    };
    let ids = friend_ids(&get(format!(
        "{API}/ISteamUser/GetFriendList/v1/?key={key}&steamid={steam_id}&relationship=friend"
    ))?);
    let mut friends = Vec::with_capacity(ids.len());
    for group in ids.chunks(SUMMARIES_AT_ONCE) {
        let text = get(format!(
            "{API}/ISteamUser/GetPlayerSummaries/v2/?key={key}&steamids={}",
            group.join(",")
        ))?;
        friends.extend(summaries(&text));
    }
    friends.sort_by_cached_key(|friend| (rank(friend), friend.name.to_lowercase()));
    Ok(friends)
}

fn rank(friend: &Friend) -> u8 {
    match (friend.playing.is_some(), friend.status) {
        (true, _) => 0,
        (false, Status::Online) => 1,
        (false, Status::Busy | Status::Away) => 2,
        (false, Status::Offline) => 3,
    }
}

#[derive(Deserialize)]
struct FriendList {
    friendslist: Friends,
}

#[derive(Deserialize)]
struct Friends {
    #[serde(default)]
    friends: Vec<FriendId>,
}

#[derive(Deserialize)]
struct FriendId {
    steamid: String,
}

fn friend_ids(text: &str) -> Vec<String> {
    serde_json::from_str::<FriendList>(text)
        .map(|list| {
            list.friendslist
                .friends
                .into_iter()
                .map(|f| f.steamid)
                .collect()
        })
        .unwrap_or_default()
}

#[derive(Deserialize)]
struct Summaries {
    response: Players,
}

#[derive(Deserialize)]
struct Players {
    #[serde(default)]
    players: Vec<Player>,
}

#[derive(Deserialize)]
struct Player {
    steamid: String,
    personaname: String,
    #[serde(default)]
    avatarfull: Option<String>,
    #[serde(default)]
    personastate: u8,
    #[serde(default)]
    lastlogoff: Option<u64>,
    #[serde(default)]
    gameextrainfo: Option<String>,
    #[serde(default)]
    gameid: Option<String>,
}

fn summaries(text: &str) -> Vec<Friend> {
    let Ok(summaries) = serde_json::from_str::<Summaries>(text) else {
        return Vec::new();
    };
    summaries
        .response
        .players
        .into_iter()
        .map(|player| {
            let status = match player.personastate {
                0 => Status::Offline,
                2 => Status::Busy,
                3 | 4 => Status::Away,
                _ => Status::Online,
            };
            Friend {
                steam_id: player.steamid,
                name: player.personaname,
                avatar: player
                    .avatarfull
                    .filter(|url| url.starts_with("https://"))
                    .map(Image::Url),
                status,
                playing: player.gameextrainfo.filter(|name| !name.is_empty()),
                playing_app_id: player.gameid.and_then(|id| id.parse().ok()),
                last_online: (status == Status::Offline)
                    .then_some(player.lastlogoff)
                    .flatten(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_a_key_in_what_was_pasted() {
        assert_eq!(
            find_key("Key: 0123456789abcdef0123456789ABCDEF  Domain Name: avalon"),
            Some("0123456789ABCDEF0123456789ABCDEF".to_owned())
        );
        assert_eq!(find_key("too short: 0123abcd"), None);
    }

    #[test]
    fn reads_friends_and_what_they_play() {
        assert_eq!(
            friend_ids(
                r#"{"friendslist":{"friends":[{"steamid":"1","relationship":"friend","friend_since":0}]}}"#
            ),
            vec!["1"]
        );
        let players = summaries(
            r#"{"response":{"players":[
                {"steamid":"1","personaname":"Marko","avatarfull":"https://a/1.jpg","personastate":1,"gameextrainfo":"Portal 2","gameid":"620"},
                {"steamid":"2","personaname":"Jovan","personastate":0,"lastlogoff":1700000000}]}}"#,
        );
        assert_eq!(players[0].playing.as_deref(), Some("Portal 2"));
        assert_eq!(players[0].playing_app_id, Some(620));
        assert_eq!(players[1].status, Status::Offline);
        assert_eq!(players[1].last_online, Some(1700000000));
    }
}
