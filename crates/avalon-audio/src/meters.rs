//! What the instruments show of the sound on its way out: how loud each side
//! is, as a needle and as a peak, and how loud each third of an octave.

use std::{
    f32::consts::TAU,
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, Instant},
};

use realfft::{RealFftPlanner, RealToComplex, num_complex::Complex};
use rtrb::{Consumer, Producer, RingBuffer};
use serde::Serialize;

use crate::link::SIDES;

/// Nothing at all, in dB.
const NOTHING: f32 = -100.0;
pub const THIRDS: usize = 31;
/// A needle's own weight: it is 99 % of the way there in 300 ms.
const NEEDLE_SECONDS: f32 = 0.065;
/// A peak falls so many dB a second; what stands on it waits, and then falls too.
const PEAK_FALLS: f32 = 24.0;
const HOLD_WAITS: f32 = 1.5;
const HOLD_FALLS: f32 = 30.0;
const BAND_RISES_SECONDS: f32 = 0.022;
const BAND_FALLS: f32 = 46.0;
const CAP_WAITS: f32 = 0.9;
const CAP_FALLS: f32 = 34.0;
/// So much of the latest sound the thirds are taken from.
const LOOK_SECONDS: f32 = 0.17;

/// Where the output puts what it plays, while somebody looks.
#[derive(Default)]
pub struct Tap {
    watched: AtomicBool,
    /// Of the output there is now, with its rate.
    from: Mutex<Option<(Consumer<f32>, u32)>>,
}

impl Tap {
    fn from(&self) -> MutexGuard<'_, Option<(Consumer<f32>, u32)>> {
        self.from.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn is_watched(&self) -> bool {
        self.watched.load(Ordering::Relaxed)
    }

    /// For another output.
    pub fn begin(&self, rate: u32) -> Producer<f32> {
        let (to, from) = RingBuffer::new(rate as usize / 4 * SIDES);
        *self.from() = Some((from, rate));
        to
    }
}

/// All in dB, to a tenth.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Reading {
    pub needles: [f32; SIDES],
    pub peaks: [f32; SIDES],
    /// The highest a moment ago.
    pub holds: [f32; SIDES],
    pub thirds: Vec<f32>,
    pub caps: Vec<f32>,
}

/// It is read for as long as this is held.
pub struct Watching(Arc<AtomicBool>);

impl Drop for Watching {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

/// Tells what they show so many times a second; once all of it lies still, only when it moves again.
pub fn watch(
    tap: Arc<Tap>,
    times: u32,
    mut tell: impl FnMut(Reading) + Send + 'static,
) -> Watching {
    let stop = Arc::new(AtomicBool::new(false));
    let stopped = stop.clone();
    let every = Duration::from_secs(1) / times.clamp(1, 120);
    thread::spawn(move || {
        let mut meters = Meters::new();
        let (mut last, mut before) = (None, Instant::now());
        while !stopped.load(Ordering::Relaxed) {
            thread::sleep(every);
            tap.watched.store(true, Ordering::Relaxed);
            meters.take(&tap);
            meters.go_on(before.elapsed().as_secs_f32());
            before = Instant::now();
            let reading = meters.reading();
            if last.as_ref() != Some(&reading) {
                tell(reading.clone());
                last = Some(reading);
            }
        }
        tap.watched.store(false, Ordering::Relaxed);
    });
    Watching(stop)
}

/// Rises at once, waits, and falls.
#[derive(Clone, Copy)]
struct Held {
    at: f32,
    waited: f32,
}

impl Held {
    fn go_on(&mut self, to: f32, seconds: f32, waits: f32, falls: f32) {
        self.waited += seconds;
        if to >= self.at {
            *self = Self {
                at: to,
                waited: 0.0,
            };
        } else if self.waited > waits {
            self.at = (self.at - falls * seconds).max(to).max(NOTHING);
        }
    }
}

const LOW: Held = Held {
    at: NOTHING,
    waited: 0.0,
};

struct Meters {
    rate: u32,
    /// The latest of both sides together, the oldest first.
    sound: Vec<f32>,
    /// What came since the last time: its power and its highest, of each side.
    sums: [f32; SIDES],
    tops: [f32; SIDES],
    frames: usize,
    power: [f32; SIDES],
    peaks: [f32; SIDES],
    holds: [Held; SIDES],
    thirds: [f32; THIRDS],
    caps: [Held; THIRDS],
    fft: Option<Transform>,
}

struct Transform {
    fft: Arc<dyn RealToComplex<f32>>,
    window: Vec<f32>,
    input: Vec<f32>,
    output: Vec<Complex<f32>>,
}

impl Meters {
    fn new() -> Self {
        Self {
            rate: 0,
            sound: Vec::new(),
            sums: [0.0; SIDES],
            tops: [0.0; SIDES],
            frames: 0,
            power: [0.0; SIDES],
            peaks: [NOTHING; SIDES],
            holds: [LOW; SIDES],
            thirds: [NOTHING; THIRDS],
            caps: [LOW; THIRDS],
            fft: None,
        }
    }

    fn take(&mut self, tap: &Tap) {
        let mut from = tap.from();
        let Some((from, rate)) = &mut *from else {
            return;
        };
        if self.rate != *rate {
            self.rate = *rate;
            self.sound.clear();
            self.fft = Some(Transform::new(*rate));
        }
        let there = from.slots() / SIDES * SIDES;
        if let Ok(chunk) = from.read_chunk(there) {
            let samples: Vec<f32> = chunk.into_iter().collect();
            self.hear(&samples);
        }
    }

    fn hear(&mut self, samples: &[f32]) {
        for frame in samples.as_chunks::<SIDES>().0 {
            for (side, sample) in frame.iter().enumerate() {
                self.sums[side] += sample * sample;
                self.tops[side] = self.tops[side].max(sample.abs());
            }
            self.sound.push((frame[0] + frame[1]) / 2.0);
            self.frames += 1;
        }
        let size = self.fft.as_ref().map_or(0, |fft| fft.window.len());
        let over = self.sound.len().saturating_sub(size);
        self.sound.drain(..over);
    }

    fn go_on(&mut self, seconds: f32) {
        let heard = std::mem::take(&mut self.frames);
        for side in 0..SIDES {
            let mean = std::mem::take(&mut self.sums[side]) / heard.max(1) as f32;
            self.power[side] +=
                (mean - self.power[side]) * (1.0 - (-seconds / NEEDLE_SECONDS).exp());
            let top = 20.0 * (std::mem::take(&mut self.tops[side]) + 1e-5).log10();
            self.peaks[side] = (self.peaks[side] - PEAK_FALLS * seconds)
                .max(top)
                .max(NOTHING);
            self.holds[side].go_on(self.peaks[side], seconds, HOLD_WAITS, HOLD_FALLS);
        }
        let thirds = self
            .fft
            .as_mut()
            .filter(|_| heard > 0)
            .and_then(|fft| fft.thirds(&self.sound, self.rate));
        for i in 0..THIRDS {
            let to = thirds.map_or(NOTHING, |all| all[i]);
            let at = &mut self.thirds[i];
            *at = if to > *at {
                *at + (to - *at) * (1.0 - (-seconds / BAND_RISES_SECONDS).exp())
            } else {
                (*at - BAND_FALLS * seconds).max(to)
            };
            self.caps[i].go_on(*at, seconds, CAP_WAITS, CAP_FALLS);
        }
    }

    fn reading(&self) -> Reading {
        let tenth = |db: f32| (db.max(NOTHING) * 10.0).round() / 10.0;
        Reading {
            // A full tone is 0, and its power is half of its height.
            needles: self
                .power
                .map(|power| tenth(10.0 * (power * 2.0 + 1e-10).log10())),
            peaks: self.peaks.map(tenth),
            holds: self.holds.map(|held| tenth(held.at)),
            thirds: self.thirds.iter().copied().map(tenth).collect(),
            caps: self.caps.iter().map(|held| tenth(held.at)).collect(),
        }
    }
}

impl Transform {
    fn new(rate: u32) -> Self {
        let size = ((rate as f32 * LOOK_SECONDS) as usize).next_power_of_two();
        let fft = RealFftPlanner::new().plan_fft_forward(size);
        // Blackman's.
        let window = (0..size)
            .map(|i| i as f32 / size as f32 * TAU)
            .map(|turn| 0.42 - 0.5 * turn.cos() + 0.08 * (2.0 * turn).cos())
            .collect();
        Self {
            input: fft.make_input_vec(),
            output: fft.make_output_vec(),
            fft,
            window,
        }
    }

    /// How loud each third of an octave is, 20 Hz to 20 kHz.
    fn thirds(&mut self, sound: &[f32], rate: u32) -> Option<[f32; THIRDS]> {
        let size = self.window.len();
        // What is not there yet was silence.
        let (before, now) = self.input.split_at_mut(size - sound.len().min(size));
        before.fill(0.0);
        now.copy_from_slice(sound);
        for (sample, share) in self.input.iter_mut().zip(&self.window) {
            *sample *= share;
        }
        self.fft.process(&mut self.input, &mut self.output).ok()?;
        let hz = rate as f32 / size as f32;
        Some(std::array::from_fn(|i| {
            let middle = 1000.0 * 2_f32.powf((i as f32 - 17.0) / 3.0);
            let from = middle * 2_f32.powf(-1.0 / 6.0) / hz;
            let to = middle * 2_f32.powf(1.0 / 6.0) / hz;
            let bins = from as usize..=to.ceil() as usize;
            let power: f32 = bins
                .filter_map(|bin| {
                    let share = (bin as f32 + 0.5).min(to) - (bin as f32 - 0.5).max(from);
                    let power = self.output.get(bin)?.norm_sqr() / (size * size) as f32;
                    Some(power * share.clamp(0.0, 1.0))
                })
                .sum();
            10.0 * (power + 1e-10).log10() + 3.0
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tone_is_shown_where_and_as_loud_as_it_is() {
        for rate in [44_100, 96_000] {
            let mut meters = Meters::new();
            meters.rate = rate;
            meters.fft = Some(Transform::new(rate));
            let frame = rate as usize / 50;
            for at in 0..50 {
                let some: Vec<f32> = (at * frame..(at + 1) * frame)
                    .flat_map(|i| {
                        let one = (TAU * 1000.0 * i as f32 / rate as f32).sin();
                        [one * 0.5, one * 0.05]
                    })
                    .collect();
                meters.hear(&some);
                meters.go_on(0.02);
            }
            let shown = meters.reading();
            assert!((shown.needles[0] + 6.0).abs() < 0.3, "{shown:?}");
            assert!((shown.needles[1] + 26.0).abs() < 0.3, "{shown:?}");
            assert!((shown.peaks[0] + 6.0).abs() < 0.3, "{shown:?}");
            let loudest = (0..THIRDS).max_by(|&a, &b| shown.thirds[a].total_cmp(&shown.thirds[b]));
            assert_eq!(loudest, Some(17), "{shown:?}");
            assert!(shown.thirds[17] - shown.thirds[12] > 40.0, "{shown:?}");

            // And then there is silence.
            for _ in 0..400 {
                meters.go_on(0.02);
            }
            let shown = meters.reading();
            assert!(
                shown.holds.iter().chain(&shown.caps).all(|db| *db <= -99.0),
                "{shown:?}"
            );
        }
    }
}
