//! What fingers do on a touchpad, as on a laptop's: one moves the cursor, two
//! scroll, a short touch is a click.
//!
//! It is told in totals that only grow, not in what is new: whoever looks less
//! often than it is read, or was told late, misses nothing by comparing two.

use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

/// All of a touchpad across, in the numbers of [`Touch`].
pub const ACROSS: f32 = 5000.0;
/// How much lower a touchpad is than it is wide.
const SHAPE: f32 = 0.45;

/// A touch this short, that went nowhere, is a tap.
const TAP: Duration = Duration::from_millis(250);
/// Nowhere: a little over a millimetre of a DualSense's five centimetres. A
/// finger never lifts off quite where it came down.
const NOWHERE: f32 = 0.025 * ACROSS;
/// A finger that has only come down moves nothing for this long, unless it has
/// gone somewhere: its tap would push the cursor off what it is on.
const SETTLES: Duration = Duration::from_millis(80);
/// Pushing the pad down rolls the finger on it. That is no movement: what it did
/// this shortly before is taken back, if it was no more than this...
const ROLLS: Duration = Duration::from_millis(70);
const ROLLED: f32 = 0.02 * ACROSS;
/// ...and held down, it has to go this far before it drags.
const DRAGS: f32 = 0.03 * ACROSS;
/// Two fingers have to go this far, about a millimetre and a half, before it is
/// known where they are going.
const HEADS: f32 = 0.03 * ACROSS;
/// Few go straight: a hand reaching over the pad goes up and down at a slant.
/// This far from upright, in degrees, is still up and down...
const UPRIGHT: f32 = 46.0;
/// ...from here on it is across, and what is between goes both ways.
const LEVEL: f32 = 64.0;
/// Once it goes one way, only a clear turn has it go the other.
const TURNS_LEVEL: f32 = 68.0;
const TURNS_UPRIGHT: f32 = 32.0;
/// Where they have been going lately is of about this last stretch.
const STRETCH: f32 = 0.1 * ACROSS;
/// However hard it was flicked, it goes on no faster than this, a second.
const FASTEST: f32 = 2.4 * ACROSS;
/// How soon a scroll let go of slows down...
const GLIDES: f32 = 0.22;
/// ...and under this, a second, it stands.
const STANDS: f32 = 0.06 * ACROSS;
/// The speed it is let go of with is of about this last time, in seconds.
const RECENT: f32 = 0.035;
/// A reading that came late carries nothing far.
const LONGEST_STEP: f32 = 0.05;
/// The cursor goes less far than the finger that moves slowly, to be exact, and
/// further the faster it goes: a finger's way counts so many times over...
const FINE: f32 = 0.35;
const FAR: f32 = 2.6;
/// ...at these speeds, in widths of the pad a second, and evenly between them.
const SLOW: f32 = 0.15;
const FAST: f32 = 4.0;
/// How fast it goes is of about this last time, in seconds.
const PACED: f32 = 0.02;

/// Two-finger scrolling and the rest, since the controller came. Down and
/// right are positive; both ways in the same measure, [`ACROSS`] being the
/// width of the pad.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Touch {
    /// It answers: it was pressed (see `wake.rs`). Asleep, nothing else of this changes.
    pub awake: bool,
    /// A finger is on it.
    pub on: bool,
    /// How far one finger went.
    pub slid: [i32; 2],
    /// How far it takes a cursor: slowly less, quickly more.
    pub moved: [i32; 2],
    /// How far two went together, and what they scrolled went on by itself.
    pub scrolled: [i32; 2],
    pub taps: u32,
}

/// Where the fingers are, each way 0 to 1: always the same one in the same place.
pub type Fingers = [Option<[f32; 2]>; 2];

/// Where two fingers are going.
#[derive(Clone, Copy, PartialEq)]
enum Heading {
    Unknown,
    UpDown,
    Across,
    Both,
}

impl Heading {
    fn of(way: [f32; 2]) -> Self {
        match slant(way) {
            slant if slant < UPRIGHT => Self::UpDown,
            slant if slant > LEVEL => Self::Across,
            _ => Self::Both,
        }
    }

    /// The part of a step that goes this way.
    fn part(self, [x, y]: [f32; 2]) -> [f32; 2] {
        match self {
            Self::Unknown => [0.0; 2],
            Self::UpDown => [0.0, y],
            Self::Across => [x, 0.0],
            Self::Both => [x, y],
        }
    }
}

/// One touch, from the first finger down to the last one up.
struct Going {
    since: Instant,
    /// Two were down at once: it scrolls to its end.
    two: bool,
    heading: Heading,
    /// Where two have been going lately, and how far.
    lately: [f32; 2],
    /// The pad is held down.
    pressed: bool,
    /// Moves nothing yet, since then.
    settling: Option<Instant>,
    /// Whether it may still be a tap.
    still: bool,
    /// How far the finger is from where it came down, or where it was as the pad was...
    gone: [f32; 2],
    /// ...and the cursor.
    led: [f32; 2],
}

impl Going {
    fn new(now: Instant) -> Self {
        Self {
            since: now,
            two: false,
            heading: Heading::Unknown,
            lately: [0.0; 2],
            pressed: false,
            settling: Some(now),
            still: true,
            gone: [0.0; 2],
            led: [0.0; 2],
        }
    }

    /// What a step of two fingers scrolls: only where they mean to go.
    fn head(&mut self, step: [f32; 2]) -> [f32; 2] {
        let stays = (1.0 - length(step) / STRETCH).max(0.0);
        self.lately = [0, 1].map(|way| self.lately[way] * stays + step[way]);
        if self.heading == Heading::Unknown {
            add(&mut self.gone, step);
            if length(self.gone) < HEADS {
                return [0.0; 2];
            }
            // It gets all it was held back.
            self.heading = Heading::of(self.gone);
            return self.heading.part(self.gone);
        }
        if length(self.lately) > STRETCH / 2.0 {
            let slant = slant(self.lately);
            self.heading = match self.heading {
                Heading::UpDown if slant > TURNS_LEVEL => Heading::Across,
                Heading::Across if slant < TURNS_UPRIGHT => Heading::UpDown,
                same => same,
            };
        }
        self.heading.part(step)
    }
}

/// Follows the fingers from reading to reading.
#[derive(Default)]
pub struct Follower {
    fingers: Fingers,
    going: Option<Going>,
    read_at: Option<Instant>,
    slid: [f32; 2],
    moved: [f32; 2],
    /// The last of both, for when the pad is pushed down.
    slid_lately: VecDeque<(Instant, [f32; 2], [f32; 2])>,
    /// How fast the one finger goes, in widths of the pad a second.
    pace: f32,
    scrolled: [f32; 2],
    taps: u32,
    /// How fast it scrolls, in a second.
    speed: [f32; 2],
}

impl Follower {
    /// `pressed`: the pad itself is held down, which is a click of its own.
    pub fn read(&mut self, fingers: Fingers, pressed: bool, now: Instant) -> Touch {
        let seconds = self
            .read_at
            .map_or(0.0, |at| (now - at).as_secs_f32().min(LONGEST_STEP));
        self.read_at = Some(now);
        let before = std::mem::replace(&mut self.fingers, fingers);
        let on = fingers.iter().any(Option::is_some);
        if on {
            self.touched(before, pressed, now, seconds);
        } else {
            self.let_go(now, seconds);
        }
        Touch {
            awake: true,
            on,
            slid: self.slid.map(|way| way.round() as i32),
            moved: self.moved.map(|way| way.round() as i32),
            scrolled: self.scrolled.map(|way| way.round() as i32),
            taps: self.taps,
        }
    }

    /// It sleeps: whatever the fingers do is not followed.
    pub fn sleep(&mut self) -> Touch {
        (self.fingers, self.going, self.read_at) = ([None; 2], None, None);
        self.speed = [0.0; 2];
        Touch {
            awake: false,
            ..self.read([None; 2], false, Instant::now())
        }
    }

    fn touched(&mut self, before: Fingers, pressed: bool, now: Instant, seconds: f32) {
        if self.going.is_none() {
            // What still went on is stopped, as a hand on a wheel does.
            self.speed = [0.0; 2];
            self.pace = 0.0;
            self.slid_lately.clear();
        }
        let going = self.going.get_or_insert_with(|| Going::new(now));
        if !going.two && self.fingers.iter().all(Option::is_some) {
            (going.two, going.still) = (true, false);
            going.gone = [0.0; 2];
        }
        // One of two may only rest there: the one that goes further counts.
        let step = before
            .iter()
            .zip(&self.fingers)
            .filter_map(|(from, to)| {
                let ([x, y], [to_x, to_y]) = ((*from)?, (*to)?);
                Some([(to_x - x) * ACROSS, (to_y - y) * ACROSS * SHAPE])
            })
            .max_by(|one, other| length(*one).total_cmp(&length(*other)))
            .unwrap_or_default();
        if going.two {
            let step = going.head(step);
            add(&mut self.scrolled, step);
            if seconds > 0.0 {
                let fresh = 1.0 - (-seconds / RECENT).exp();
                for way in 0..2 {
                    self.speed[way] += (step[way] / seconds - self.speed[way]) * fresh;
                }
            }
            return;
        }
        if pressed != going.pressed {
            if pressed {
                let since = |at: &Instant| now - *at <= ROLLS;
                let (mut rolled, mut led) = ([0.0; 2], [0.0; 2]);
                for (_, step, by) in self.slid_lately.iter().filter(|(at, ..)| since(at)) {
                    add(&mut rolled, *step);
                    add(&mut led, *by);
                }
                if length(rolled) <= ROLLED {
                    add(&mut self.slid, rolled.map(|way| -way));
                    add(&mut self.moved, led.map(|way| -way));
                }
            }
            self.slid_lately.clear();
            going.still = false;
            going.pressed = pressed;
            going.settling = Some(now);
            going.gone = [0.0; 2];
        }
        if seconds > 0.0 {
            let fresh = 1.0 - (-seconds / PACED).exp();
            self.pace += (length(step) / ACROSS / seconds - self.pace) * fresh;
        }
        add(&mut going.gone, step);
        let gone = length(going.gone);
        going.still &= gone <= NOWHERE;
        let moves = match going.settling {
            None => step,
            // It drags from where it was pressed, with no jump.
            Some(_) if pressed && gone > DRAGS => [0.0; 2],
            Some(_) if pressed => return,
            // It gets all it was held back.
            Some(since) if gone > NOWHERE || now - since > SETTLES => going.gone,
            Some(_) => return,
        };
        going.settling = None;
        let led = moves.map(|way| way * reach(self.pace));
        add(&mut self.slid, moves);
        add(&mut self.moved, led);
        add(&mut going.led, led);
        self.slid_lately.push_back((now, moves, led));
        while self
            .slid_lately
            .front()
            .is_some_and(|(at, ..)| now - *at > ROLLS)
        {
            self.slid_lately.pop_front();
        }
    }

    fn let_go(&mut self, now: Instant, seconds: f32) {
        if let Some(going) = self.going.take()
            && going.still
            && now - going.since <= TAP
        {
            if going.settling.is_none() {
                // Back to what it was on as the finger came down.
                add(&mut self.slid, going.gone.map(|way| -way));
                add(&mut self.moved, going.led.map(|way| -way));
            }
            self.taps += 1;
        }
        let speed = length(self.speed);
        if speed > FASTEST {
            self.speed = self.speed.map(|way| way * FASTEST / speed);
        }
        if speed < STANDS {
            self.speed = [0.0; 2];
            return;
        }
        add(&mut self.scrolled, self.speed.map(|way| way * seconds));
        let left = (-seconds / GLIDES).exp();
        self.speed = self.speed.map(|way| way * left);
    }
}

/// How many times over a finger's way counts for a cursor, going this fast.
fn reach(pace: f32) -> f32 {
    let part = ((pace - SLOW) / (FAST - SLOW)).clamp(0.0, 1.0);
    FINE + (FAR - FINE) * part
}

/// How far from upright, in degrees: 0 is up or down, 90 across.
fn slant([x, y]: [f32; 2]) -> f32 {
    x.abs().atan2(y.abs()).to_degrees()
}

fn length([x, y]: [f32; 2]) -> f32 {
    x.hypot(y)
}

fn add(to: &mut [f32; 2], by: [f32; 2]) {
    to[0] += by[0];
    to[1] += by[1];
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Reads every 4 ms, as avalon does.
    struct Hand(Follower, Instant, Touch);

    impl Hand {
        fn new() -> Self {
            Self(Follower::default(), Instant::now(), Touch::default())
        }

        fn is(&mut self, fingers: Fingers, pressed: bool, milliseconds: u64) -> Touch {
            for _ in 0..milliseconds / 4 {
                self.1 += Duration::from_millis(4);
                self.2 = self.0.read(fingers, pressed, self.1);
            }
            self.2
        }

        /// From one place to another in `milliseconds`, both fingers when `two`.
        fn goes(&mut self, from: [f32; 2], to: [f32; 2], two: bool, milliseconds: u64) -> Touch {
            let steps = milliseconds / 4;
            for step in 0..=steps {
                let part = step as f32 / steps as f32;
                let at = [0, 1].map(|way| from[way] + (to[way] - from[way]) * part);
                self.is([Some(at), two.then_some([at[0] + 0.2, at[1]])], false, 4);
            }
            self.2
        }
    }

    const UP: Fingers = [None, None];
    const DOWN: Fingers = [Some([0.5, 0.5]), None];

    #[test]
    fn a_short_touch_is_a_tap_and_moves_nothing() {
        let mut hand = Hand::new();
        hand.is(DOWN, false, 60);
        let touch = hand.is(UP, false, 40);
        assert_eq!((touch.taps, touch.slid, touch.on), (1, [0, 0], false));
        // One that trembled and stayed a little longer leaves the cursor where it was.
        hand.goes([0.5, 0.5], [0.515, 0.51], false, 160);
        assert_ne!(hand.2.slid, [0, 0]);
        let touch = hand.is(UP, false, 40);
        assert_eq!((touch.taps, touch.slid), (2, [0, 0]));
    }

    #[test]
    fn what_is_no_tap() {
        let mut hand = Hand::new();
        // Held.
        hand.is(DOWN, false, 400);
        assert_eq!(hand.is(UP, false, 40).taps, 0);
        // Gone somewhere, however quickly.
        hand.goes([0.2, 0.5], [0.4, 0.5], false, 80);
        assert_eq!(hand.is(UP, false, 40).taps, 0);
        // The pad pressed down is a click already.
        hand.is(DOWN, true, 60);
        assert_eq!(hand.is(UP, false, 40).taps, 0);
        // Two fingers.
        hand.is([Some([0.3, 0.5]), Some([0.6, 0.5])], false, 60);
        assert_eq!(hand.is(UP, false, 40).taps, 0);
    }

    #[test]
    fn put_to_sleep_it_is_as_it_was() {
        let mut hand = Hand::new();
        let there = hand.goes([0.2, 0.2], [0.6, 0.6], false, 200);
        hand.is(UP, false, 40);
        // Not even a tap that was on its way counts.
        hand.is(DOWN, false, 60);
        let asleep = hand.0.sleep();
        assert_eq!((asleep.awake, asleep.on), (false, false));
        assert_eq!((asleep.taps, asleep.moved), (0, there.moved));
        // The press that wakes it moves nothing, and let go of it is no tap.
        hand.is([Some([0.8, 0.3]), None], true, 60);
        hand.is([Some([0.8, 0.3]), None], false, 60);
        let touch = hand.is(UP, false, 40);
        assert_eq!((touch.taps, touch.moved), (0, there.moved));
    }

    #[test]
    fn a_finger_moves_the_cursor_as_far_as_it_goes() {
        let mut hand = Hand::new();
        let touch = hand.goes([0.2, 0.2], [0.6, 0.6], false, 200);
        assert_eq!(touch.slid, [2000, 900]);
        assert_eq!(hand.is(UP, false, 400).slid, [2000, 900]);
        assert_eq!(hand.2.scrolled, [0, 0]);
    }

    #[test]
    fn slowly_the_cursor_is_exact_and_quickly_it_goes_far() {
        // How far it goes for each part of the finger's way.
        let gain = |to: f32, milliseconds| {
            let mut hand = Hand::new();
            let touch = hand.goes([0.1, 0.5], [to, 0.5], false, milliseconds);
            touch.moved[0] as f32 / touch.slid[0] as f32
        };
        let (slow, usual, quick) = (gain(0.2, 1000), gain(0.5, 400), gain(0.8, 160));
        assert!(slow < 0.4, "{slow}");
        assert!((0.75..1.1).contains(&usual), "{usual}");
        assert!(quick > 2.0, "{quick}");
        // One quick go across most of the pad is more than a wide screen's 1.78
        // heights, a whole pad being 1.5 of them.
        assert!(quick * 0.7 * 1.5 > 1.78, "{quick}");
    }

    #[test]
    fn a_tap_and_a_press_leave_the_cursor_where_it_was() {
        let mut hand = Hand::new();
        hand.goes([0.5, 0.5], [0.515, 0.51], false, 160);
        assert_ne!(hand.2.moved, [0, 0]);
        assert_eq!(hand.is(UP, false, 40).moved, [0, 0]);
        let mut hand = Hand::new();
        hand.goes([0.2, 0.2], [0.5, 0.5], false, 200);
        let there = hand.is([Some([0.5, 0.5]), None], false, 200);
        hand.goes([0.5, 0.5], [0.51, 0.51], false, 40);
        hand.is([Some([0.52, 0.52]), None], true, 100);
        assert_eq!(hand.2.moved, there.moved);
    }

    #[test]
    fn pushing_the_pad_down_moves_nothing_until_it_drags() {
        let mut hand = Hand::new();
        hand.goes([0.2, 0.2], [0.5, 0.5], false, 200);
        let there = hand.is([Some([0.5, 0.5]), None], false, 200);
        // The finger rolls a little as it pushes, and while it holds.
        hand.goes([0.5, 0.5], [0.51, 0.51], false, 40);
        hand.is([Some([0.52, 0.52]), None], true, 100);
        assert_eq!(hand.2.slid, there.slid);
        // Going on, it drags.
        for step in 0..=25 {
            let at = 0.52 + step as f32 * 0.01;
            hand.is([Some([at, 0.52]), None], true, 4);
        }
        let dragged = hand.2.slid[0] - there.slid[0];
        assert!((1050..=1200).contains(&dragged), "{dragged}");
        assert_eq!(hand.2.slid[1], there.slid[1]);
    }

    #[test]
    fn two_go_where_they_mean_to() {
        // A hand reaching over the pad goes up at a slant: only up.
        let mut hand = Hand::new();
        let touch = hand.goes([0.4, 0.9], [0.55, 0.2], true, 200);
        assert_eq!(touch.scrolled[0], 0);
        assert!(touch.scrolled[1] < -1400, "{touch:?}");
        // It goes on that way alone.
        assert_eq!(hand.is(UP, false, 200).scrolled[0], 0);
        // Across, not quite level.
        let mut hand = Hand::new();
        let touch = hand.goes([0.1, 0.4], [0.6, 0.65], true, 200);
        assert_eq!(touch.scrolled[1], 0);
        assert!(touch.scrolled[0] > 2300, "{touch:?}");
        // Halfway between: both.
        let mut hand = Hand::new();
        let touch = hand.goes([0.1, 0.1], [0.5, 0.65], true, 200);
        assert!(
            touch.scrolled[0] > 1500 && touch.scrolled[1] > 900,
            "{touch:?}"
        );
        // A clear turn on the way is followed.
        let mut hand = Hand::new();
        hand.goes([0.3, 0.2], [0.3, 0.6], true, 160);
        let turned = hand.goes([0.3, 0.6], [0.7, 0.6], true, 160);
        assert!(turned.scrolled[0] > 1200, "{turned:?}");
    }

    #[test]
    fn two_scroll_and_it_goes_on_a_little() {
        let mut hand = Hand::new();
        let touch = hand.goes([0.4, 0.2], [0.4, 0.6], true, 160);
        assert_eq!((touch.slid, touch.scrolled), ([0, 0], [0, 900]));
        // One of them lifts first: the other does not move the cursor.
        hand.goes([0.4, 0.6], [0.4, 0.7], false, 8);
        let let_go = hand.is(UP, false, 8);
        assert_eq!(let_go.slid, [0, 0]);
        let later = hand.is(UP, false, 200);
        assert!(later.scrolled[1] > let_go.scrolled[1] + 300);
        let stood = hand.is(UP, false, 3000);
        assert_eq!(hand.is(UP, false, 400), stood);
        // Stopped before it was let go of, it stays there.
        hand.goes([0.4, 0.2], [0.4, 0.6], true, 160);
        let rested = hand.is([Some([0.4, 0.6]), Some([0.6, 0.6])], false, 200);
        assert!((hand.is(UP, false, 400).scrolled[1] - rested.scrolled[1]).abs() <= 1);
        // A finger put down stops what still goes on.
        hand.goes([0.4, 0.2], [0.4, 0.6], true, 160);
        hand.is(UP, false, 40);
        let caught = hand.is(DOWN, false, 40);
        assert_eq!(hand.is(DOWN, false, 40).scrolled, caught.scrolled);
    }
}
