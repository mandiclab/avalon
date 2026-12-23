//! What a stretch of sound is like, small enough to be compared with another:
//! for every eighth of a second 32 yes-or-noes, whether the sound moved up or
//! down in 32 bands. The same music gives almost the same ones however it was
//! packed and however loud it is, and different music gives different ones.

use std::{f32::consts::TAU, ops::Range};

/// What the sound has to come as: one channel, this many times a second.
pub const RATE: u32 = 8000;

/// How much of the sound one print looks at, and how far it is to the next.
const WINDOW: usize = 4096;
const HOP: usize = 1024;
/// Seconds from one print to the next.
const STEP_S: f64 = HOP as f64 / RATE as f64;
/// A print says how the sound changed since this many prints before it.
const SINCE: usize = 4;
const BANDS: usize = 33;
/// The bands are between these, in Hz: where music is, and any packing keeps it.
const LOWEST: f32 = 200.0;
const HIGHEST: f32 = 3000.0;
/// Quieter than this (of 32768, on average) there is nothing to compare.
const QUIET: f32 = 40.0;

/// Two stretches are the same while fewer than this many of 32 differ, on
/// average over `AROUND` prints. Of different sound about 16 do.
const SAME: u32 = 11;
const AROUND: usize = 24;
const FEW: usize = 5;
/// What two prints count as when one is of silence: as nothing alike.
const NOTHING_ALIKE: u32 = 16;

/// The prints of a sound, one after another; none where it is silent.
#[derive(Clone, Debug, Default)]
pub struct Prints(Vec<Option<u32>>);

impl Prints {
    pub fn of(sound: &[i16]) -> Self {
        let bell: Vec<f32> = (0..WINDOW)
            .map(|i| 0.5 - 0.5 * (TAU * i as f32 / WINDOW as f32).cos())
            .collect();
        let edges: Vec<usize> = (0..=BANDS)
            .map(|band| {
                let hertz = LOWEST * (HIGHEST / LOWEST).powf(band as f32 / BANDS as f32);
                (hertz * WINDOW as f32 / RATE as f32).round() as usize
            })
            .collect();
        let turns = turns();
        let mut before: Vec<[f32; BANDS]> = Vec::new();
        let mut parts = vec![(0.0, 0.0); WINDOW];
        let prints = sound.windows(WINDOW).step_by(HOP).map(|window| {
            let mut loud = 0.0;
            for ((part, &dot), bell) in parts.iter_mut().zip(window).zip(&bell) {
                loud += f32::from(dot).abs();
                *part = (f32::from(dot) * bell, 0.0);
            }
            transform(&mut parts, &turns);
            let mut bands = [0.0; BANDS];
            for (band, edge) in bands.iter_mut().zip(edges.windows(2)) {
                let strength: f32 = (parts[edge[0]..edge[1]].iter())
                    .map(|(re, im)| re * re + im * im)
                    .sum();
                *band = (strength / (edge[1] - edge[0]) as f32 + 1.0).ln();
            }
            before.push(bands);
            let since = before.len().checked_sub(SINCE + 1)?;
            if loud / (WINDOW as f32) < QUIET {
                return None;
            }
            let then = &before[since];
            Some((0..BANDS - 1).fold(0, |print, band| {
                let now = bands[band] - bands[band + 1];
                let up = now - (then[band] - then[band + 1]) > 0.0;
                print << 1 | u32::from(up)
            }))
        });
        Self(prints.collect())
    }

    /// The longest stretch that is in both, where it is in each (in seconds).
    pub fn shared(&self, other: &Self) -> Option<(Range<f64>, Range<f64>)> {
        let (a, b) = (&self.0[..], &other.0[..]);
        let mut best: Option<(Range<usize>, isize)> = None;
        // Every way of laying one beside the other.
        for shift in 1 - b.len() as isize..a.len() as isize {
            let from_a = shift.max(0) as usize;
            let from_b = (-shift).max(0) as usize;
            let (a, b) = (&a[from_a..], &b[from_b..]);
            let longest = best.as_ref().map_or(AROUND, |(run, _)| run.len());
            if a.len().min(b.len()) <= longest {
                continue;
            }
            if let Some(run) = longest_run(a, b).filter(|run| run.len() > longest) {
                best = Some((from_a + run.start..from_a + run.end, shift));
            }
        }
        let (run, shift) = best?;
        // A print is of the sound around it: from before it to the end of its window.
        let seconds = |at: usize| at as f64 * STEP_S;
        let from = seconds(run.start.saturating_sub(SINCE)) + 0.25;
        let to = seconds(run.end) + 0.25;
        let later = shift as f64 * STEP_S;
        Some((from..to, (from - later).max(0.0)..(to - later).max(0.0)))
    }
}

fn differ(a: Option<u32>, b: Option<u32>) -> u32 {
    match (a, b) {
        (Some(a), Some(b)) => (a ^ b).count_ones(),
        _ => NOTHING_ALIKE,
    }
}

/// The longest run in which the two are the same, laid beside each other so.
fn longest_run(a: &[Option<u32>], b: &[Option<u32>]) -> Option<Range<usize>> {
    let length = a.len().min(b.len());
    let same = |sum: u32| sum < SAME * AROUND as u32;
    let mut sum: u32 = (0..AROUND).map(|i| differ(a[i], b[i])).sum();
    let mut begun = same(sum).then_some(0);
    let mut best = 0..0;
    for end in AROUND..=length {
        // `sum` is of the prints in end - AROUND..end.
        match (begun, same(sum)) {
            (None, true) => begun = Some(end - AROUND),
            (Some(start), false) => {
                if end - 1 - start > best.len() {
                    best = start..end - 1;
                }
                begun = None;
            }
            _ => {}
        }
        if end < length {
            sum += differ(a[end], b[end]);
            sum -= differ(a[end - AROUND], b[end - AROUND]);
        }
    }
    if let Some(start) = begun
        && length - start > best.len()
    {
        best = start..length;
    }
    // At its ends are prints that only came along with their neighbours: it goes
    // from the first few that are alike themselves to the last few.
    let alike = |from: &usize| {
        let sum: u32 = (*from..from + FEW).map(|i| differ(a[i], b[i])).sum();
        sum < SAME * FEW as u32
    };
    let mut few = best.start..best.end.saturating_sub(FEW - 1);
    let first = few.clone().find(alike)?;
    let last = few.rfind(alike)?;
    Some(first..last + FEW)
}

/// The turns the transform goes by.
fn turns() -> Vec<(f32, f32)> {
    (0..WINDOW / 2)
        .map(|i| {
            let angle = -TAU * i as f32 / WINDOW as f32;
            (angle.cos(), angle.sin())
        })
        .collect()
}

/// The strength of each pitch in a window (a fast Fourier transform, in place).
fn transform(parts: &mut [(f32, f32)], turns: &[(f32, f32)]) {
    let size = parts.len();
    let bits = size.trailing_zeros();
    for i in 0..size {
        let j = i.reverse_bits() >> (usize::BITS - bits);
        if i < j {
            parts.swap(i, j);
        }
    }
    let mut half = 1;
    while half < size {
        let step = size / (half * 2);
        for pair in parts.chunks_exact_mut(half * 2) {
            let (low, high) = pair.split_at_mut(half);
            for (i, (low, high)) in low.iter_mut().zip(high).enumerate() {
                let (cos, sin) = turns[i * step];
                let turned = (high.0 * cos - high.1 * sin, high.0 * sin + high.1 * cos);
                *high = (low.0 - turned.0, low.1 - turned.1);
                *low = (low.0 + turned.0, low.1 + turned.1);
            }
        }
        half *= 2;
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Seconds of something like music: a few tones at once, others every fifth of a second.
    pub fn music(seed: u32, seconds: f64) -> Vec<i16> {
        let mut dice = seed.wrapping_mul(2_654_435_761) | 1;
        let mut roll = || {
            dice ^= dice << 13;
            dice ^= dice >> 17;
            dice ^= dice << 5;
            dice as f32 / u32::MAX as f32
        };
        let note = RATE as usize / 5;
        let mut sound = Vec::new();
        while (sound.len() as f64) < seconds * f64::from(RATE) {
            let tones: Vec<f32> = (0..5).map(|_| 200.0 * 15_f32.powf(roll())).collect();
            for i in 0..note {
                let at = i as f32 / RATE as f32;
                let wave: f32 = tones.iter().map(|tone| (TAU * tone * at).sin()).sum();
                sound.push((wave * 2000.0 + (roll() - 0.5) * 1500.0) as i16);
            }
        }
        sound
    }

    #[test]
    fn finds_the_same_music_in_two_sounds() {
        let theme = music(7, 40.0);
        let quieter: Vec<i16> = theme.iter().map(|dot| dot / 3).collect();
        let a = [music(1, 31.3), theme, music(2, 60.0)].concat();
        let b = [music(3, 75.55), quieter, music(4, 20.0)].concat();
        let (in_a, in_b) = Prints::of(&a).shared(&Prints::of(&b)).unwrap();
        for (found, wanted) in [(in_a, 31.4..71.4), (in_b, 75.6..115.6)] {
            assert!((found.start - wanted.start).abs() < 1.0, "{found:?}");
            assert!((found.end - wanted.end).abs() < 1.0, "{found:?}");
        }
    }

    #[test]
    fn silence_and_other_music_are_not_the_same() {
        let short = |shared: Option<(Range<f64>, Range<f64>)>| {
            shared.is_none_or(|(a, _)| a.end - a.start < 6.0)
        };
        let silence = Prints::of(&vec![0; RATE as usize * 60]);
        assert!(short(silence.shared(&silence)));
        let (a, b) = (music(5, 90.0), music(6, 90.0));
        assert!(short(Prints::of(&a).shared(&Prints::of(&b))));
        assert!(short(Prints::default().shared(&Prints::of(&a))));
    }
}
