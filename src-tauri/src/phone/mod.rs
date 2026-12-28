//! A phone as the remote. The television shows a code, the phone reads it with
//! its camera and opens a page avalon itself serves (server.rs), over the home
//! network only: nothing is installed and nothing leaves the house. The code
//! carries a key; without it the page does nothing. A phone that read it once
//! gets in again by itself, until a new key is made.
//!
//! The page shows what the television needs just then. For that every page of
//! avalon's says what it is at (`phone_tell`); the one in front counts, and
//! while a game is played it is the game. What is pressed on the phone comes in
//! as from a controller with a touchpad (src/pads.rs), and what a controller
//! has no button for (writing, going to a place in a film) goes to the page in
//! front (ui/src/lib/phone.svelte.ts).
//!
//! Off, nothing listens. With no phone connected it costs nothing.

mod pictures;
mod server;

use std::{
    collections::HashMap,
    fs,
    net::{IpAddr, Ipv4Addr, SocketAddr, UdpSocket},
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
    },
    thread,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

use avalon_core::GameId;
use avalon_pads::{State, Touch};
use qrcodegen::{QrCode, QrCodeEcc};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tauri::{AppHandle, Emitter, Manager, State as Held, WebviewWindow};

use crate::{
    AppState,
    commands::{CommandError, CommandResult},
    front, log,
    manual::{self, Manuals},
    overlay, pads, play, sound,
};
use pictures::Shown;
use server::Server;

/// What changed about the phones, for every page of avalon's.
const EVENT: &str = "phones";
/// What a phone asks of the page in front.
const ASKED: &str = "phone";

/// How often what nobody tells of is looked at (how loud it is, the batteries) while a phone is connected.
const LOOK_EVERY: Duration = Duration::from_secs(1);
/// What is told at once goes to the phones at once.
const GATHER: Duration = Duration::from_millis(12);
const NAME_LONG: usize = 24;

/// What is kept from one time to the next.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
struct Kept {
    on: bool,
    key: String,
}

/// A phone that is connected.
struct Link {
    out: server::Out,
    /// Its number among the controllers; none where those cannot be read.
    pad: Option<u32>,
    /// It is known by this for good.
    key: String,
    name: String,
    /// It has a cursor of its own.
    plays: bool,
    /// What it was last told.
    told: String,
}

#[derive(Default)]
struct Inner {
    kept: Kept,
    server: Option<Server>,
    links: HashMap<u64, Link>,
    next: u64,
    /// What every page last said it is at, and when.
    pages: HashMap<String, (Value, u64)>,
    volume: Option<f32>,
    /// Whether the game being played has a manual, once that is known.
    manual: Option<(GameId, bool)>,
}

pub struct Phones {
    app: AppHandle,
    file: PathBuf,
    inner: Mutex<Inner>,
    pictures: Shown,
    changed: Sender<()>,
}

/// What the screen with the code shows.
#[derive(Clone, Serialize)]
pub struct Now {
    on: bool,
    /// Where the phone is led; none: this computer is on no network.
    address: Option<String>,
    /// The code: how many squares to a side, and the dark ones as an SVG path.
    code: Option<(i32, String)>,
    phones: Vec<Phone>,
}

#[derive(Clone, Serialize)]
struct Phone {
    key: String,
    name: String,
    plays: bool,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_millis() as u64)
}

/// Letters nobody can guess.
fn secret() -> String {
    let mut bytes = [0; 16];
    // Without chance there is no secret: nothing is let in then.
    if getrandom::fill(&mut bytes).is_err() {
        return String::new();
    }
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Ready from the start; it listens only if it did the last time.
pub fn open(app: &AppHandle, config: &Path) {
    let file = config.join("phone.json");
    let kept: Kept = fs::read_to_string(&file)
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default();
    let (changed, heard) = mpsc::channel();
    let on = kept.on;
    let phones = Arc::new(Phones {
        app: app.clone(),
        file,
        inner: Mutex::new(Inner {
            kept,
            ..Inner::default()
        }),
        pictures: Shown::default(),
        changed,
    });
    app.manage(Arc::clone(&phones));
    let keeper = Arc::clone(&phones);
    thread::spawn(move || keeper.keep(&heard));
    if on {
        thread::spawn(move || {
            if let Err(error) = phones.begin() {
                log::note("phone", error);
            }
        });
    }
}

type Mine<'a> = Held<'a, Arc<Phones>>;

#[tauri::command]
pub fn phone_state(phones: Mine<'_>) -> Now {
    phones.now()
}

/// Lets phones in from now on, also the next time avalon starts.
#[tauri::command(async)]
pub fn phone_on(phones: Mine<'_>) -> CommandResult<Now> {
    phones.begin().map_err(CommandError::from)?;
    phones.keep_on(true);
    Ok(phones.now())
}

#[tauri::command(async)]
pub fn phone_off(phones: Mine<'_>) -> Now {
    phones.keep_on(false);
    phones.own().server = None;
    phones.send_away();
    phones.now()
}

/// A new code: those let in until now have to read it again.
#[tauri::command(async)]
pub fn phone_renew(phones: Mine<'_>) -> Now {
    phones.own().kept.key = secret();
    phones.save();
    phones.send_away();
    phones.now()
}

/// What the page in this window is at, for the phones.
#[tauri::command]
pub fn phone_tell(window: WebviewWindow, phones: Mine<'_>, shown: Value) {
    (phones.own().pages).insert(window.label().to_owned(), (shown, now()));
    phones.poke();
}

/// A phone feels what a controller would.
pub fn buzz(app: &AppHandle, pad: u32, milliseconds: u32) {
    let Some(phones) = app.try_state::<Arc<Phones>>() else {
        return;
    };
    let inner = phones.own();
    if let Some(link) = inner.links.values().find(|link| link.pad == Some(pad)) {
        link.out.send(json!({ "buzz": milliseconds }).to_string());
    }
}

/// What a phone sends.
#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "camelCase")]
enum Pressed {
    /// How its buttons and its touchpad stand; `keys` as in avalon-pads.
    Hold {
        keys: u32,
        on: bool,
        slid: [i32; 2],
        scrolled: [i32; 2],
        taps: u32,
    },
    /// It wants a cursor of its own, or no longer.
    Play {
        on: bool,
    },
    Volume {
        level: f32,
    },
    Pause {
        on: bool,
    },
    Quit,
    /// To avalon's first screen, from wherever it is.
    Home,
    Manual,
    /// The rest is for the page in front.
    Page {
        ask: Value,
    },
    /// Only to say that it is still there.
    Here,
}

impl Phones {
    fn own(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn poke(&self) {
        let _ = self.changed.send(());
    }

    fn keep_on(&self, on: bool) {
        self.own().kept.on = on;
        self.save();
        self.tell_pages();
    }

    fn save(&self) {
        let kept = self.own().kept.clone();
        let write = || -> std::io::Result<()> {
            if let Some(folder) = self.file.parent() {
                fs::create_dir_all(folder)?;
            }
            fs::write(&self.file, serde_json::to_string_pretty(&kept)?)
        };
        if let Err(error) = write() {
            log::note("phone", format!("could not be kept: {error}"));
        }
    }

    fn begin(self: &Arc<Self>) -> Result<(), String> {
        if self.own().server.is_some() {
            return Ok(());
        }
        if self.own().kept.key.is_empty() {
            self.own().kept.key = secret();
            self.save();
        }
        let server =
            Server::start(self).map_err(|error| format!("a phone cannot be let in: {error}"))?;
        self.own().server = Some(server);
        self.tell_pages();
        Ok(())
    }

    fn now(&self) -> Now {
        let inner = self.own();
        let address = (inner.server.as_ref())
            .zip(own_address())
            .map(|(server, own)| format!("http://{own}:{}/", server.port));
        let code =
            (address.as_ref()).and_then(|address| code(&format!("{address}#{}", inner.kept.key)));
        Now {
            on: inner.server.is_some(),
            address,
            code,
            phones: inner.phones(),
        }
    }

    /// Whether this is the key of the code on the screen.
    fn lets_in(&self, key: &str) -> bool {
        let inner = self.own();
        let own = inner.kept.key.as_bytes();
        // Compared to the end, so how long it takes says nothing.
        let differs =
            (own.iter().zip(key.as_bytes())).fold(0, |all, (one, other)| all | (one ^ other));
        inner.server.is_some() && !own.is_empty() && own.len() == key.len() && differs == 0
    }

    /// A phone has shown the key. Gives what it is known by here.
    fn welcome(&self, out: server::Out, key: &str, name: &str) -> u64 {
        let name: String = (name.chars().filter(|c| !c.is_control()).take(NAME_LONG)).collect();
        let name = if name.trim().is_empty() {
            "Phone".to_owned()
        } else {
            name
        };
        // Asked before anything is held: the controllers have a thread of their own.
        // Its line broke, and it is here again before that was noticed.
        let before: Vec<u64> = (self.own().links.iter())
            .filter_map(|(id, link)| (link.key == key).then_some(*id))
            .collect();
        for id in before {
            self.goodbye(id);
        }
        let pad = pads::plug(format!("phone {key}"), name.clone());
        let mut inner = self.own();
        inner.next += 1;
        let id = inner.next;
        log::note("phone", format!("connected: {name}"));
        inner.links.insert(
            id,
            Link {
                out,
                pad,
                key: key.to_owned(),
                name,
                plays: false,
                told: String::new(),
            },
        );
        drop(inner);
        self.tell_pages();
        self.poke();
        id
    }

    fn goodbye(&self, id: u64) {
        let Some(link) = self.own().links.remove(&id) else {
            return;
        };
        if let Some(pad) = link.pad {
            pads::unplug(pad);
        }
        log::note("phone", format!("gone: {}", link.name));
        self.tell_pages();
    }

    fn send_away(&self) {
        for link in self.own().links.values() {
            link.out.close();
        }
    }

    fn tell_pages(&self) {
        let (on, phones) = {
            let inner = self.own();
            (inner.server.is_some(), inner.phones())
        };
        let _ = self.app.emit(EVENT, json!({ "on": on, "phones": phones }));
    }

    /// A phone asks for something.
    fn hear(self: &Arc<Self>, id: u64, pressed: Pressed) {
        let app = &self.app;
        match pressed {
            Pressed::Here => self.answer(id, json!({ "here": true })),
            Pressed::Hold {
                keys,
                on,
                slid,
                scrolled,
                taps,
            } => {
                let link =
                    (self.own().links.get(&id)).and_then(|link| Some((link.pad?, link.plays)));
                if let Some((pad, plays)) = link {
                    let state = State {
                        buttons: keys,
                        touch: Touch {
                            awake: true,
                            on,
                            slid,
                            // A phone sees to that itself (ui/src/phone/Touch.svelte).
                            moved: slid,
                            scrolled,
                            taps,
                        },
                        ..State::default()
                    };
                    pads::hold(pad, state, plays);
                }
            }
            Pressed::Play { on } => {
                let mut inner = self.own();
                let Some(link) = inner.links.get_mut(&id) else {
                    return;
                };
                link.plays = on;
                let pad = link.pad;
                drop(inner);
                if let Some(pad) = pad {
                    pads::hold(pad, State::default(), on);
                }
                self.tell_pages();
                self.poke();
            }
            Pressed::Volume { level } => {
                sound::turn(level);
                self.own().volume = Some(level.clamp(0.0, 1.0));
                self.ask_page(json!({ "ask": "loudness", "level": level }));
                self.poke();
            }
            Pressed::Pause { on } => {
                if let Err(error) = overlay::pause(app, on) {
                    self.answer(id, json!({ "failed": error }));
                }
                self.poke();
            }
            Pressed::Quit => {
                if let Err(error) = overlay::overlay_quit(app.clone()) {
                    self.answer(id, json!({ "failed": error }));
                }
            }
            Pressed::Home => match pads::in_front().as_deref() {
                // Over a game it brings avalon's menu, as a controller's main button does.
                None | Some(overlay::LABEL) if play::playing().is_some() => overlay::toggle(app),
                // Something else has the screen: avalon comes back.
                None => {
                    if let Some(main) = app.get_webview_window("main") {
                        front::come_back(&main);
                    }
                }
                Some(_) => self.ask_page(json!({ "ask": "home" })),
            },
            Pressed::Manual => {
                // It may have to be downloaded: the phone is heard meanwhile.
                let phones = Arc::clone(self);
                thread::spawn(move || {
                    let answer = match phones.manual() {
                        Ok((pages, pdf)) => json!({ "manual": pages, "pdf": pdf }),
                        Err(error) => json!({ "failed": error }),
                    };
                    phones.answer(id, answer);
                });
            }
            Pressed::Page { ask } => self.ask_page(ask),
        }
    }

    fn answer(&self, id: u64, answer: Value) {
        if let Some(link) = self.own().links.get(&id) {
            link.out.send(answer.to_string());
        }
    }

    fn ask_page(&self, ask: Value) {
        if let Some(page) = pads::in_front() {
            let _ = self.app.emit_to(page, ASKED, ask);
        }
    }

    /// The game being played, and the ones merged with it.
    fn played(&self) -> Option<(GameId, Vec<GameId>)> {
        let id = play::playing()?.id;
        let inner = self.own();
        let told = inner
            .pages
            .get("main")
            .and_then(|(page, _)| page["game"]["ids"].as_array());
        let mut ids: Vec<GameId> = (told.into_iter().flatten())
            .filter_map(|id| serde_json::from_value(id.clone()).ok())
            .collect();
        if !ids.contains(&id) {
            ids = vec![id.clone()];
        }
        Some((id, ids))
    }

    /// Where the phone finds the manual of the game being played, and whether it is
    /// one file with all its pages.
    fn manual(&self) -> CommandResult<(Vec<String>, bool)> {
        let (_, ids) = self
            .played()
            .ok_or_else(|| CommandError::from("this game has no manual".to_owned()))?;
        let app = &self.app;
        let files = manual::files(
            &app.state::<AppState>(),
            &app.state::<Manuals>(),
            &ids,
            |_| {},
        )?;
        let whole = |file: &PathBuf| {
            file.extension()
                .is_some_and(|kind| kind.eq_ignore_ascii_case("pdf"))
        };
        let pdf = files.first().is_some_and(whole);
        let shown = files.into_iter().map(|file| self.pictures.file(file));
        Ok((shown.collect(), pdf))
    }

    /// Whether that game has one: asked beside everything else, once for each.
    fn find_manual(self: &Arc<Self>) {
        let Some((id, ids)) = self.played() else {
            return;
        };
        {
            let mut inner = self.own();
            if inner.manual.as_ref().is_some_and(|(of, _)| *of == id) {
                return;
            }
            inner.manual = Some((id.clone(), false));
        }
        let phones = Arc::clone(self);
        thread::spawn(move || {
            let app = &phones.app;
            let has =
                manual::find(&app.state::<AppState>(), &app.state::<Manuals>(), &ids).is_some();
            phones.own().manual = Some((id, has));
            phones.poke();
        });
    }

    /// Tells the phones what the television is at, for as long as avalon runs.
    fn keep(self: &Arc<Self>, heard: &Receiver<()>) {
        let mut looked: Option<Instant> = None;
        loop {
            let alone = self.own().links.is_empty();
            if alone {
                looked = None;
                if heard.recv().is_err() {
                    return;
                }
            } else if heard.recv_timeout(LOOK_EVERY) == Err(RecvTimeoutError::Disconnected) {
                return;
            }
            thread::sleep(GATHER);
            while heard.try_recv().is_ok() {}
            if self.own().links.is_empty() {
                continue;
            }
            if looked.is_none_or(|at| at.elapsed() >= LOOK_EVERY) {
                looked = Some(Instant::now());
                let volume = sound::level();
                self.own().volume = volume;
                self.find_manual();
            }
            self.tell_phones();
        }
    }

    fn tell_phones(&self) {
        let front = pads::in_front();
        let playing = play::playing();
        let charges = pads::pads_batteries();
        let mut inner = self.own();

        let place = match (&front, &playing) {
            (None, Some(_)) => "game",
            (Some(page), Some(_)) if page == overlay::LABEL => "game",
            (Some(page), _) => page.as_str(),
            (None, None) => "elsewhere",
        };
        let empty = Value::Null;
        let (page, at) = (front.as_ref())
            .and_then(|page| inner.pages.get(page))
            .map_or((&empty, 0), |(page, at)| (page, *at));
        let main = inner.pages.get("main").map_or(&empty, |(page, _)| page);
        let game = playing.as_ref().map(|playing| {
            json!({
                "is": main["game"],
                "since": playing.since * 1000,
                "mayPause": playing.may_pause,
                "paused": playing.paused,
                "mouse": playing.mouse,
                "manual": inner.manual.as_ref().is_some_and(|(of, has)| *has && *of == playing.id),
            })
        });
        let all = json!({
            "place": place,
            "page": page,
            "at": at,
            "volume": inner.volume,
            "game": game,
            "pads": charges.iter().filter(|charge| charge.family != "phone").collect::<Vec<_>>(),
            "whose": main["whose"],
            "language": main["language"],
            "film": main["film"],
        });
        let all = self.pictures.publish(&self.app, all);

        for link in inner.links.values_mut() {
            let mut state = all.clone();
            state["me"] = json!({
                "plays": link.plays,
                "key": charges.iter().find(|charge| Some(charge.id) == link.pad).map(|charge| &charge.key),
            });
            let told = state.to_string();
            if told != link.told {
                // By the television's own clock, which the phone's need not agree with.
                link.out
                    .send(json!({ "state": state, "now": now() }).to_string());
                link.told = told;
            }
        }
    }
}

impl Inner {
    fn phones(&self) -> Vec<Phone> {
        let mut links: Vec<_> = self.links.iter().collect();
        links.sort_by_key(|(id, _)| **id);
        let phone = |link: &Link| Phone {
            key: link.key.clone(),
            name: link.name.clone(),
            plays: link.plays,
        };
        links.into_iter().map(|(_, link)| phone(link)).collect()
    }
}

/// The code for an address, to be drawn at any size.
fn code(address: &str) -> Option<(i32, String)> {
    let code = QrCode::encode_text(address, QrCodeEcc::Medium).ok()?;
    let mut path = String::new();
    for y in 0..code.size() {
        let mut x = 0;
        while x < code.size() {
            let long = (x..code.size())
                .take_while(|x| code.get_module(*x, y))
                .count() as i32;
            if long > 0 {
                path.push_str(&format!("M{x} {y}h{long}v1h-{long}z"));
            }
            x += long.max(1);
        }
    }
    Some((code.size(), path))
}

/// Only what is in the house: the addresses home networks give out.
fn is_near(address: IpAddr) -> bool {
    match address {
        IpAddr::V4(address) => {
            address.is_private() || address.is_link_local() || address.is_loopback()
        }
        IpAddr::V6(address) => address
            .to_ipv4_mapped()
            .is_some_and(|v4| is_near(v4.into())),
    }
}

/// What this computer is called on the home network. Nothing is sent: the
/// system only says which of its addresses it would use to get there. Homes
/// have 192.168 far oftener than not, and what a VPN gives out is mostly another.
fn own_address() -> Option<Ipv4Addr> {
    const TOWARDS: [[u8; 4]; 5] = [
        [192, 168, 1, 1],
        [192, 168, 0, 1],
        [10, 0, 0, 1],
        [172, 16, 0, 1],
        [1, 1, 1, 1],
    ];
    let from = |to: [u8; 4]| {
        let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
        socket.connect(SocketAddr::from((to, 9))).ok()?;
        match socket.local_addr().ok()?.ip() {
            IpAddr::V4(own) if own.is_private() => Some(own),
            _ => None,
        }
    };
    let found: Vec<Ipv4Addr> = TOWARDS.into_iter().filter_map(from).collect();
    (found.iter().find(|own| own.octets()[0] == 192))
        .or(found.first())
        .copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_code_is_drawn_as_rows_of_dark_squares() {
        let (size, path) =
            code("http://192.168.1.5:47800/#0123456789abcdef0123456789abcdef").unwrap();
        // The corner every code begins with: seven dark ones in a row.
        assert!(path.starts_with("M0 0h7v1h-7z"));
        assert!((21..60).contains(&size));
    }

    #[test]
    fn only_the_house_is_near() {
        let near = |address: &str| is_near(address.parse().unwrap());
        assert!(near("192.168.1.7") && near("10.1.2.3") && near("127.0.0.1"));
        assert!(near("::ffff:192.168.1.7"));
        assert!(!near("8.8.8.8") && !near("172.40.0.1") && !near("2001:db8::1"));
    }

    #[test]
    fn what_a_phone_sends_is_understood() {
        let hold = r#"{"do":"hold","keys":1,"on":false,"slid":[3,-4],"scrolled":[0,0],"taps":2}"#;
        assert!(matches!(
            serde_json::from_str(hold),
            Ok(Pressed::Hold {
                keys: 1,
                slid: [3, -4],
                taps: 2,
                ..
            })
        ));
        assert!(matches!(
            serde_json::from_str(r#"{"do":"page","ask":{"ask":"home"}}"#),
            Ok(Pressed::Page { .. })
        ));
        assert!(serde_json::from_str::<Pressed>(r#"{"do":"shutDown"}"#).is_err());
    }
}
