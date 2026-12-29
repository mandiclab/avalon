//! The controllers, for avalon's pages: read here (crates/avalon-pads), on a
//! thread of their own, whatever has the screen. A page that is in front asks
//! for them, and is told each time one of them changes; with nothing moving it
//! is told nothing.
//!
//! The main button (Xbox, PS, Steam) over a game is the overlay's: the game's
//! own page sleeps then, and the button is answered from here.

use std::{
    collections::{HashMap, HashSet},
    sync::{
        Mutex, OnceLock, PoisonError,
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
    },
    thread,
    time::{Duration, Instant},
};

use avalon_pads::{Battery, Button, Family, Model, Pad, Pads, Row, State, Strength};
use tauri::{AppHandle, Emitter, Manager, WebviewWindow};

use crate::{
    browser, film, front, log,
    mouse::{self, Mouse},
    overlay, phone, play,
};

const EVENT: &str = "pads";

/// How often they are read while a page follows them: oftener than any screen draws.
const FOLLOWED: Duration = Duration::from_millis(4);
/// Behind a game only the main button counts.
const BEHIND: Duration = Duration::from_millis(16);
/// As often as an ordinary mouse, while one of them is the mouse.
const MOUSE: Duration = Duration::from_millis(8);
/// With none connected, how soon a new one is noticed.
const NONE: Duration = Duration::from_millis(500);
/// Batteries go down slowly.
const BATTERY: Duration = Duration::from_secs(2);
/// With nobody following them for so long, coming back is as coming to another place.
const AWAY: Duration = Duration::from_secs(3);
/// Sticks alone are told of this often: more than a screen can show.
const STICKS: Duration = Duration::from_millis(8);

/// The lights of the players when two or more play, until the interface has said
/// whose is which (ui/src/lib/cursors.svelte.ts): white, orange, cyan, green.
const PLAYERS: [[u8; 3]; 4] = [[200, 200, 220], [255, 70, 0], [0, 170, 255], [20, 220, 40]];

/// The pages that follow the controllers now, by the names of their windows.
static FOLLOWING: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// How full their batteries are.
static BATTERIES: Mutex<Vec<Charge>> = Mutex::new(Vec::new());
static TASKS: OnceLock<Sender<Task>> = OnceLock::new();

#[derive(Clone, PartialEq, serde::Serialize)]
pub struct Charge {
    pub id: u32,
    /// Known by this for good (crates/avalon-pads).
    pub key: String,
    name: String,
    pub family: &'static str,
    /// Which one it is; none: another, or it does not tell.
    model: Option<&'static str>,
    /// 0 to 100; none: it does not say.
    percent: Option<u8>,
    charging: bool,
    /// On a cable.
    wired: bool,
}

#[tauri::command]
pub fn pads_batteries() -> Vec<Charge> {
    BATTERIES
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
}

enum Task {
    /// avalon shows another screen; `browser`: the browser's.
    Place {
        browser: bool,
    },
    /// A page has begun to follow: it is told how things stand.
    Tell(String),
    Rumble {
        id: u32,
        strong: f32,
        weak: f32,
        milliseconds: u32,
    },
    Dress(Dress),
    /// A phone is there as one of them (src/phone): its number is told back.
    Plug {
        key: String,
        name: String,
        number: Sender<u32>,
    },
    Unplug(u32),
    Hold {
        id: u32,
        state: State,
        plays: bool,
    },
    /// Into whatever has the front, from the keyboard over it.
    Write(String),
    Strike(mouse::Key),
}

/// What the interface wants of the controllers beside being told of them.
#[derive(serde::Deserialize)]
pub struct Dress {
    /// The colour of their light when only one is played with; none: no light at all.
    light: Option<[u8; 3]>,
    /// Those with a colour of their own, by their ids.
    own: HashMap<u32, OwnLight>,
    /// Those that are as if they were not connected, by their keys.
    hidden: HashSet<String>,
    /// A PlayStation one over Bluetooth may be had to speak in full (see avalon-pads).
    full: bool,
    /// What the white row of a DualSense shows, and how bright.
    row: Shows,
    strength: Bright,
    /// Where the touchpads need no press before they answer.
    touchpad: Touchpad,
}

#[derive(serde::Deserialize)]
struct Touchpad {
    avalon: bool,
    browser: bool,
    films: bool,
    mouse: bool,
}

impl Touchpad {
    /// `place`: as in [`Place`]; `browser`: avalon's own page shows the browser.
    fn stays_awake(&self, place: &str, browser: bool) -> bool {
        match place {
            browser::LABEL => self.browser,
            film::LABEL => self.films,
            MOUSE_PLACE => self.mouse,
            _ if browser => self.browser,
            _ => self.avalon,
        }
    }
}

/// The light one of them has of its own: when it is the only one, and when two
/// or more play. None: as if it had no colour of its own.
#[derive(serde::Deserialize)]
struct OwnLight {
    alone: Option<[u8; 3]>,
    together: Option<[u8; 3]>,
}

#[derive(Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
enum Shows {
    Nothing,
    Player,
    Battery,
    All,
}

#[derive(Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
enum Bright {
    Low,
    Medium,
    High,
}

impl Dress {
    fn colour(&self, id: u32, player: Option<usize>) -> [u8; 3] {
        let Some(common) = self.light else {
            return [0; 3];
        };
        match (self.own.get(&id), player) {
            (Some(own), Some(_)) => own.together.or(own.alone).unwrap_or(common),
            (Some(own), None) => own.alone.unwrap_or(common),
            (None, Some(player)) => PLAYERS[player % PLAYERS.len()],
            (None, None) => common,
        }
    }

    fn row(&self, player: Option<usize>, battery: Option<Battery>) -> Row {
        Row {
            lights: match self.row {
                Shows::Nothing => 0,
                Shows::Player => Row::player(player.unwrap_or(0)),
                Shows::Battery => battery.map_or(0, |battery| Row::battery(battery.percent)),
                Shows::All => Row::ALL,
            },
            strength: match self.strength {
                Bright::Low => Strength::Low,
                Bright::Medium => Strength::Medium,
                Bright::High => Strength::High,
            },
        }
    }
}

/// How they are to look and feel from now on.
#[tauri::command]
pub fn pads_dress(dress: Dress) {
    ask(Task::Dress(dress));
}

/// Writes into whatever has the front.
#[tauri::command]
pub fn mouse_write(text: String) {
    ask(Task::Write(text));
}

/// Presses a key there.
#[tauri::command]
pub fn mouse_strike(key: mouse::Key) {
    ask(Task::Strike(key));
}

/// A phone comes to be played with; none where controllers cannot be read.
pub fn plug(key: String, name: String) -> Option<u32> {
    let (number, told) = mpsc::channel();
    ask(Task::Plug { key, name, number });
    told.recv_timeout(NONE * 4).ok()
}

pub fn unplug(id: u32) {
    ask(Task::Unplug(id));
}

/// What a phone does now; `plays`: with a cursor of its own.
pub fn hold(id: u32, state: State, plays: bool) {
    ask(Task::Hold { id, state, plays });
}

/// The page of avalon's that is in front, by the name of its window.
pub fn in_front() -> Option<String> {
    following(|pages| pages.last().cloned())
}

fn ask(task: Task) {
    if let Some(tasks) = TASKS.get() {
        let _ = tasks.send(task);
    }
}

/// The page is in front and follows the controllers, or no longer does.
#[tauri::command]
pub fn pads_follow(window: WebviewWindow, on: bool) {
    let label = window.label();
    leave(label);
    if on {
        following(|pages| pages.push(label.to_owned()));
        ask(Task::Tell(label.to_owned()));
    }
}

/// avalon shows another screen: the touchpads sleep there until they are pressed (see avalon-pads).
#[tauri::command]
pub fn pads_place(browser: bool) {
    ask(Task::Place { browser });
}

/// The window is hidden: its page follows nothing.
pub fn leave(label: &str) {
    following(|pages| pages.retain(|page| page != label));
}

fn following<T>(with: impl FnOnce(&mut Vec<String>) -> T) -> T {
    with(&mut FOLLOWING.lock().unwrap_or_else(PoisonError::into_inner))
}

/// Vibrates one of them: the heavy motor and the light one, 0 to 1.
#[tauri::command]
pub fn pads_rumble(id: u32, strong: f32, weak: f32, milliseconds: u32) {
    ask(Task::Rumble {
        id,
        strong,
        weak,
        milliseconds,
    });
}

/// Starts reading them.
pub fn watch(app: AppHandle) {
    let (tasks, asked) = mpsc::channel();
    if TASKS.set(tasks).is_err() {
        return;
    }
    thread::spawn(move || match Pads::start() {
        Ok(pads) => follow(&app, pads, &asked),
        Err(error) => log::note("controllers", format!("cannot be read: {error}")),
    });
}

fn follow(app: &AppHandle, mut pads: Pads, asked: &Receiver<Task>) {
    let mut told = Vec::new();
    let mut told_at = Instant::now();
    let mut main_held = false;
    let mut dress: Option<Dress> = None;
    let mut full = false;
    let mut charged_at: Option<Instant> = None;
    let mut mouse = Mouse::new();
    let mut place = Place::default();
    let mut browsing = false;
    // The phones come and go here, not in what is read.
    let mut phones_changed = false;
    loop {
        // Known before they are read: gone from where it never sleeps, one must not be woken once more.
        pads.set_awake(
            (dress.as_ref()).is_some_and(|dress| dress.touchpad.stays_awake(&place.name, browsing)),
        );
        let changed = pads.read() | std::mem::take(&mut phones_changed);
        if changed {
            let names: Vec<&str> = pads.all().iter().map(|pad| pad.name.as_str()).collect();
            let there = if names.is_empty() {
                "none".into()
            } else {
                names.join(", ")
            };
            log::note("controllers", format!("connected now: {there}"));
        }

        let held = pads.all().iter().any(|pad| pad.state.holds(Button::Main));
        if held && !main_held {
            main_button(app);
        }
        main_held = held;

        // Before a page hears of a new one: it asks then what that one is.
        if changed || charged_at.is_none_or(|at| at.elapsed() >= BATTERY) {
            charged_at = Some(Instant::now());
            *BATTERIES.lock().unwrap_or_else(PoisonError::into_inner) =
                pads.all().iter().map(Charge::of).collect();
        }

        let pages = following(|pages| pages.clone());
        if !pages.is_empty() {
            let now = all_told(&pads);
            let pressed = changed || !same_buttons(&now, &told);
            if now != told && (pressed || told_at.elapsed() >= STICKS) {
                for page in &pages {
                    tell(app, page, &now);
                }
                told = now;
                told_at = Instant::now();
            }
        }

        // Over a launcher or a window of Steam's one of them is the mouse, and
        // avalon's own over that is a part of it.
        let over = |page: &String| page == overlay::LABEL && mouse::is_on();
        let mut now_in = (pages.last()).map(|page| if over(page) { MOUSE_PLACE } else { page });
        let is_mouse = mouse::is_on() && !pads.all().is_empty() && {
            let home = pages.iter().any(|page| page != overlay::LABEL);
            let playing = play::playing();
            let wanted = mouse::wanted(!pages.is_empty(), home, playing.is_some());
            if wanted {
                now_in = Some(MOUSE_PLACE);
                let window = playing.map_or(0, |playing| playing.window);
                if let Some(whose) = mouse.work(pads.all(), window) {
                    overlay::keyboard(app, family(whose));
                }
            }
            wanted
        };
        if !is_mouse {
            mouse.rest();
        }
        if place.is_new(now_in) {
            pads.new_place();
        }

        if let Some(dress) = &dress {
            // One turned off and on during a game comes back as every game can
            // read it, and stays so until avalon is in front again.
            let allowed = dress.full && (!pages.is_empty() || play::playing().is_none());
            if allowed != full {
                full = allowed;
                pads.set_full(full);
            }
            pads.light(|id, player, battery| {
                (dress.colour(id, player), dress.row(player, battery))
            });
        }

        // A short sleep that is kept to, and then whatever was asked; with
        // nothing to read, it waits to be asked.
        let first = if pads.rest() && !is_mouse {
            match asked.recv_timeout(NONE) {
                Ok(task) => Some(task),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return,
            }
        } else {
            thread::sleep(if !pages.is_empty() {
                FOLLOWED
            } else if is_mouse {
                MOUSE
            } else {
                BEHIND
            });
            None
        };
        for task in first.into_iter().chain(asked.try_iter()) {
            match task {
                Task::Tell(page) => {
                    told = all_told(&pads);
                    tell(app, &page, &told);
                    pads.forget_lights();
                }
                Task::Rumble {
                    id,
                    strong,
                    weak,
                    milliseconds,
                } => {
                    pads.rumble(id, strong, weak, milliseconds);
                    phone::buzz(app, id, milliseconds);
                }
                Task::Place { browser: now } => {
                    browsing = now;
                    pads.new_place();
                }
                Task::Dress(mut wanted) => {
                    pads.hide(std::mem::take(&mut wanted.hidden));
                    dress = Some(wanted);
                }
                Task::Plug { key, name, number } => {
                    let _ = number.send(pads.plug(&key, name));
                    phones_changed = true;
                }
                Task::Unplug(id) => {
                    pads.unplug(id);
                    phones_changed = true;
                }
                Task::Hold { id, state, plays } => pads.hold(id, state, plays),
                Task::Write(text) => mouse.write(&text),
                Task::Strike(key) => mouse.strike(key),
            }
        }
    }
}

/// Over a launcher or a window of Steam's.
const MOUSE_PLACE: &str = "mouse";

/// Which window the controllers are for.
#[derive(Default)]
struct Place {
    name: String,
    /// They are for none of avalon's, since then.
    left: Option<Instant>,
}

impl Place {
    /// `now`: which it is; none: something else has the front.
    fn is_new(&mut self, now: Option<&str>) -> bool {
        let Some(now) = now else {
            self.left.get_or_insert_with(Instant::now);
            return false;
        };
        let long = self.left.take().is_some_and(|left| left.elapsed() > AWAY);
        if !long && self.name == now {
            return false;
        }
        now.clone_into(&mut self.name);
        true
    }
}

/// Over a game it brings up the overlay, and takes it away; from a window of
/// Steam's it leads back to avalon. In front, avalon's
/// pages answer it themselves.
fn main_button(app: &AppHandle) {
    let in_front = following(|pages| pages.iter().any(|page| page != overlay::LABEL));
    if in_front {
        return;
    }
    if play::playing().is_some() {
        overlay::toggle(app);
    } else if mouse::over_steam() {
        overlay::hide(app);
        if let Some(main) = app.get_webview_window("main") {
            front::come_back(&main);
        }
    }
}

fn tell(app: &AppHandle, page: &str, pads: &[Told]) {
    // The overlay's own main button is answered here.
    let pads: Vec<Told> = pads
        .iter()
        .cloned()
        .map(|mut pad| {
            if page == overlay::LABEL {
                pad.2 &= !(1 << Button::Main as u32);
            }
            pad
        })
        .collect();
    let _ = app.emit_to(page, EVENT, pads);
}

/// A controller as a page is told of it (ui/src/lib/input/pads.ts): its number,
/// whose it is, the buttons held, the sticks and the triggers, and its
/// touchpad: awake or not, touched or not, how far one finger slid and how far that takes a
/// cursor, how far two scrolled, and how many taps, all since it came. Last, whose it is of those who play
/// together, from 0; none while only one plays, or it only lies there.
#[derive(Clone, PartialEq, serde::Serialize)]
struct Told(
    u32,
    &'static str,
    u32,
    [i8; 4],
    [i8; 2],
    (bool, bool, [i32; 2], [i32; 2], [i32; 2], u32),
    Option<usize>,
);

fn all_told(pads: &Pads) -> Vec<Told> {
    let players = pads.players();
    let of = |pad: &Pad| Told::of(pad, players.iter().position(|id| *id == pad.id));
    pads.all().iter().map(of).collect()
}

impl Told {
    fn of(pad: &Pad, player: Option<usize>) -> Self {
        let state = pad.state;
        let touch = state.touch;
        Self(
            pad.id,
            family(pad.family),
            state.buttons,
            state.sticks,
            state.triggers,
            (
                touch.awake,
                touch.on,
                touch.slid,
                touch.moved,
                touch.scrolled,
                touch.taps,
            ),
            player,
        )
    }
}

impl Charge {
    fn of(pad: &Pad) -> Self {
        Self {
            id: pad.id,
            key: pad.key.clone(),
            name: pad.name.clone(),
            family: family(pad.family),
            model: pad.model.map(model),
            percent: pad.battery.map(|battery| battery.percent),
            charging: pad.battery.is_some_and(|battery| battery.charging),
            wired: !pad.wireless,
        }
    }
}

fn same_buttons(one: &[Told], other: &[Told]) -> bool {
    one.len() == other.len() && one.iter().zip(other).all(|(one, other)| one.2 == other.2)
}

fn family(family: Family) -> &'static str {
    match family {
        Family::Xbox => "xbox",
        Family::PlayStation => "playstation",
        Family::Steam => "steam",
        Family::Phone => "phone",
    }
}

fn model(model: Model) -> &'static str {
    match model {
        Model::Ps3 => "ps3",
        Model::Ps4 => "ps4",
        Model::Ps5 => "ps5",
        Model::Xbox360 => "xbox360",
        Model::XboxOne => "xboxone",
        Model::XboxSeries => "xboxseries",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn another_window_is_another_place_and_so_is_one_come_back_to_after_long() {
        let mut place = Place::default();
        assert!(place.is_new(Some("main")));
        assert!(!place.is_new(Some("main")));
        // The front was lost for a moment only.
        assert!(!place.is_new(None) && !place.is_new(Some("main")));
        assert!(place.is_new(Some("browser")) && place.is_new(Some("main")));
        // A game was played meanwhile.
        place.left = Instant::now().checked_sub(AWAY * 2);
        assert!(!place.is_new(None) && place.is_new(Some("main")));
    }
}
