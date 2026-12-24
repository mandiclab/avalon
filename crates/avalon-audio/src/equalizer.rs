//! Ten bands, each an octave: what is raised is made room for first, so nothing
//! is cut off at the top. Flat, it is not there at all and every sample stays
//! as it is.

use std::f64::consts::{SQRT_2, TAU};

use crate::link::SIDES;

pub const BANDS: usize = 10;
/// The middle of each, in Hz.
const MIDDLES: [f64; BANDS] = [
    31.0, 62.0, 125.0, 250.0, 500.0, 1000.0, 2000.0, 4000.0, 8000.0, 16_000.0,
];
/// The first and the last take all below and above them, from here on.
const LOW_HZ: f64 = 44.0;
const HIGH_HZ: f64 = 11_300.0;
const WIDTH: f64 = 1.1;
/// Most of one, up or down.
pub const MOST_DB: f32 = 12.0;
/// A band moves this fast, in steps of so many frames: it is heard at once, without a click.
const DB_PER_SECOND: f64 = 120.0;
const STEP_FRAMES: usize = 64;

/// How much each band is raised or lowered, in dB.
pub type Gains = [f32; BANDS];

#[derive(Clone, Copy, Default)]
struct Filter {
    b: [f64; 3],
    a: [f64; 2],
}

/// Robert Bristow-Johnson's filters, as browsers have them too.
fn filter(band: usize, gain: f64, rate: f64) -> Filter {
    let hz = match band {
        0 => LOW_HZ,
        9 => HIGH_HZ,
        _ => MIDDLES[band],
    };
    // Higher than there is any sound in it.
    if gain == 0.0 || hz >= rate * 0.49 {
        return Filter {
            b: [1.0, 0.0, 0.0],
            a: [0.0; 2],
        };
    }
    let up = 10_f64.powf(gain / 40.0);
    let (sin, cos) = (TAU * hz / rate).sin_cos();
    let (b, a) = match band {
        0 | 9 => {
            // The high one is the low one with its pitches turned round.
            let cos = if band == 0 { cos } else { -cos };
            let turned = if band == 0 { 1.0 } else { -1.0 };
            let slope = sin * SQRT_2 * up.sqrt();
            let (more, less) = (up + 1.0, up - 1.0);
            (
                [
                    up * (more - less * cos + slope),
                    turned * 2.0 * up * (less - more * cos),
                    up * (more - less * cos - slope),
                ],
                [
                    more + less * cos + slope,
                    turned * -2.0 * (less + more * cos),
                    more + less * cos - slope,
                ],
            )
        }
        _ => {
            let alpha = sin / (2.0 * WIDTH);
            (
                [1.0 + alpha * up, -2.0 * cos, 1.0 - alpha * up],
                [1.0 + alpha / up, -2.0 * cos, 1.0 - alpha / up],
            )
        }
    };
    Filter {
        b: b.map(|one| one / a[0]),
        a: [a[1] / a[0], a[2] / a[0]],
    }
}

impl Filter {
    /// How much it changes this pitch, in dB.
    fn at(&self, hz: f64, rate: f64) -> f64 {
        let turn = TAU * hz / rate;
        let power = |c: [f64; 3]| {
            let re = c[0] + c[1] * turn.cos() + c[2] * (2.0 * turn).cos();
            let im = c[1] * turn.sin() + c[2] * (2.0 * turn).sin();
            re * re + im * im
        };
        10.0 * (power(self.b) / power([1.0, self.a[0], self.a[1]])).log10()
    }
}

/// The most that any pitch is raised, in dB: so much quieter all of it has to be.
pub fn headroom(gains: &Gains) -> f32 {
    const RATE: f64 = 48_000.0;
    const PITCHES: i32 = 160;
    let filters: [Filter; BANDS] =
        std::array::from_fn(|band| filter(band, gains[band].into(), RATE));
    let most = (0..PITCHES)
        .map(|i| 20.0 * 1000_f64.powf(f64::from(i) / f64::from(PITCHES - 1)))
        .map(|hz| filters.iter().map(|one| one.at(hz, RATE)).sum::<f64>())
        .fold(0.0, f64::max);
    most as f32
}

pub struct Equalizer {
    rate: f64,
    now: [f64; BANDS],
    goal: [f64; BANDS],
    filters: [Filter; BANDS],
    /// What each remembers, of each side.
    past: [[[f64; 2]; BANDS]; SIDES],
}

impl Equalizer {
    pub fn new(rate: u32, gains: &Gains) -> Self {
        let rate = f64::from(rate);
        let now = gains.map(f64::from);
        Self {
            rate,
            now,
            goal: now,
            filters: std::array::from_fn(|band| filter(band, now[band], rate)),
            past: [[[0.0; 2]; BANDS]; SIDES],
        }
    }

    pub fn set(&mut self, gains: &Gains) {
        self.goal = gains.map(f64::from);
    }

    pub fn change(&mut self, samples: &mut [f32]) {
        for some in samples.chunks_mut(STEP_FRAMES * SIDES) {
            if self.now != self.goal {
                self.step();
            } else if self.now == [0.0; BANDS] {
                self.past = Default::default();
                return;
            }
            for frame in some.as_chunks_mut::<SIDES>().0 {
                for (sample, past) in frame.iter_mut().zip(&mut self.past) {
                    let mut one = f64::from(*sample);
                    for (Filter { b, a }, past) in self.filters.iter().zip(past) {
                        let out = b[0] * one + past[0];
                        past[0] = b[1] * one - a[0] * out + past[1];
                        past[1] = b[2] * one - a[1] * out;
                        one = out;
                    }
                    *sample = one as f32;
                }
            }
        }
    }

    fn step(&mut self) {
        let most = DB_PER_SECOND * STEP_FRAMES as f64 / self.rate;
        for band in 0..BANDS {
            if self.now[band] != self.goal[band] {
                self.now[band] += (self.goal[band] - self.now[band]).clamp(-most, most);
                self.filters[band] = filter(band, self.now[band], self.rate);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How loud a tone comes out, in dB of how it went in.
    fn heard(gains: &Gains, hz: f64) -> f64 {
        let rate = 48_000;
        let mut tone: Vec<f32> = (0..rate)
            .flat_map(|i| [(TAU * hz * f64::from(i) / f64::from(rate)).sin() as f32 * 0.1; 2])
            .collect();
        Equalizer::new(rate as u32, gains).change(&mut tone);
        let late = &tone[tone.len() / 2..];
        let power = late.iter().map(|one| f64::from(one * one)).sum::<f64>() / late.len() as f64;
        10.0 * (power / 0.005).log10()
    }

    #[test]
    fn flat_it_is_not_there() {
        let before: Vec<f32> = (0..1000).map(|i| (i as f32 * 0.37).sin()).collect();
        let mut after = before.clone();
        Equalizer::new(44_100, &[0.0; BANDS]).change(&mut after);
        assert_eq!(before, after);
    }

    #[test]
    fn each_band_changes_its_own_pitch() {
        for (band, hz) in [(0, 20.0), (3, 250.0), (5, 1000.0), (9, 19_000.0)] {
            for gain in [-12.0, 6.0] {
                let mut gains = [0.0; BANDS];
                gains[band] = gain;
                let there = heard(&gains, hz);
                assert!(
                    (there - f64::from(gain)).abs() < 1.0,
                    "{hz} Hz by {gain}: {there}"
                );
                let far = if hz < 600.0 { 8000.0 } else { 60.0 };
                assert!(heard(&gains, far).abs() < 0.4, "{far} Hz");
            }
        }
    }

    #[test]
    fn there_is_room_for_what_is_raised() {
        assert_eq!(headroom(&[0.0; BANDS]), 0.0);
        assert_eq!(headroom(&[-3.0; BANDS]), 0.0);
        let bass = [6.0, 5.0, 4.0, 1.5, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0];
        let room = f64::from(headroom(&bass));
        assert!((6.0..10.0).contains(&room), "{room}");
        for hz in [25.0, 40.0, 62.0, 100.0] {
            assert!(heard(&bass, hz) <= room + 0.1);
        }
    }

    #[test]
    fn a_band_moves_without_a_click() {
        let mut tone: Vec<f32> = (0..48_000)
            .flat_map(|i| [(TAU * 200.0 * f64::from(i) / 48_000.0).sin() as f32 * 0.2; 2])
            .collect();
        let (one, two) = tone.split_at_mut(48_000);
        let mut equalizer = Equalizer::new(48_000, &[0.0; BANDS]);
        equalizer.change(one);
        equalizer.set(&[0.0, 0.0, 0.0, 12.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
        equalizer.change(two);
        let steepest = tone
            .windows(3)
            .step_by(2)
            .map(|some| (some[2] - some[0]).abs())
            .fold(0.0, f32::max);
        // As steep as that tone is by itself, that loud.
        assert!(
            steepest < 0.2 * 4.0 * (TAU * 200.0 / 48_000.0) as f32 * 1.1,
            "{steepest}"
        );
    }
}
