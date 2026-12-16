//! A game's manual: many older games have theirs on Steam's servers, open to
//! everyone. `store.steampowered.com/manual/<app id>` sends on to the file (a
//! PDF, sometimes a picture), or to the store's front page when there is none.

use std::time::Duration;

use crate::cache::{self, Cache};

const PAGE: &str = "https://store.steampowered.com/manual";

/// Manuals hardly ever come or change.
const FRESH: Duration = Duration::from_secs(14 * 24 * 60 * 60);

/// What avalon can show.
const KINDS: [&str; 4] = [".pdf", ".jpg", ".jpeg", ".png"];

/// Where the manual's file is; none if the game has no manual on Steam.
pub fn address(cache: &Cache, app_id: u32) -> Option<String> {
    cache
        .get(&format!("manual-{app_id}"), FRESH, || {
            cache::redirect(&format!("{PAGE}/{app_id}")).map(|to| file(&to))
        })
        .flatten()
}

/// The address Steam sent on to, if it is a manual's file.
fn file(to: &str) -> Option<String> {
    let path = to.split('?').next()?.to_lowercase();
    let found = path.starts_with("https://")
        && path.contains("/manuals/")
        && KINDS.iter().any(|kind| path.ends_with(kind));
    found.then(|| encoded(to))
}

/// Steam writes the files' names as they are, spaces and brackets too.
fn encoded(address: &str) -> String {
    let mut out = String::with_capacity(address.len());
    for byte in address.bytes() {
        if byte.is_ascii_alphanumeric() || b"-._~:/?&=%+,;@!$'()*".contains(&byte) {
            out.push(byte.into());
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_a_manual_from_the_front_page() {
        assert_eq!(file("https://store.steampowered.com/"), None);
        assert_eq!(file("https://example.com/manuals/read.html"), None);
        assert_eq!(
            file("https://shared.fastly.steamstatic.com/apps/1/manuals/A b[1].PDF?t=5"),
            Some(
                "https://shared.fastly.steamstatic.com/apps/1/manuals/A%20b%5B1%5D.PDF?t=5".into()
            )
        );
    }
}
