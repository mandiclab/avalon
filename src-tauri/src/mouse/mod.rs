//! The mouse and the keyboard from a controller, over what only knows those: a
//! game's launcher, a window of Steam's, a game's own menu. The left stick (or
//! a finger on the touchpad) moves the system's own mouse, A (or the touchpad
//! pressed or tapped) clicks, X is the right button, the right stick (or two
//! fingers) scrolls, the D-pad is the arrows, B is Escape, and Y brings
//! avalon's keyboard, which writes into whatever has the front.
//!
//! It is on by itself over a small window that comes before a game and over a
//! window avalon had Steam open; over a game it is turned on in the overlay.
//! Off, it costs nothing.

#[cfg(windows)]
mod windows;
#[cfg(windows)]
use windows as system;
// Written so that it can be looked at by the compiler anywhere.
#[cfg(all(unix, not(target_os = "macos")))]
mod linux;
#[cfg(all(unix, not(target_os = "macos")))]
use linux as system;
#[cfg(target_os = "macos")]
mod mac;
#[cfg(target_os = "macos")]
use mac as system;

use std::{
    sync::{Mutex, PoisonError},
    time::{Duration, Instant},
};

use avalon_pads::{ACROSS, Button, Family, Pad, Touch};

/// Screen heights a second, the stick pushed all the way: as in avalon's browser.
const SPEED: f32 = 1.15;
/// Notches of a wheel a second.
const SCROLL_SPEED: f32 = 22.0;
/// Across the whole touchpad the mouse goes this many screen heights: less slowly, further quickly (avalon-pads).
const SLIDE: f32 = 1.5;
/// And two fingers going as far turn the wheel this many notches.
const SLIDE_SCROLLS: f32 = 18.0;
/// How long the button is down for a tap: a program that only looks now and then sees it too.
const TAPPED: Duration = Duration::from_millis(40);
/// As in ui/src/lib/input/steer.ts.
const DEAD_ZONE: f32 = 0.16;
const CURVE: f32 = 1.7;
/// An arrow held.
const REPEAT_AFTER: Duration = Duration::from_millis(420);
const REPEAT_EVERY: Duration = Duration::from_millis(70);
/// A reading that came late moves nothing far.
const LONGEST_STEP: f32 = 0.05;
/// A window asked of Steam comes up within this, or it does not.
const WINDOW_COMES: Duration = Duration::from_secs(20);

#[derive(Clone, Copy, PartialEq, Eq, Debug, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Key {
    Enter,
    Escape,
    Erase,
    Left,
    Right,
    Up,
    Down,
}

/// What the mouse is on for.
#[derive(Clone, Copy, PartialEq, Debug)]
enum For {
    Nothing,
    /// Turned on in the overlay, until the game is over or it is turned off.
    Game,
    /// The small window before a game.
    Launcher,
    /// A window avalon asked Steam for, at this time, and whether it came;
    /// until avalon has the front again.
    Steam(Instant, bool),
}

#[cfg(windows)]
pub use system::alt_enter;

static ON: Mutex<For> = Mutex::new(For::Nothing);

fn on<T>(with: impl FnOnce(&mut For) -> T) -> T {
    with(&mut ON.lock().unwrap_or_else(PoisonError::into_inner))
}

/// From the overlay.
pub fn turn(is_on: bool) {
    on(|on| *on = if is_on { For::Game } else { For::Nothing });
}

pub fn is_on() -> bool {
    on(|on| *on != For::Nothing)
}

/// A game's window came up: a small one is there to be clicked in.
pub fn game_window(full: bool) {
    on(|on| match (full, *on) {
        (false, _) => *on = For::Launcher,
        // Asked for over the launcher, it stays.
        (true, For::Game) => {}
        (true, _) => *on = For::Nothing,
    });
}

/// Steam was asked to show a window of its own, over avalon.
pub fn steam_window() {
    on(|on| *on = For::Steam(Instant::now(), false));
}

/// Whether it is to work now. `followed`: a page of avalon's has the
/// controllers; `home`: and it is not only the overlay's, over something else.
pub fn wanted(followed: bool, home: bool, playing: bool) -> bool {
    on(|on| match *on {
        For::Nothing => false,
        For::Game | For::Launcher => !followed && playing,
        For::Steam(asked, came) => {
            // Back in avalon, or no window ever took the front.
            if (home && came) || (!came && asked.elapsed() > WINDOW_COMES) {
                *on = For::Nothing;
                return false;
            }
            if !followed {
                *on = For::Steam(asked, true);
            }
            !followed
        }
    })
}

/// A Steam window has the front, not a game: the main button leads back to avalon.
pub fn over_steam() -> bool {
    on(|on| matches!(on, For::Steam(..)))
}

pub struct Mouse {
    system: Option<system::System>,
    /// It is at work.
    working: bool,
    at: Instant,
    /// The buttons held, as they were last read...
    held: u32,
    /// ...and those that were pressed for someone else: they count once let go.
    not_ours: u32,
    left: bool,
    right: bool,
    arrow: Option<(Key, Instant)>,
    /// How the touchpads stood, by their controllers.
    touches: Vec<(u32, Touch)>,
    /// A tap holds the left button until then.
    tapped: Option<Instant>,
    /// Less than a whole step, kept for the next.
    owed: [f32; 2],
    owed_scroll: [f32; 2],
}

impl Mouse {
    pub fn new() -> Self {
        system::undress();
        Self {
            system: None,
            working: false,
            at: Instant::now(),
            held: 0,
            not_ours: 0,
            left: false,
            right: false,
            arrow: None,
            touches: Vec::new(),
            tapped: None,
            owed: [0.0; 2],
            owed_scroll: [0.0; 2],
        }
    }

    fn system(&mut self) -> Option<&mut system::System> {
        if self.system.is_none() {
            self.system = system::System::new();
        }
        self.system.as_mut()
    }

    pub fn write(&mut self, text: &str) {
        if let Some(system) = self.system() {
            system.write(text);
        }
    }

    pub fn strike(&mut self, key: Key) {
        if let Some(system) = self.system() {
            system.key(key, true);
            system.key(key, false);
        }
    }

    /// Lets go of everything, and the system's cursor is its own again.
    pub fn rest(&mut self) {
        if !self.working {
            return;
        }
        self.working = false;
        let (left, right, arrow) = (self.left, self.right, self.arrow.take());
        (self.left, self.right, self.tapped) = (false, false, None);
        self.touches.clear();
        if let Some(system) = self.system() {
            if left {
                system.click(false, false);
            }
            if right {
                system.click(true, false);
            }
            if let Some((key, _)) = arrow {
                system.key(key, false);
            }
            system.dress(false);
        }
    }

    /// Does what the controllers say, over the window (0: not known). Gives
    /// whose controller asked for the keyboard, if one did.
    pub fn work(&mut self, pads: &[Pad], window: usize) -> Option<Family> {
        let now = Instant::now();
        let held = pads.iter().fold(0, |held, pad| held | pad.state.buttons);
        if !self.working {
            self.working = true;
            self.at = now;
            self.held = 0;
            self.not_ours = held;
            self.owed = [0.0; 2];
            self.owed_scroll = [0.0; 2];
        }
        let seconds = (now - self.at).as_secs_f32().min(LONGEST_STEP);
        self.at = now;
        self.not_ours &= held;
        let held = held & !self.not_ours;
        let before = std::mem::replace(&mut self.held, held);
        let is = |button: Button| held & (1 << button as u32) != 0;
        let pressed = |button: Button| is(button) && before & (1 << button as u32) == 0;

        let Touched {
            slid,
            scrolled,
            tapped,
        } = self.touched(pads);
        if tapped {
            self.tapped = Some(now + TAPPED);
        }
        self.tapped = self.tapped.filter(|until| *until > now);
        let left = is(Button::A) || is(Button::Touchpad) || self.tapped.is_some();
        let right = is(Button::X);
        let (was_left, was_right) = (self.left, self.right);
        (self.left, self.right) = (left, right);

        let [x, y] = lean(pads, 0);
        let [scroll_x, scroll_y] = lean(pads, 2);

        let arrow = [
            (Button::Up, Key::Up),
            (Button::Down, Key::Down),
            (Button::Left, Key::Left),
            (Button::Right, Key::Right),
        ]
        .into_iter()
        .find(|(button, _)| is(*button))
        .map(|(_, key)| key);
        let old_arrow = self.arrow;
        let mut strike_again = false;
        self.arrow = match (arrow, old_arrow) {
            (Some(key), Some((old, due))) if key == old => {
                strike_again = now >= due;
                Some((
                    key,
                    if strike_again {
                        now + REPEAT_EVERY
                    } else {
                        due
                    },
                ))
            }
            (Some(key), _) => Some((key, now + REPEAT_AFTER)),
            (None, _) => None,
        };

        let mut owed = self.owed;
        let mut owed_scroll = self.owed_scroll;
        let system = self.system()?;
        let used = held != 0 || left || x != 0.0 || y != 0.0 || slid != [0.0; 2];
        if used {
            // Whoever has a real mouse in hand keeps their own cursor.
            system.dress(true);
        }
        if x != 0.0 || y != 0.0 || slid != [0.0; 2] {
            let height = system.height(window);
            owed[0] += (x * SPEED * seconds + slid[0]) * height;
            owed[1] += (y * SPEED * seconds + slid[1]) * height;
            let by = owed.map(f32::trunc);
            if by != [0.0; 2] {
                owed = [owed[0] - by[0], owed[1] - by[1]];
                system.move_by(by[0] as i32, by[1] as i32);
                system.keep_on_screen(window);
            }
        }
        if scroll_x != 0.0 || scroll_y != 0.0 || scrolled != [0.0; 2] {
            // What is under the fingers goes with them.
            owed_scroll[0] += scroll_x * SCROLL_SPEED * seconds - scrolled[0];
            owed_scroll[1] += scroll_y * SCROLL_SPEED * seconds - scrolled[1];
            owed_scroll = system.scroll(owed_scroll);
        }
        if left != was_left {
            system.click(false, left);
        }
        if right != was_right {
            system.click(true, right);
        }
        if old_arrow.map(|(key, _)| key) != arrow {
            if let Some((key, _)) = old_arrow {
                system.key(key, false);
            }
            if let Some(key) = arrow {
                system.key(key, true);
            }
        } else if strike_again && let Some(key) = arrow {
            system.key(key, true);
        }
        if pressed(Button::B) {
            system.key(Key::Escape, true);
            system.key(Key::Escape, false);
        }
        self.owed = owed;
        self.owed_scroll = owed_scroll;

        pressed(Button::Y)
            .then(|| {
                pads.iter()
                    .find(|pad| pad.state.holds(Button::Y))
                    .map(|pad| pad.family)
            })
            .flatten()
    }

    /// What was done on the touchpads since the last reading.
    fn touched(&mut self, pads: &[Pad]) -> Touched {
        let now = pads.iter().map(|pad| (pad.id, pad.state.touch)).collect();
        let before = std::mem::replace(&mut self.touches, now);
        let mut done = Touched::default();
        for (id, touch) in &self.touches {
            let Some((_, was)) = before.iter().find(|(old, _)| old == id) else {
                continue;
            };
            for way in 0..2 {
                let part = |now: i32, was: i32| (now - was) as f32 / ACROSS;
                done.slid[way] += part(touch.moved[way], was.moved[way]) * SLIDE;
                done.scrolled[way] += part(touch.scrolled[way], was.scrolled[way]) * SLIDE_SCROLLS;
            }
            done.tapped |= touch.taps != was.taps;
        }
        done
    }
}

/// Done on the touchpads between two readings.
#[derive(Default)]
struct Touched {
    /// By one finger, in screen heights.
    slid: [f32; 2],
    /// By two, in notches of a wheel.
    scrolled: [f32; 2],
    tapped: bool,
}

impl Drop for Mouse {
    fn drop(&mut self) {
        self.rest();
    }
}

/// The stick pushed furthest, small tilts moving finely. `first`: 0 the left one, 2 the right one.
fn lean(pads: &[Pad], first: usize) -> [f32; 2] {
    pads.iter()
        .map(|pad| [first, first + 1].map(|way| f32::from(pad.state.sticks[way]) / 100.0))
        .max_by(|one, other| one[0].hypot(one[1]).total_cmp(&other[0].hypot(other[1])))
        .map_or([0.0; 2], curved)
}

fn curved([x, y]: [f32; 2]) -> [f32; 2] {
    let tilt = x.hypot(y);
    if tilt < DEAD_ZONE {
        return [0.0; 2];
    }
    let speed = ((tilt - DEAD_ZONE) / (1.0 - DEAD_ZONE))
        .min(1.0)
        .powf(CURVE);
    [x / tilt * speed, y / tilt * speed]
}

/// The system's cursor is its own again: avalon is closing.
pub fn undress() {
    system::undress();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stick_at_rest_moves_nothing_and_a_full_one_goes_all_the_way() {
        assert_eq!(curved([0.1, 0.1]), [0.0, 0.0]);
        assert_eq!(curved([1.0, 0.0]), [1.0, 0.0]);
        let half = curved([0.0, -0.5]);
        assert!(half[0] == 0.0 && half[1] < 0.0 && half[1] > -0.4);
    }

    #[test]
    fn it_is_on_over_a_launcher_and_goes_when_the_game_is_there() {
        game_window(false);
        assert!(is_on() && wanted(false, false, true));
        // Not under the overlay, nor with no game.
        assert!(!wanted(true, false, true) && !wanted(false, false, false));
        game_window(true);
        assert!(!is_on());
        // Turned on by hand, it stays for the game itself.
        turn(true);
        game_window(true);
        assert!(is_on());
        // Over a window of Steam's, until avalon is in front again.
        steam_window();
        assert!(!wanted(true, true, false));
        assert!(wanted(false, false, false) && over_steam());
        // The keyboard over it, and back.
        assert!(!wanted(true, false, false));
        assert!(wanted(false, false, false));
        assert!(!wanted(true, true, false) && !is_on());
    }
}
