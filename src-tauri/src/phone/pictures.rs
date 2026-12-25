//! The pictures a phone is shown, and the pages of a manual. A page of avalon's
//! names them as it would for itself (`{ "pictures": [...] }`, addresses of its
//! `asset` and `remote` schemes, best first); the phone gets one address in
//! place of them, which nobody can guess, and nothing else can be asked for.

use std::{
    collections::HashMap,
    fs,
    path::PathBuf,
    sync::{Arc, Mutex, PoisonError},
};

use percent_encoding::percent_decode_str;
use serde_json::Value;
use tauri::{AppHandle, Manager, http::Uri};

use super::secret;
use crate::remote_images::{RemoteImages, SCHEME};

/// So many are remembered; then it begins anew.
const MOST: usize = 600;

#[derive(Default)]
pub struct Shown(Mutex<Known>);

#[derive(Default)]
struct Known {
    addresses: HashMap<Vec<Source>, String>,
    sources: HashMap<String, Vec<Source>>,
}

#[derive(Clone, PartialEq, Eq, Hash)]
enum Source {
    File(PathBuf),
    /// Kept on this computer once it was downloaded (src/remote_images.rs).
    Remote(String),
}

impl Shown {
    /// Puts addresses for the phone in place of the pictures named in `value`.
    pub fn publish(&self, app: &AppHandle, value: Value) -> Value {
        match value {
            Value::Object(mut fields) => {
                if let Some(Value::Array(all)) = fields.get("pictures") {
                    let sources = (all.iter())
                        .filter_map(|address| source(app, address.as_str()?))
                        .collect::<Vec<_>>();
                    return if sources.is_empty() {
                        Value::Null
                    } else {
                        Value::String(self.address(sources))
                    };
                }
                for field in fields.values_mut() {
                    *field = self.publish(app, field.take());
                }
                Value::Object(fields)
            }
            Value::Array(all) => {
                Value::Array(all.into_iter().map(|one| self.publish(app, one)).collect())
            }
            other => other,
        }
    }

    /// The address of a file avalon itself found for the phone.
    pub fn file(&self, file: PathBuf) -> String {
        self.address(vec![Source::File(file)])
    }

    fn address(&self, sources: Vec<Source>) -> String {
        let mut known = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(address) = known.addresses.get(&sources) {
            return address.clone();
        }
        if known.sources.len() >= MOST {
            *known = Known::default();
        }
        let address = format!("/shown/{}", secret());
        known.addresses.insert(sources.clone(), address.clone());
        known.sources.insert(address.clone(), sources);
        address
    }

    /// What is at an address that was given out: the first of its pictures that is there, and what it is.
    pub fn read(&self, app: &AppHandle, address: &str) -> Option<(Vec<u8>, String)> {
        let sources = (self.0.lock().unwrap_or_else(PoisonError::into_inner))
            .sources
            .get(address)
            .cloned()?;
        sources.into_iter().find_map(|source| match source {
            Source::File(path) => {
                let bytes = fs::read(&path).ok()?;
                let kind = kind(&bytes)?;
                Some((bytes, kind.to_owned()))
            }
            Source::Remote(url) => {
                let answer = app
                    .state::<Arc<RemoteImages>>()
                    .respond(&url.parse::<Uri>().ok()?);
                let bytes = answer.status().is_success().then(|| answer.into_body())?;
                let kind = kind(&bytes)?;
                Some((bytes, kind.to_owned()))
            }
        })
    }
}

/// What a page names: a file it may read itself, or a picture from elsewhere.
fn source(app: &AppHandle, address: &str) -> Option<Source> {
    let (scheme, rest) = parts(address)?;
    if scheme == SCHEME {
        return Some(Source::Remote(format!("/{rest}")));
    }
    let path = PathBuf::from(percent_decode_str(rest).decode_utf8().ok()?.into_owned());
    app.asset_protocol_scope()
        .is_allowed(&path)
        .then_some(Source::File(path))
}

/// `http://asset.localhost/<what>` on Windows, `asset://localhost/<what>` elsewhere.
fn parts(address: &str) -> Option<(&str, &str)> {
    let address = address.split(['?', '#']).next()?;
    ["asset", SCHEME].into_iter().find_map(|scheme| {
        let rest = (address.strip_prefix(&format!("http://{scheme}.localhost/")))
            .or_else(|| address.strip_prefix(&format!("{scheme}://localhost/")))?;
        Some((scheme, rest))
    })
}

/// By how it begins, whatever it is called; only pictures and PDFs go out.
fn kind(bytes: &[u8]) -> Option<&'static str> {
    match bytes {
        [0xff, 0xd8, 0xff, ..] => Some("image/jpeg"),
        [0x89, b'P', b'N', b'G', ..] => Some("image/png"),
        [
            b'R',
            b'I',
            b'F',
            b'F',
            _,
            _,
            _,
            _,
            b'W',
            b'E',
            b'B',
            b'P',
            ..,
        ] => Some("image/webp"),
        [b'G', b'I', b'F', b'8', ..] => Some("image/gif"),
        [0, 0, 1, 0, ..] => Some("image/x-icon"),
        [b'%', b'P', b'D', b'F', ..] => Some("application/pdf"),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_names_pictures_as_it_loads_them() {
        assert_eq!(
            parts("http://asset.localhost/C%3A%5Ca.jpg?v=2"),
            Some(("asset", "C%3A%5Ca.jpg"))
        );
        assert_eq!(
            parts("remote://localhost/https%3A%2F%2Fx"),
            Some(("remote", "https%3A%2F%2Fx"))
        );
        assert_eq!(parts("https://example.com/a.jpg"), None);
    }

    #[test]
    fn only_pictures_and_manuals_go_out() {
        assert_eq!(kind(b"%PDF-1.4"), Some("application/pdf"));
        assert_eq!(kind(b"key = secret"), None);
    }

    #[test]
    fn the_same_picture_keeps_its_address() {
        let shown = Shown::default();
        let one = shown.file("a.png".into());
        assert_eq!(one, shown.file("a.png".into()));
        assert_ne!(one, shown.file("b.png".into()));
    }
}
