//! A touchpad does nothing until it is pressed: hands rest on it, and brush it
//! without meaning to. That press only wakes it. Awake it answers the lightest
//! touch, also after the buttons were used for a while, for as long as its user
//! stays where they are. Elsewhere it sleeps again, unless it was the touchpad
//! itself that led there. Where its user wants it so it needs no press at all.

use crate::touch::Touch;

#[derive(Default)]
pub struct Wake {
    awake: bool,
    /// Held down since the press that woke it: that one clicks nothing.
    waking: bool,
    /// The last thing done was on the touchpad, not with a button or a stick.
    in_use: bool,
    was: Touch,
}

impl Wake {
    /// `pressed`: the pad is held down; `busy`: a button or a stick is;
    /// `always`: here it never sleeps. Returns whether it is awake.
    pub fn read(&mut self, pressed: bool, busy: bool, always: bool) -> bool {
        self.waking &= pressed;
        self.awake |= always;
        if pressed && !self.awake {
            (self.awake, self.waking) = (true, true);
        }
        if busy {
            self.in_use = false;
        } else if pressed {
            self.in_use = true;
        }
        self.awake
    }

    /// The pad held down is a click.
    pub fn clicks(&self) -> bool {
        self.awake && !self.waking
    }

    /// What the fingers did, now that it is awake.
    pub fn touched(&mut self, touch: Touch, busy: bool) {
        // What was scrolled goes on by itself: that is nobody's finger.
        let done = touch.taps != self.was.taps || (touch.on && touch != self.was);
        self.in_use |= done && !busy;
        self.was = touch;
    }

    /// Its user has gone somewhere else.
    pub fn new_place(&mut self) {
        self.awake &= self.in_use;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn moved(to: i32) -> Touch {
        Touch {
            on: true,
            slid: [to, 0],
            ..Touch::default()
        }
    }

    #[test]
    fn only_a_press_wakes_it_and_that_press_is_no_click() {
        let mut wake = Wake::default();
        assert!(!wake.read(false, false, false));
        assert!(wake.read(true, false, false) && !wake.clicks());
        // Held on, it is still the same press.
        assert!(wake.read(true, false, false) && !wake.clicks());
        assert!(wake.read(false, false, false));
        assert!(wake.read(true, false, false) && wake.clicks());
    }

    #[test]
    fn where_it_never_sleeps_a_press_is_a_click_and_past_it_it_sleeps() {
        let mut wake = Wake::default();
        assert!(wake.read(false, false, true));
        assert!(wake.read(true, false, true) && wake.clicks());
        // A button led away from there.
        wake.read(false, true, true);
        wake.new_place();
        assert!(!wake.read(false, false, false));
        // It wakes there by itself, and the finger on it leads on.
        wake.new_place();
        assert!(wake.read(false, false, true));
        wake.touched(moved(5), false);
        wake.new_place();
        assert!(wake.read(false, false, false));
    }

    #[test]
    fn the_buttons_leave_it_awake_until_they_lead_elsewhere() {
        let mut wake = Wake::default();
        wake.read(true, false, false);
        wake.read(false, false, false);
        // The touchpad itself led there.
        wake.touched(moved(5), false);
        wake.new_place();
        assert!(wake.read(false, false, false));
        // A button in between, in the same place.
        assert!(wake.read(false, true, false));
        assert!(wake.read(false, false, false));
        // A finger that only lies there changes nothing.
        wake.touched(moved(5), false);
        wake.new_place();
        assert!(!wake.read(false, false, false));
    }
}
