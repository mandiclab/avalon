//! Controllers, read through SDL. It knows them by themselves: a DualSense over
//! Bluetooth, the new Steam Controller without Steam, any Xbox pad, with their
//! main button, battery, vibration and light. Each is kept apart from the
//! others. Works also while something else has the screen.
//!
//! Something else can be played with as one of them ([`Pads::plug`]): a phone.
//!
//! All of it happens on one thread: the one that called [`Pads::start`].

mod sdl;
mod touch;
mod wake;

use std::{
    collections::{HashMap, HashSet, VecDeque},
    marker::PhantomData,
    time::{Duration, Instant},
};

pub use touch::{ACROSS, Touch};

/// One not touched for so long while another was used has been put down: nobody plays with it.
const PUT_DOWN: Duration = Duration::from_secs(60);
/// While it connects, a PlayStation one over Bluetooth shows a light of its own
/// and may miss the one it is given: after so long it is given it once more.
const CONNECTED: Duration = Duration::from_secs(5);

/// Whose buttons it has, for what is shown on the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Xbox,
    PlayStation,
    /// Valve's: Xbox letters, and seen by Steam at the same time.
    Steam,
    /// None at all: see [`Pads::plug`].
    Phone,
}

/// Which one it is of those that look different.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Model {
    Ps3,
    Ps4,
    Ps5,
    Xbox360,
    XboxOne,
    XboxSeries,
}

/// The buttons, each a bit of [`State::buttons`] with this number: the order of
/// the browsers' "standard" gamepad, which the interface is written in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u32)]
pub enum Button {
    A,
    B,
    X,
    Y,
    LeftBumper,
    RightBumper,
    /// Pulled past a third.
    LeftTrigger,
    RightTrigger,
    View,
    Menu,
    LeftStick,
    RightStick,
    Up,
    Down,
    Left,
    Right,
    /// Xbox, PS, Steam.
    Main,
    /// The touchpad pressed down, but for the press that wakes it (`wake.rs`).
    Touchpad,
}

/// How a controller stands. Coarse enough that one lying on a table does not change.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct State {
    pub buttons: u32,
    /// Left across and down, right across and down, each -100 to 100.
    pub sticks: [i8; 4],
    /// Left and right, 0 to 100.
    pub triggers: [i8; 2],
    /// What was done on the touchpad.
    pub touch: Touch,
}

impl State {
    pub fn holds(&self, button: Button) -> bool {
        self.buttons & (1 << button as u32) != 0
    }

    /// Someone has it in their hands.
    fn in_hand(&self) -> bool {
        self.touch.on || self.pushed()
    }

    /// Something of it is held or pushed: a stick that does not lie quite straight says nothing.
    fn pushed(&self) -> bool {
        const PUSHED: u8 = 25;
        self.buttons != 0
            || (self.sticks.iter().chain(&self.triggers)).any(|way| way.unsigned_abs() > PUSHED)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Battery {
    /// 0 to 100.
    pub percent: u8,
    pub charging: bool,
}

/// The small white lights in a row under a DualSense's touchpad.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Row {
    /// Which of the five are on: a bit for each, the first is the leftmost.
    pub lights: u8,
    pub strength: Strength,
}

/// How bright they are; it has no steps between.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Strength {
    Low,
    #[default]
    Medium,
    High,
}

impl Row {
    /// How many there are.
    pub const LIGHTS: usize = 5;

    /// As a PlayStation shows whose it is, from 0: in the middle, and out from there.
    pub fn player(number: usize) -> u8 {
        const PLAYERS: [u8; 4] = [0b00100, 0b01010, 0b10101, 0b11011];
        PLAYERS[number % PLAYERS.len()]
    }

    /// Lit from the left, as many as it is full; the last one stays on to the end.
    pub fn battery(percent: u8) -> u8 {
        let lit = (usize::from(percent) + 10) / 20;
        (1 << lit.clamp(1, Self::LIGHTS)) - 1
    }

    pub const ALL: u8 = (1 << Self::LIGHTS) - 1;
}

pub struct Pad {
    /// The same one gets the same number again when it comes back.
    pub id: u32,
    /// It is known by this for good, also the next time avalon is started: what is kept about it is kept under it.
    pub key: String,
    pub name: String,
    pub family: Family,
    /// None: another, or it does not tell.
    pub model: Option<Model>,
    pub state: State,
    /// Unknown for some, and for a PlayStation one over Bluetooth until it speaks in full.
    pub battery: Option<Battery>,
    /// Not on a cable.
    pub wireless: bool,
    sony: bool,
    /// What it was last given; none: nothing yet.
    lit: Option<([u8; 3], Row)>,
    came: Instant,
    /// It has been given its light again after connecting.
    lit_again: bool,
    /// When it was last in someone's hands, since a controller last came.
    used: Option<Instant>,
    fingers: touch::Follower,
    wake: wake::Wake,
    from: Origin,
}

/// Where what it does comes from.
enum Origin {
    Controller(sdl::Handle),
    /// Told by whoever plugged it in: one after another, so that a press as
    /// short as it may be is still seen. `plays`: it is a player's, not only
    /// for steering whatever is on the screen.
    Told {
        next: VecDeque<State>,
        plays: bool,
    },
}

impl Origin {
    fn handle(&self) -> Option<&sdl::Handle> {
        match self {
            Self::Controller(handle) => Some(handle),
            Self::Told { .. } => None,
        }
    }
}

impl Pad {
    /// Vibration and light can be sent to it without changing how other programs see it.
    ///
    /// A PlayStation controller over Bluetooth starts out simple: any program can
    /// read it, but it has no light, vibration or battery. The first thing sent
    /// to it has it speak in full, until it is turned off, and then programs that
    /// read it in the old way (DirectInput) see nothing. One that already does
    /// (Steam has it do so, or it was allowed: [`Pads::set_full`]) tells its battery.
    fn open_to_effects(&self, allowed: bool) -> bool {
        self.from.handle().is_some()
            && (allowed || !self.sony || !self.wireless || self.battery.is_some())
    }

    fn plays(&self) -> bool {
        !matches!(self.from, Origin::Told { plays: false, .. })
    }
}

pub struct Pads {
    pads: Vec<Pad>,
    /// Those their users do not want here (another program's, made up): as if they were not connected.
    aside: Vec<Pad>,
    /// What those are known by for good.
    hidden: HashSet<String>,
    known: HashMap<String, u32>,
    full: bool,
    /// Some were hidden, or shown again, since they were last read.
    moved: bool,
    /// Where their users are the touchpads need no press (see wake.rs).
    awake: bool,
    /// SDL is spoken to from one thread only.
    _here: PhantomData<*const ()>,
}

impl Pads {
    /// Finds the controllers there are. Once in a program.
    pub fn start() -> Result<Self, String> {
        sdl::start()?;
        Ok(Self {
            pads: Vec::new(),
            aside: Vec::new(),
            hidden: HashSet::new(),
            known: HashMap::new(),
            full: false,
            moved: false,
            awake: false,
            _here: PhantomData,
        })
    }

    /// Reads them all; true when one came or went.
    pub fn read(&mut self) -> bool {
        let there = sdl::update();
        let before = self.pads.len();
        let stays = |pad: &Pad| {
            (pad.from.handle())
                .is_none_or(|handle| there.contains(&handle.instance()) && handle.connected())
        };
        self.pads.retain(stays);
        self.aside.retain(stays);
        let mut changed = self.pads.len() != before;
        let now = Instant::now();
        let mut came = false;
        for instance in there {
            let known = |pad: &Pad| pad.from.handle().is_some_and(|h| h.instance() == instance);
            if self.pads.iter().chain(&self.aside).any(known) {
                continue;
            }
            if let Some(handle) = sdl::Handle::open(instance) {
                let id = self.number(&handle.identity());
                let key = self.key(&handle.lasting());
                let hidden = self.hidden.contains(&key);
                let pad = Pad {
                    id,
                    key,
                    name: handle.name(),
                    family: handle.family(),
                    model: handle.model(),
                    state: State::default(),
                    battery: None,
                    wireless: handle.wireless(),
                    sony: handle.sony(),
                    lit: None,
                    came: now,
                    lit_again: false,
                    used: None,
                    fingers: touch::Follower::default(),
                    wake: wake::Wake::default(),
                    from: Origin::Controller(handle),
                };
                if hidden {
                    self.aside.push(pad);
                } else {
                    self.pads.push(pad);
                    came = true;
                }
            }
        }
        // The only one there is, and pressed: somebody holds it, whatever was
        // chosen for one that is known by the same name.
        let held = |pad: &Pad| (pad.from.handle()).is_some_and(|handle| handle.state().pushed());
        if self.pads.is_empty()
            && let Some(at) = self.aside.iter().position(held)
        {
            self.pads.push(self.aside.swap_remove(at));
            came = true;
        }
        changed |= came | std::mem::take(&mut self.moved);
        for pad in &mut self.pads {
            // One is often turned on (or paired) in place of the one held until now.
            if came {
                pad.used = None;
            }
            match &mut pad.from {
                Origin::Controller(handle) => {
                    let mut state = handle.state();
                    let pressed = state.holds(Button::Touchpad);
                    state.buttons &= !(1 << Button::Touchpad as u32);
                    let busy = state.pushed();
                    // Valve's do not say that theirs is pressed: they would never wake.
                    state.touch = if pad.wake.read(pressed, busy, self.awake)
                        || pad.family == Family::Steam
                    {
                        pad.fingers.read(handle.fingers(), pressed, now)
                    } else {
                        pad.fingers.sleep()
                    };
                    pad.wake.touched(state.touch, busy);
                    if pressed && pad.wake.clicks() {
                        state.buttons |= 1 << Button::Touchpad as u32;
                    }
                    pad.state = state;
                    pad.battery = handle.battery();
                }
                Origin::Told { next, .. } => pad.state = next.pop_front().unwrap_or(pad.state),
            }
            if !came && pad.state.in_hand() {
                pad.used = Some(now);
            }
        }
        changed
    }

    /// These are not wanted, by what they are known by for good; any other is wanted (again).
    pub fn hide(&mut self, hidden: HashSet<String>) {
        if hidden == self.hidden {
            return;
        }
        let all = self.pads.drain(..).chain(self.aside.drain(..));
        (self.aside, self.pads) = all.partition(|pad| hidden.contains(&pad.key));
        self.hidden = hidden;
        self.moved = true;
    }

    /// Their users have gone to another place in avalon, or to another window:
    /// a touchpad that did not lead there sleeps until it is pressed.
    pub fn new_place(&mut self) {
        for pad in &mut self.pads {
            pad.wake.new_place();
        }
    }

    /// Whether the touchpads answer the lightest touch here, with no press before it.
    pub fn set_awake(&mut self, awake: bool) {
        self.awake = awake;
    }

    /// None of them has to be asked how it stands: there are none, or only ones
    /// that are told ([`Self::hold`]) and all of that was read.
    pub fn rest(&self) -> bool {
        (self.pads.iter())
            .all(|pad| matches!(&pad.from, Origin::Told { next, .. } if next.is_empty()))
    }

    /// The number of the one known by `identity`. Two that cannot be told apart
    /// are two all the same.
    fn number(&mut self, identity: &str) -> u32 {
        let mut identity = identity.to_owned();
        loop {
            let next = self.known.len() as u32;
            let id = *self.known.entry(identity.clone()).or_insert(next);
            if (self.pads.iter().chain(&self.aside)).all(|pad| pad.id != id) {
                return id;
            }
            identity.push('+');
        }
    }

    /// What one is known by for good. Its number says whose it is, so only a
    /// trace of it is kept. Two alike that have none are told apart while both are there.
    fn key(&self, lasting: &str) -> String {
        let mut lasting = lasting.to_owned();
        loop {
            let key = trace(&lasting);
            if (self.pads.iter().chain(&self.aside)).all(|pad| pad.key != key) {
                return key;
            }
            lasting.push('+');
        }
    }

    pub fn all(&self) -> &[Pad] {
        &self.pads
    }

    /// Something that is no controller is there as one: `key` is what it is
    /// known by for good. It only does what it is told to ([`Pads::hold`]). Gives its number.
    pub fn plug(&mut self, key: &str, name: String) -> u32 {
        let id = self.number(key);
        self.pads.push(Pad {
            id,
            key: self.key(key),
            name,
            family: Family::Phone,
            model: None,
            state: State::default(),
            battery: None,
            wireless: true,
            sony: false,
            lit: None,
            came: Instant::now(),
            lit_again: false,
            used: None,
            fingers: touch::Follower::default(),
            wake: wake::Wake::default(),
            from: Origin::Told {
                next: VecDeque::new(),
                plays: false,
            },
        });
        id
    }

    pub fn unplug(&mut self, id: u32) {
        (self.pads).retain(|pad| pad.id != id || pad.from.handle().is_some());
    }

    /// How one that was plugged in stands from now on.
    pub fn hold(&mut self, id: u32, state: State, plays: bool) {
        /// Told faster than it is read, what was held in between is let go.
        const MOST: usize = 64;
        let Some(pad) = self.pads.iter_mut().find(|pad| pad.id == id) else {
            return;
        };
        if let Origin::Told { next, plays: now } = &mut pad.from {
            *now = plays;
            // Fingers only add up: the last word on them says it all.
            if let Some(last) = next.back_mut().filter(|last| last.buttons == state.buttons) {
                *last = state;
            } else {
                next.push_back(state);
            }
            if next.len() > MOST {
                next.pop_front();
            }
        }
    }

    /// PlayStation controllers over Bluetooth may be had to speak in full: see [`Pad`].
    /// Taking it back has no effect on one that does, until it is turned off.
    pub fn set_full(&mut self, full: bool) {
        self.full = full;
        sdl::allow_full(full);
    }

    fn open(&self, id: u32) -> Option<&Pad> {
        self.pads
            .iter()
            .find(|pad| pad.id == id && pad.open_to_effects(self.full))
    }

    /// Vibrates it: the heavy motor and the light one, 0 to 1.
    pub fn rumble(&self, id: u32, strong: f32, weak: f32, milliseconds: u32) {
        if let Some(handle) = self.open(id).and_then(|pad| pad.from.handle()) {
            handle.rumble(strong, weak, milliseconds);
        }
    }

    /// Those that are played with, by their ids, if there are two or more: the
    /// first is the first player's. One that only lies there turned on is not a player's.
    pub fn players(&self) -> Vec<u32> {
        let could = || self.pads.iter().filter(|pad| pad.plays());
        let last = could().filter_map(|pad| pad.used).max();
        let played = |pad: &&Pad| {
            pad.used
                .zip(last)
                .is_some_and(|(used, last)| last.duration_since(used) < PUT_DOWN)
        };
        let mut players: Vec<u32> = could().filter(played).map(|pad| pad.id).collect();
        if players.len() < 2 {
            return Vec::new();
        }
        // The one that was there first is the first player, also when it comes back.
        players.sort_unstable();
        players
    }

    /// Gives each its lights, where it has some that can be reached: the coloured
    /// one and the white row. `look` is asked with its id, the player's number, from 0,
    /// when two or more play, and how full it is. Only what is new is sent.
    pub fn light(&mut self, look: impl Fn(u32, Option<usize>, Option<Battery>) -> ([u8; 3], Row)) {
        let players = self.players();
        for pad in &mut self.pads {
            if !pad.open_to_effects(self.full) {
                pad.lit = None;
                continue;
            }
            let Some(handle) = pad.from.handle() else {
                continue;
            };
            if !pad.lit_again && pad.came.elapsed() > CONNECTED {
                pad.lit_again = true;
                pad.lit = None;
            }
            let player = players.iter().position(|id| *id == pad.id);
            let (colour, row) = look(pad.id, player, pad.battery);
            if pad.lit.is_none_or(|(was, _)| was != colour) {
                handle.light(colour, pad.lit.is_none());
            }
            if pad.lit.is_none_or(|(_, was)| was != row) {
                handle.row(row);
            }
            pad.lit = Some((colour, row));
        }
    }

    /// Someone else (a game) may have lit them meanwhile: each is given its light anew.
    pub fn forget_lights(&mut self) {
        for pad in &mut self.pads {
            pad.lit = None;
        }
    }
}

impl Drop for Pads {
    fn drop(&mut self) {
        self.pads.clear();
        self.aside.clear();
        sdl::stop();
    }
}

/// Sixteen letters and digits that `text` always gives, and that do not give it back at a glance (FNV-1a).
fn trace(text: &str) -> String {
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}

#[cfg(test)]
mod tests {
    use std::{
        collections::{HashMap, HashSet},
        marker::PhantomData,
    };

    use super::{Pads, Row, State};

    #[test]
    fn the_row_shows_how_full_it_is_from_the_left() {
        let lit = |percent| Row::battery(percent).trailing_ones();
        assert_eq!(
            [0, 5, 29, 30, 50, 89, 90, 100].map(lit),
            [1, 1, 1, 2, 3, 4, 5, 5]
        );
        assert_eq!(Row::battery(100), Row::ALL);
    }

    #[test]
    fn one_that_is_told_stands_as_it_was_told_one_after_another() {
        let pressed = |buttons| State {
            buttons,
            ..State::default()
        };
        // SDL was not started, so no controller of this computer's is among them.
        let mut pads = Pads {
            pads: Vec::new(),
            aside: Vec::new(),
            hidden: HashSet::new(),
            moved: false,
            known: HashMap::new(),
            full: false,
            awake: false,
            _here: PhantomData,
        };
        let id = pads.plug("phone", "Phone".to_owned());
        assert!(pads.rest() && !pads.all()[0].plays());

        // A tap that came and went before it was looked at is still seen.
        pads.hold(id, pressed(1), false);
        pads.hold(id, pressed(0), false);
        assert!(!pads.rest());
        let mut seen = || {
            pads.read();
            pads.all()
                .iter()
                .find(|pad| pad.id == id)
                .map(|pad| pad.state.buttons)
        };
        assert_eq!([seen(), seen(), seen()], [Some(1), Some(0), Some(0)]);

        pads.hold(id, pressed(1), true);
        assert!(pads.all().iter().any(|pad| pad.id == id && pad.plays()));
        pads.unplug(id);
        assert!(pads.all().iter().all(|pad| pad.id != id));
        // The same phone again has the same number.
        assert_eq!(pads.plug("phone", "Phone".to_owned()), id);
    }
}
