//! What the phones speak to: a small web server for the page itself, the
//! pictures on it, and one lasting line to each phone (a WebSocket). It answers
//! only those on the home network, and only under this computer's own address,
//! so no page from elsewhere can have a browser in the house ask it anything.
//! Over that line nothing is heard until the key has been shown.

use std::{
    io::{self, BufRead, BufReader, Read, Write},
    net::{IpAddr, Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream},
    sync::{
        Arc, Mutex, PoisonError,
        atomic::{AtomicBool, AtomicUsize, Ordering},
        mpsc::{self, Sender},
    },
    thread,
    time::Duration,
};

use serde::Deserialize;
use tungstenite::{
    Message, WebSocket,
    handshake::derive_accept_key,
    protocol::{Role, WebSocketConfig},
};

use super::{Phones, Pressed, is_near};

/// The same each time, so a phone that kept the page finds it again; the next ones if it is taken.
const PORTS: std::ops::Range<u16> = 47800..47810;
/// Together, pages, pictures and lines.
const MOST: usize = 48;
const HEAD_LONG: u64 = 16 * 1024;
const MESSAGE_LONG: usize = 16 * 1024;
/// To ask for something, and to show the key.
const ASKS_WITHIN: Duration = Duration::from_secs(8);
/// A phone says that it is there oftener than this (ui/src/phone/line.svelte.ts).
const SILENT: Duration = Duration::from_secs(25);

pub struct Server {
    pub port: u16,
    over: Arc<AtomicBool>,
}

/// What is said to a phone, in the order it was said, by a thread of its own.
pub struct Out {
    says: Sender<Option<String>>,
}

impl Out {
    pub fn send(&self, message: String) {
        let _ = self.says.send(Some(message));
    }

    pub fn close(&self) {
        let _ = self.says.send(None);
    }
}

impl Server {
    pub fn start(phones: &Arc<Phones>) -> io::Result<Self> {
        let listener = PORTS
            .map(|port| TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)))
            .reduce(Result::or)
            .expect("there are ports to try")?;
        let port = listener.local_addr()?.port();
        let over = Arc::new(AtomicBool::new(false));
        let (phones, ended) = (Arc::clone(phones), Arc::clone(&over));
        thread::spawn(move || {
            let busy = Arc::new(AtomicUsize::new(0));
            for stream in listener.incoming() {
                if ended.load(Ordering::SeqCst) {
                    return;
                }
                let Ok(stream) = stream else {
                    thread::sleep(Duration::from_millis(100));
                    continue;
                };
                let near = stream.peer_addr().is_ok_and(|from| is_near(from.ip()));
                if !near || busy.load(Ordering::SeqCst) >= MOST {
                    continue;
                }
                busy.fetch_add(1, Ordering::SeqCst);
                let (phones, busy) = (Arc::clone(&phones), Arc::clone(&busy));
                thread::spawn(move || {
                    // Whoever does not speak properly is not answered.
                    let _ = answer(&phones, stream);
                    busy.fetch_sub(1, Ordering::SeqCst);
                });
            }
        });
        Ok(Self { port, over })
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.over.store(true, Ordering::SeqCst);
        // It waits for someone to come: this one lets it see that it is over.
        let own = SocketAddr::from((Ipv4Addr::LOCALHOST, self.port));
        let _ = TcpStream::connect_timeout(&own, Duration::from_millis(200));
    }
}

/// What was asked for, of all that a browser says.
#[derive(Default, Debug, PartialEq)]
struct Asked {
    path: String,
    host: String,
    origin: Option<String>,
    /// The key of a browser that asks for a lasting line.
    line: Option<String>,
}

fn asked(from: &mut impl BufRead) -> Option<Asked> {
    let mut line = String::new();
    from.read_line(&mut line).ok()?;
    let mut words = line.split_whitespace();
    let (Some("GET"), Some(path)) = (words.next(), words.next()) else {
        return None;
    };
    let mut asked = Asked {
        path: path.to_owned(),
        ..Asked::default()
    };
    loop {
        let mut line = String::new();
        if from.read_line(&mut line).ok()? == 0 {
            return None;
        }
        let line = line.trim_end();
        if line.is_empty() {
            return Some(asked);
        }
        let (name, value) = line.split_once(':')?;
        let value = value.trim().to_owned();
        match name.to_ascii_lowercase().as_str() {
            "host" => asked.host = value,
            "origin" => asked.origin = Some(value),
            "sec-websocket-key" => asked.line = Some(value),
            _ => {}
        }
    }
}

/// Asked under an address of this computer's, not under a name someone else had made lead here.
fn is_own(host: &str) -> bool {
    let name = host.rsplit_once(':').map_or(host, |(name, _)| name);
    name.parse::<IpAddr>().is_ok_and(is_near)
}

fn answer(phones: &Arc<Phones>, stream: TcpStream) -> io::Result<()> {
    stream.set_nodelay(true)?;
    stream.set_read_timeout(Some(ASKS_WITHIN))?;
    stream.set_write_timeout(Some(ASKS_WITHIN))?;
    let mut head = BufReader::new(stream.try_clone()?.take(HEAD_LONG));
    let Some(asked) = asked(&mut head) else {
        return Ok(());
    };
    let own = is_own(&asked.host);
    if let Some(key) = &asked.line {
        let from_us = (asked.origin.as_deref())
            .is_some_and(|origin| origin == format!("http://{}", asked.host));
        if own && from_us && asked.path == "/line" {
            return line(phones, stream, key);
        }
        return say(stream, "400 Bad Request", "text/plain", "", b"");
    }
    if !own {
        return say(stream, "421 Misdirected Request", "text/plain", "", b"");
    }

    let path = asked.path.split('?').next().unwrap_or_default();
    if path.starts_with("/shown/") {
        return match phones.pictures.read(&phones.app, path) {
            // Its address says which it is: it never changes.
            Some((bytes, kind)) => say(
                stream,
                "200 OK",
                &kind,
                "Cache-Control: private, max-age=86400\r\n",
                &bytes,
            ),
            None => say(stream, "404 Not Found", "text/plain", "", b""),
        };
    }
    match page(phones, &asked.path) {
        Some((bytes, kind)) => {
            // Nothing from anywhere else runs on it, and no other page can hold it.
            let rules = format!(
                "Content-Security-Policy: default-src 'none'; script-src 'self'; style-src 'self' 'unsafe-inline'; \
                 img-src 'self' data:; font-src 'self' data:; connect-src 'self' ws://{}; frame-ancestors 'none'; base-uri 'none'\r\n\
                 Cache-Control: no-cache\r\n",
                asked.host
            );
            say(stream, "200 OK", &kind, &rules, &bytes)
        }
        None => say(stream, "404 Not Found", "text/plain", "", b""),
    }
}

fn say(mut to: TcpStream, status: &str, kind: &str, more: &str, body: &[u8]) -> io::Result<()> {
    write!(
        to,
        "HTTP/1.1 {status}\r\nContent-Type: {kind}\r\nContent-Length: {}\r\n{more}\
         X-Content-Type-Options: nosniff\r\nReferrer-Policy: no-referrer\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    to.write_all(body)?;
    to.shutdown(Shutdown::Write)
}

/// The phone's page and what it is made of: a page of avalon's own interface
/// (ui/phone.html), and nothing else of that.
fn page(phones: &Phones, path: &str) -> Option<(Vec<u8>, String)> {
    let path = if path.split('?').next() == Some("/") {
        "/phone.html"
    } else {
        path
    };
    if path.contains("..") || path.contains('\\') {
        return None;
    }
    if tauri::is_dev() {
        return from_sources(phones, path);
    }
    let path = path.split('?').next()?;
    if path != "/phone.html" && !path.starts_with("/assets/") {
        return None;
    }
    let asset = phones.app.asset_resolver().get(path.to_owned())?;
    Some((asset.bytes, asset.mime_type))
}

/// Run from the sources, the page is where avalon's own comes from (Vite), which only listens to this computer.
fn from_sources(phones: &Phones, path: &str) -> Option<(Vec<u8>, String)> {
    let at = phones
        .app
        .config()
        .build
        .dev_url
        .as_ref()?
        .join(path)
        .ok()?;
    let mut answer = ureq::get(at.as_str()).call().ok()?;
    let kind = (answer.headers().get("content-type"))
        .and_then(|kind| kind.to_str().ok())
        .unwrap_or("application/octet-stream")
        .to_owned();
    Some((answer.body_mut().read_to_vec().ok()?, kind))
}

/// One end of a line, read by one thread and written by another: what is
/// written goes out whole before the next.
struct End {
    stream: TcpStream,
    writes: Arc<Mutex<()>>,
}

impl Read for End {
    fn read(&mut self, into: &mut [u8]) -> io::Result<usize> {
        self.stream.read(into)
    }
}

impl Write for End {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let _whole = self.writes.lock().unwrap_or_else(PoisonError::into_inner);
        self.stream.write_all(bytes)?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()
    }
}

/// The first thing a phone says.
#[derive(Deserialize)]
struct Hello {
    key: String,
    /// What it made up to be known by.
    id: String,
    name: String,
}

fn line(phones: &Arc<Phones>, mut stream: TcpStream, key: &str) -> io::Result<()> {
    write!(
        stream,
        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\
         Sec-WebSocket-Accept: {}\r\n\r\n",
        derive_accept_key(key.as_bytes())
    )?;
    let writes = Arc::new(Mutex::new(()));
    let end = |stream: TcpStream| {
        let rules = WebSocketConfig::default()
            .max_message_size(Some(MESSAGE_LONG))
            .max_frame_size(Some(MESSAGE_LONG));
        let writes = Arc::clone(&writes);
        WebSocket::from_raw_socket(End { stream, writes }, Role::Server, Some(rules))
    };
    let mut speaks = end(stream.try_clone()?);
    let mut hears = end(stream.try_clone()?);

    let hello = hears
        .read()
        .ok()
        .and_then(|first| serde_json::from_str::<Hello>(first.to_text().ok()?).ok());
    let Some(hello) = hello.filter(|hello| phones.lets_in(&hello.key)) else {
        // Said, so the phone does not try again and again.
        let _ = speaks.send(Message::text(r#"{"stranger":true}"#));
        return stream.shutdown(Shutdown::Both);
    };

    let (says, said) = mpsc::channel::<Option<String>>();
    let closing = stream.try_clone()?;
    thread::spawn(move || {
        while let Ok(Some(message)) = said.recv() {
            if speaks.send(Message::text(message)).is_err() {
                break;
            }
        }
        // The other end hears of it as well.
        let _ = closing.shutdown(Shutdown::Both);
    });

    stream.set_read_timeout(Some(SILENT))?;
    let id = phones.welcome(Out { says }, &hello.id, &hello.name);
    while let Ok(message) = hears.read() {
        let Message::Text(text) = message else {
            continue;
        };
        if let Ok(pressed) = serde_json::from_str::<Pressed>(&text) {
            phones.hear(id, pressed);
        }
    }
    phones.goodbye(id);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_browser_is_understood() {
        let said = "GET /line HTTP/1.1\r\nHost: 192.168.1.5:47800\r\nOrigin: http://192.168.1.5:47800\r\n\
                    Sec-WebSocket-Key: abc==\r\nAccept: */*\r\n\r\n";
        assert_eq!(
            asked(&mut said.as_bytes()),
            Some(Asked {
                path: "/line".into(),
                host: "192.168.1.5:47800".into(),
                origin: Some("http://192.168.1.5:47800".into()),
                line: Some("abc==".into()),
            })
        );
        assert_eq!(asked(&mut "POST / HTTP/1.1\r\n\r\n".as_bytes()), None);
        assert_eq!(asked(&mut "GET / HTTP/1.1\r\nHost: x".as_bytes()), None);
    }

    #[test]
    fn it_answers_only_under_its_own_address() {
        assert!(is_own("192.168.1.5:47800") && is_own("127.0.0.1:47800"));
        assert!(!is_own("evil.example:47800") && !is_own("8.8.8.8:47800") && !is_own(""));
    }
}
