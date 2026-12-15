//! The `addon` URI scheme: `addon://localhost/<id>/<file>`
//! (`http://addon.localhost/<id>/<file>` on Windows) serves an addon's own
//! files, and `<id>/` the page its sandbox runs: avalon's addon API, then the
//! addon's script. `<id>/<song>?picture` serves the cover picture inside one
//! of its songs. Any other page of an addon (a shelf theme's scene) is held to
//! the same policy as the sandbox's own. Nothing outside the addon's folder can be reached.

use std::{
    fs::File,
    io::{self, Read, Seek, SeekFrom},
    path::Path,
    sync::MutexGuard,
};

use avalon_addons::{Addons, Manifest};
use percent_encoding::percent_decode_str;
use tauri::http::{Request, Response, StatusCode, header};

pub const SCHEME: &str = "addon";
const HTML: &str = "text/html; charset=utf-8";

/// What avalon gives every addon (`window.avalon`).
const API_SCRIPT: &str = include_str!("addon-api.js");
const API_PATH: &str = "__avalon/addon-api.js";

/// An addon may only load its own files and has no network. It may also read
/// its own files' bytes (`fetch`), but no other addon's: `connect-src` is
/// limited to its folder, under both forms of the scheme's address.
fn page_policy(id: &str) -> String {
    format!(
        "default-src 'self'; script-src 'self'; style-src 'self' 'unsafe-inline'; \
         img-src 'self' data:; media-src 'self'; \
         connect-src http://{SCHEME}.localhost/{id}/ {SCHEME}://localhost/{id}/"
    )
}

/// `addons` gives the installed addons, held only as long as it takes to find
/// what was asked for.
pub fn respond<'a>(
    addons: impl Fn() -> MutexGuard<'a, Addons>,
    request: &Request<Vec<u8>>,
) -> Response<Vec<u8>> {
    let path = percent_decode_str(request.uri().path().trim_start_matches('/')).decode_utf8_lossy();
    if path == API_PATH {
        return ok("text/javascript", API_SCRIPT.as_bytes().to_vec());
    }
    let (id, file) = path.split_once('/').unwrap_or((&path, ""));
    if file.is_empty() {
        return page(&addons(), id);
    }
    let Ok(path) = addons().file(id, file) else {
        return not_found();
    };
    if request.uri().query() == Some("picture") {
        return match avalon_addons::tags::picture(&path) {
            Some((bytes, kind)) => ok(kind, bytes),
            None => not_found(),
        };
    }
    let mut response = serve(request, &path).unwrap_or_else(|_| not_found());
    if content_type(&path) == HTML {
        let policy = page_policy(id).parse().expect("an installed addon's id is plain");
        response.headers_mut().insert(header::CONTENT_SECURITY_POLICY, policy);
    }
    response
}

/// The page an addon runs in: avalon's API first, then the addon's script.
fn page(addons: &Addons, id: &str) -> Response<Vec<u8>> {
    let Ok(manifest) = addons.path(id).and_then(|dir| Manifest::read(&dir)) else {
        return not_found();
    };
    let html = format!(
        "<!doctype html><meta charset=\"utf-8\"><script src=\"/{API_PATH}\"></script><script src=\"{}\"></script>",
        manifest.main.replace('"', "")
    );
    Response::builder()
        .header(header::CONTENT_TYPE, HTML)
        .header(header::CONTENT_SECURITY_POLICY, page_policy(id))
        .header(header::CACHE_CONTROL, "no-store")
        .body(html.into_bytes())
        .expect("static response parts are valid")
}

/// Most bytes one range answer carries when the player asks for "the rest":
/// it asks again as it plays, so a long song is never read whole at once.
const RANGE_CHUNK: u64 = 4 * 1024 * 1024;

/// Serves a file, or just the part asked for (audio and video players ask in
/// ranges); only that part is read from disk. The sandbox has an origin of its
/// own, so without `Access-Control-Allow-Origin` it could play a song but not
/// read its bytes (the page's policy still keeps it to its own folder).
fn serve(request: &Request<Vec<u8>>, path: &Path) -> io::Result<Response<Vec<u8>>> {
    let mut file = File::open(path)?;
    let len = file.metadata()?.len();
    let kind = content_type(path);
    let asked = request
        .headers()
        .get(header::RANGE)
        .and_then(|value| value.to_str().ok());
    let Some(asked) = asked else {
        let mut bytes = Vec::with_capacity(len as usize);
        file.read_to_end(&mut bytes)?;
        return Ok(Response::builder()
            .header(header::CONTENT_TYPE, kind)
            .header(header::ACCEPT_RANGES, "bytes")
            .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
            .header(header::CACHE_CONTROL, "no-cache")
            .body(bytes)
            .expect("static response parts are valid"));
    };
    let Some((start, end)) = parse_range(asked, len) else {
        return Ok(Response::builder()
            .status(StatusCode::RANGE_NOT_SATISFIABLE)
            .header(header::CONTENT_RANGE, format!("bytes */{len}"))
            .body(Vec::new())
            .expect("static response parts are valid"));
    };
    let mut bytes = vec![0; (end - start + 1) as usize];
    file.seek(SeekFrom::Start(start))?;
    file.read_exact(&mut bytes)?;
    Ok(Response::builder()
        .status(StatusCode::PARTIAL_CONTENT)
        .header(header::CONTENT_TYPE, kind)
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, "*")
        .header(header::CONTENT_RANGE, format!("bytes {start}-{end}/{len}"))
        .body(bytes)
        .expect("static response parts are valid"))
}

/// `bytes=start-end`, `bytes=start-` or `bytes=-suffix`, within `len`. An
/// open end ("the rest") is cut to `RANGE_CHUNK`.
fn parse_range(value: &str, len: u64) -> Option<(u64, u64)> {
    let (start, end) = value
        .strip_prefix("bytes=")?
        .split(',')
        .next()?
        .trim()
        .split_once('-')?;
    let last = len.checked_sub(1)?;
    let (start, end) = match (start.parse::<u64>().ok(), end.parse::<u64>().ok()) {
        (Some(start), Some(end)) => (start, end.min(last)),
        (Some(start), None) => (start, last.min(start.saturating_add(RANGE_CHUNK - 1))),
        (None, Some(suffix)) => (len.saturating_sub(suffix), last),
        (None, None) => return None,
    };
    (start <= end).then_some((start, end))
}

fn ok(kind: &str, body: Vec<u8>) -> Response<Vec<u8>> {
    Response::builder()
        .header(header::CONTENT_TYPE, kind)
        .body(body)
        .expect("static response parts are valid")
}

fn not_found() -> Response<Vec<u8>> {
    Response::builder()
        .status(StatusCode::NOT_FOUND)
        .body(Vec::new())
        .expect("static response parts are valid")
}

fn content_type(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "js" | "mjs" => "text/javascript",
        "json" => "application/json",
        "html" => HTML,
        "css" => "text/css",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "svg" => "image/svg+xml",
        "mp3" => "audio/mpeg",
        "flac" => "audio/flac",
        "ogg" | "oga" | "opus" => "audio/ogg",
        "wav" => "audio/wav",
        "m4a" => "audio/mp4",
        "aac" => "audio/aac",
        "webm" => "audio/webm",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::{RANGE_CHUNK, parse_range};

    #[test]
    fn parses_ranges() {
        assert_eq!(parse_range("bytes=0-", 10), Some((0, 9)));
        assert_eq!(parse_range("bytes=2-4", 10), Some((2, 4)));
        assert_eq!(parse_range("bytes=5-100", 10), Some((5, 9)));
        assert_eq!(parse_range("bytes=-3", 10), Some((7, 9)));
        assert_eq!(parse_range("bytes=11-", 10), None);
        assert_eq!(parse_range("bytes=0-", 0), None);
        let big = 100 * RANGE_CHUNK;
        assert_eq!(parse_range("bytes=0-", big), Some((0, RANGE_CHUNK - 1)));
    }
}
