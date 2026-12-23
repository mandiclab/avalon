//! What fingers do on a touchpad, as on a laptop's: one moves the cursor, two
//! scroll, a short touch is a click.
//!
//! It is told in totals that only grow, not in what is new: whoever looks less
//! often than it is read, or was told late, misses nothing by comparing two.

use std::time::{Duration, Instant};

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
/// How soon a scroll let go of slows down...
const GLIDES: f32 = 0.3;
/// ...and under this, a second, it stands.
const STANDS: f32 = 0.06 * ACROSS;
/// The speed it is let go of with is of about this last time, in seconds.
const RECENT: f32 = 0.035;
/// A reading that came late carries nothing far.
const LONGEST_STEP: f32 = 0.05;

/// Two-finger scrolling and the rest, since the controller came. Down and
/// right are positive; both ways in the same measure, [`ACROSS`] being the
/// width of the pad.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Touch {
    /// A finger is on it.
    pub on: bool,
    /// How far one finger went.
    pub slid: [i32; 2],
    /// How far two went together, and what they scrolled went on by itself.
    pub scrolled: [i32; 2],
    pub taps: u32,
}

/// Where the fingers are, each way 0 to 1: always the same one in the same place.
pub type Fingers = [Option<[f32; 2]>; 2];

/// One touch, from the first finger down to the last one up.
struct Going {
    since: Instant,
    /// Two were down at once: it scrolls to its end.
    two: bool,
    /// Moves nothing yet.
    settling: bool,
    /// Whether it may still be a tap.
    still: bool,
    /// How far the finger is from where it came down.
    gone: [f32; 2],
}

/// Follows the fingers from reading to reading.
#[derive(Default)]
pub struct Follower {
    fingers: Fingers,
    going: Option<Going>,
    read_at: Option<Instant>,
    slid: [f32; 2],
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
            on,
            slid: self.slid.map(|way| way.round() as i32),
            scrolled: self.scrolled.map(|way| way.round() as i32),
            taps: self.taps,
        }
    }

    fn touched(&mut self, before: Fingers, pressed: bool, now: Instant, seconds: f32) {
        let going = self.going.get_or_insert_with(|| {
            // What still went on is stopped, as a hand on a wheel does.
            self.speed = [0.0; 2];
            Going {
                since: now,
                two: false,
                settling: true,
                still: true,
                gone: [0.0; 2],
            }
        });
        if self.fingers.iter().all(Option::is_some) {
            going.two = true;
            going.still = false;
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
            add(&mut self.scrolled, step);
            if seconds > 0.0 {
                let fresh = 1.0 - (-seconds / RECENT).exp();
                for way in 0..2 {
                    self.speed[way] += (step[way] / seconds - self.speed[way]) * fresh;
                }
            }
            return;
        }
        add(&mut going.gone, step);
        let far = length(going.gone) > NOWHERE;
        going.still &= !far && !pressed;
        if !going.settling {
            add(&mut self.slid, step);
        } else if far || pressed || now - going.since > SETTLES {
            // It gets all it was held back.
            going.settling = false;
            add(&mut self.slid, going.gone);
        }
    }

    fn let_go(&mut self, now: Instant, seconds: f32) {
        if let Some(going) = self.going.take()
            && going.still
            && now - going.since <= TAP
        {
            if !going.settling {
                // Back to what it was on as the finger came down.
                add(&mut self.slid, going.gone.map(|way| -way));
            }
            self.taps += 1;
        }
        if length(self.speed) < STANDS {
            self.speed = [0.0; 2];
            return;
        }
        add(&mut self.scrolled, self.speed.map(|way| way * seconds));
        let left = (-seconds / GLIDES).exp();
        self.speed = self.speed.map(|way| way * left);
    }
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
    fn a_finger_moves_the_cursor_as_far_as_it_goes() {
        let mut hand = Hand::new();
        let touch = hand.goes([0.2, 0.2], [0.6, 0.6], false, 200);
        assert_eq!(touch.slid, [2000, 900]);
        assert_eq!(hand.is(UP, false, 400).slid, [2000, 900]);
        assert_eq!(hand.2.scrolled, [0, 0]);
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
