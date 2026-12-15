//! Plain text out of what Steam writes with markup: HTML on store pages, its
//! own BBCode in news posts.

/// A store text without its markup, on one line.
pub fn from_html(html: &str) -> String {
    let mut text = String::with_capacity(html.len());
    let mut rest = html;
    while let Some(open) = rest.find('<') {
        text.push_str(&rest[..open]);
        // A tag may be all that keeps two words apart (a line break).
        text.push(' ');
        rest = rest[open..]
            .find('>')
            .map_or("", |close| &rest[open + close + 1..]);
    }
    text.push_str(rest);
    unescape(&text)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// Tags of Steam's BBCode that start a new line.
const LINES: [&str; 11] = [
    "p", "h1", "h2", "h3", "h4", "list", "olist", "quote", "tr", "hr", "br",
];
/// Tags that only dress the words in them.
const DRESS: [&str; 12] = [
    "b", "i", "u", "s", "strike", "url", "table", "td", "th", "code", "noparse", "spoiler",
];
/// Tags whose content is not words (a picture's address).
const MEDIA: [&str; 4] = ["img", "previewyoutube", "video", "carousel"];

/// A news post without its markup: one paragraph or list item a line, list
/// items marked with a dot, pictures and videos left out.
pub fn from_bbcode(post: &str) -> String {
    let mut text = String::with_capacity(post.len());
    let mut rest = post;
    while let Some(open) = rest.find('[') {
        // \[ is a bracket that is meant to be read.
        if let Some(before) = rest[..open].strip_suffix('\\') {
            text.push_str(before);
            text.push('[');
            rest = &rest[open + 1..];
            continue;
        }
        text.push_str(&rest[..open]);
        let Some(close) = rest[open..].find(']') else {
            rest = &rest[open..];
            break;
        };
        let tag = &rest[open + 1..open + close];
        let after = &rest[open + close + 1..];
        let closing = tag.starts_with('/');
        let name = tag
            .trim_start_matches('/')
            .split(|c: char| c == '=' || c.is_whitespace())
            .next()
            .unwrap_or("")
            .to_ascii_lowercase();
        rest = after;
        if name == "*" {
            text.push_str(if closing { "\n" } else { "\n\u{2022} " });
        } else if LINES.contains(&name.as_str()) {
            // A paragraph inside a list item stays on the item's line.
            if closing || !text.ends_with("\u{2022} ") {
                text.push('\n');
            }
        } else if MEDIA.contains(&name.as_str()) {
            let end = format!("[/{name}]");
            if !closing && let Some(at) = after.to_ascii_lowercase().find(&end) {
                rest = &after[at + end.len()..];
            }
        } else if !DRESS.contains(&name.as_str()) {
            // Not a tag at all, like a date in brackets.
            text.push('[');
            text.push_str(tag);
            text.push(']');
        }
    }
    text.push_str(rest);
    unescape(&text)
        .replace("\\]", "]")
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && *line != "\u{2022}")
        .collect::<Vec<_>>()
        .join("\n")
}

/// The usual entities written out.
fn unescape(text: &str) -> String {
    text.replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&nbsp;", " ")
        .replace("&reg;", "\u{ae}")
        .replace("&trade;", "\u{2122}")
        // Last, so that an escaped entity is not written out twice.
        .replace("&amp;", "&")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn html_becomes_one_line() {
        assert_eq!(
            from_html("<h2>Story</h2>Heists &amp; more.<br><br>Los  Santos."),
            "Story Heists & more. Los Santos."
        );
    }

    #[test]
    fn bbcode_becomes_lines() {
        let post = "[p]\\[ MAPS ][/p][p]Cobblestone[/p][list][*][p]Fixed [b]a spot[/b][/p][/*][*]Second\n[/list]\
                    [September 17, 2024] - PC[img]{STEAM_CLAN_IMAGE}/1/a.png[/img]";
        assert_eq!(
            from_bbcode(post),
            "[ MAPS ]\nCobblestone\n\u{2022} Fixed a spot\n\u{2022} Second\n[September 17, 2024] - PC"
        );
    }
}
