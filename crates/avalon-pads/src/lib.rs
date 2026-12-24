//! Controllers, read through SDL. It knows them by themselves: a DualSense over
//! Bluetooth, the new Steam Controller without Steam, any Xbox pad, with their
//! main button, battery, vibration and light. Each is kept apart from the
//! others. Works also while something else has the screen.
//!
//! All of it happens on one thread: the one that called [`Pads::start`].

mod sdl;
mod touch;

use std::{
    collections::HashMap,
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
    /// The touchpad pressed down.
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

    /// Someone has it in their hands: a stick that does not lie quite straight says nothing.
    fn in_hand(&self) -> bool {
        const PUSHED: u8 = 25;
        self.buttons != 0
            || self.touch.on
            || (self.sticks.iter().chain(&self.triggers)).any(|way| way.unsigned_abs() > PUSHED)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Battery {
    /// 0 to 100.
    pub percent: u8,
    pub charging: bool,
}

/// How the triggers of a DualSense feel under the finger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Triggers {
    Free,
    /// A short way in there is a point to press past, as of a key.
    Click,
}

pub struct Pad {
    /// The same one gets the same number again when it comes back.
    pub id: u32,
    pub name: String,
    pub family: Family,
    pub state: State,
    /// Unknown for some, and for a PlayStation one over Bluetooth until it speaks in full.
    pub battery: Option<Battery>,
    /// Not on a cable.
    pub wireless: bool,
    sony: bool,
    /// What it was last given; none: nothing yet.
    lit: Option<[u8; 3]>,
    came: Instant,
    /// It has been given its light again after connecting.
    lit_again: bool,
    /// When it was last in someone's hands, since a controller last came.
    used: Option<Instant>,
    feels: Triggers,
    fingers: touch::Follower,
    handle: sdl::Handle,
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
        allowed || !self.sony || !self.wireless || self.battery.is_some()
    }
}

pub struct Pads {
    pads: Vec<Pad>,
    known: HashMap<String, u32>,
    full: bool,
    /// SDL is spoken to from one thread only.
    _here: PhantomData<*const ()>,
}

impl Pads {
    /// Finds the controllers there are. Once in a program.
    pub fn start() -> Result<Self, String> {
        sdl::start()?;
        Ok(Self {
            pads: Vec::new(),
            known: HashMap::new(),
            full: false,
            _here: PhantomData,
        })
    }

    /// Reads them all; true when one came or went.
    pub fn read(&mut self) -> bool {
        let there = sdl::update();
        let before = self.pads.len();
        self.pads
            .retain(|pad| there.contains(&pad.handle.instance()) && pad.handle.connected());
        let mut changed = self.pads.len() != before;
        let now = Instant::now();
        let mut came = false;
        for instance in there {
            if self
                .pads
                .iter()
                .any(|pad| pad.handle.instance() == instance)
            {
                continue;
            }
            if let Some(handle) = sdl::Handle::open(instance) {
                let id = self.number(&handle.identity());
                self.pads.push(Pad {
                    id,
                    name: handle.name(),
                    family: handle.family(),
                    state: State::default(),
                    battery: None,
                    wireless: handle.wireless(),
                    sony: handle.sony(),
                    lit: None,
                    came: now,
                    lit_again: false,
                    used: None,
                    feels: Triggers::Free,
                    fingers: touch::Follower::default(),
                    handle,
                });
                came = true;
            }
        }
        changed |= came;
        for pad in &mut self.pads {
            // One is often turned on (or paired) in place of the one held until now.
            if came {
                pad.used = None;
            }
            pad.state = pad.handle.state();
            let pressed = pad.state.holds(Button::Touchpad);
            pad.state.touch = pad.fingers.read(pad.handle.fingers(), pressed, now);
            pad.battery = pad.handle.battery();
            if !came && pad.state.in_hand() {
                pad.used = Some(now);
            }
        }
        changed
    }

    /// The number of the one known by `identity`. Two that cannot be told apart
    /// are two all the same.
    fn number(&mut self, identity: &str) -> u32 {
        let mut identity = identity.to_owned();
        loop {
            let next = self.known.len() as u32;
            let id = *self.known.entry(identity.clone()).or_insert(next);
            if self.pads.iter().all(|pad| pad.id != id) {
                return id;
            }
            identity.push('+');
        }
    }

    pub fn all(&self) -> &[Pad] {
        &self.pads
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
        if let Some(pad) = self.open(id) {
            pad.handle.rumble(strong, weak, milliseconds);
        }
    }

    /// Those that are played with, if there are two or more. One that only lies
    /// there turned on is not a player's.
    fn players(&self) -> Vec<u32> {
        let last = self.pads.iter().filter_map(|pad| pad.used).max();
        let played = |pad: &&Pad| {
            pad.used
                .zip(last)
                .is_some_and(|(used, last)| last.duration_since(used) < PUT_DOWN)
        };
        let mut players: Vec<u32> = self.pads.iter().filter(played).map(|pad| pad.id).collect();
        if players.len() < 2 {
            return Vec::new();
        }
        // The one that was there first is the first player, also when it comes back.
        players.sort_unstable();
        players
    }

    /// Gives each its light, where it has one that can be reached: `colour` is
    /// asked with the player's number, from 0, when two or more play. Only what
    /// is new is sent.
    pub fn light(&mut self, colour: impl Fn(Option<usize>) -> [u8; 3]) {
        let players = self.players();
        for pad in &mut self.pads {
            if !pad.open_to_effects(self.full) {
                pad.lit = None;
                continue;
            }
            if !pad.lit_again && pad.came.elapsed() > CONNECTED {
                pad.lit_again = true;
                pad.lit = None;
            }
            let colour = colour(players.iter().position(|id| *id == pad.id));
            if pad.lit != Some(colour) {
                pad.handle.light(colour, pad.lit.is_none());
                pad.lit = Some(colour);
            }
        }
    }

    /// Someone else (a game) may have lit them meanwhile: each is given its light anew.
    pub fn forget_lights(&mut self) {
        for pad in &mut self.pads {
            pad.lit = None;
        }
    }

    /// How the triggers feel, on those that can do that. Only what is new is sent.
    pub fn triggers(&mut self, feel: Triggers) {
        for pad in &mut self.pads {
            if pad.feels != feel && pad.open_to_effects(self.full) {
                pad.handle.triggers(feel);
                pad.feels = feel;
            }
        }
    }
}

impl Drop for Pads {
    fn drop(&mut self) {
        self.pads.clear();
        sdl::stop();
    }
}
