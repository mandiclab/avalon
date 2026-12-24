//! Songs on their way into the store: two channels of whatever there were, at
//! the rate of the output.

use rtrb::Producer;
use rubato::{
    Fft, FixedSync, Resampler, WindowFunction, audioadapter_buffers::direct::InterleavedSlice,
};

use crate::link::SIDES;

/// Turned to another rate at least so many frames at a time, all at once: the longer, the cleaner the top.
const CHUNK: usize = 1024;

pub struct Feed {
    to: Producer<f32>,
    /// Of the output.
    rate: u32,
    /// Frames put into the store or about to be.
    made: u64,
    /// Made, with no room in the store yet.
    waiting: Vec<f32>,
    sent: usize,
    change: Option<Change>,
    two: Vec<f32>,
}

/// From one rate to another. It goes on over the end of a song into the next one of the same rate.
struct Change {
    from: u32,
    with: Fft<f32>,
    input: Vec<f32>,
    output: Vec<f32>,
    /// Frames it makes before the first real one.
    trim: usize,
    /// Which frame its first one was, and how many went in since.
    began: u64,
    taken: u64,
}

impl Feed {
    pub fn new(to: Producer<f32>, rate: u32) -> Self {
        Self {
            to,
            rate,
            made: 0,
            waiting: Vec::new(),
            sent: 0,
            change: None,
            two: Vec::new(),
        }
    }

    /// Which frame of the output the next sound will be.
    pub fn here(&self) -> u64 {
        self.change
            .as_ref()
            .map_or(self.made, |change| change.end(self.rate))
    }

    /// Nothing more goes in until there is room again.
    pub fn is_full(&self) -> bool {
        !self.waiting.is_empty()
    }

    /// What has not gone into the store yet is not needed: another sound comes.
    pub fn forget(&mut self) {
        self.made -= (self.waiting.len() - self.sent) as u64 / SIDES as u64;
        self.waiting.clear();
        self.sent = 0;
        self.change = None;
    }

    pub fn push(&mut self, samples: &[f32], rate: u32, channels: usize) -> Result<(), String> {
        if self
            .change
            .as_ref()
            .is_some_and(|change| change.from != rate)
        {
            self.finish()?;
        }
        if rate == self.rate {
            let before = self.waiting.len();
            two_of(samples, channels, &mut self.waiting);
            self.made += ((self.waiting.len() - before) / SIDES) as u64;
        } else {
            if self.change.is_none() {
                self.change = Some(Change::new(rate, self.rate, self.made)?);
            }
            self.two.clear();
            two_of(samples, channels, &mut self.two);
            let change = self.change.as_mut().expect("made above");
            change.taken += (self.two.len() / SIDES) as u64;
            self.made += change.push(&self.two, &mut self.waiting)?;
        }
        self.pump();
        Ok(())
    }

    /// The sound ends here: what is still being turned comes out too.
    pub fn finish(&mut self) -> Result<(), String> {
        let end = self.here();
        if let Some(mut change) = self.change.take() {
            let silence = [0.0; CHUNK * SIDES];
            while self.made < end {
                self.made += change.push(&silence, &mut self.waiting)?;
            }
            let over = (self.made - end) as usize * SIDES;
            self.waiting
                .truncate(self.waiting.len().saturating_sub(over));
            self.made = end;
        }
        self.pump();
        Ok(())
    }

    /// Puts into the store what there is room for.
    pub fn pump(&mut self) {
        let left = &self.waiting[self.sent..];
        // Whole frames only.
        let room = (self.to.slots() / SIDES * SIDES).min(left.len());
        if self.to.push_entire_slice(&left[..room]).is_ok() {
            self.sent += room;
        }
        if self.sent == self.waiting.len() {
            self.waiting.clear();
            self.sent = 0;
        }
    }
}

impl Change {
    fn new(from: u32, to: u32, began: u64) -> Result<Self, String> {
        // An even number of the smallest it can be, so its middle is on a frame and nothing is moved by half of one.
        let smallest = (from / gcd(from, to)) as usize;
        let chunk = smallest * CHUNK.div_ceil(smallest).next_multiple_of(2);
        let with = Fft::new_custom(
            from as usize,
            to as usize,
            chunk,
            1,
            SIDES,
            WindowFunction::BlackmanHarris2,
            FixedSync::Input,
        )
        .map_err(|cause| cause.to_string())?;
        Ok(Self {
            from,
            input: Vec::new(),
            output: vec![0.0; with.output_frames_max() * SIDES],
            trim: with.output_delay(),
            with,
            began,
            taken: 0,
        })
    }

    fn end(&self, rate: u32) -> u64 {
        self.began + self.taken * u64::from(rate) / u64::from(self.from)
    }

    /// How many frames came out.
    fn push(&mut self, samples: &[f32], out: &mut Vec<f32>) -> Result<u64, String> {
        self.input.extend_from_slice(samples);
        let before = out.len();
        let mut used = 0;
        loop {
            let need = self.with.input_frames_next();
            let Some(input) = self.input.get(used * SIDES..(used + need) * SIDES) else {
                break;
            };
            let room = self.output.len() / SIDES;
            let input = InterleavedSlice::new(input, SIDES, need).map_err(|e| e.to_string())?;
            let mut output = InterleavedSlice::new_mut(&mut self.output, SIDES, room)
                .map_err(|e| e.to_string())?;
            let (_, made) = self
                .with
                .process_into_buffer(&input, &mut output, None)
                .map_err(|e| e.to_string())?;
            used += need;
            let trimmed = self.trim.min(made);
            self.trim -= trimmed;
            out.extend_from_slice(&self.output[trimmed * SIDES..made * SIDES]);
        }
        self.input.drain(..used * SIDES);
        Ok(((out.len() - before) / SIDES) as u64)
    }
}

fn gcd(a: u32, b: u32) -> u32 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// One channel is heard on both sides; of more than two, those in the middle and
/// behind go to both a little quieter, and it all fits (ITU-R BS.775).
fn two_of(samples: &[f32], channels: usize, out: &mut Vec<f32>) {
    const SIDE: f32 = std::f32::consts::FRAC_1_SQRT_2;
    match channels {
        1 => out.extend(samples.iter().flat_map(|&sample| [sample, sample])),
        2 => out.extend_from_slice(samples),
        _ => out.extend(samples.chunks_exact(channels).flat_map(|frame| {
            let (mut left, mut right, mut most) = (frame[0], frame[1], 1.0);
            let rest = match channels {
                // Left, right, middle; or left, right and two behind.
                3 => &[(2, SIDE, SIDE)][..],
                4 => &[(2, SIDE, 0.0), (3, 0.0, SIDE)][..],
                5 => &[(2, SIDE, SIDE), (3, SIDE, 0.0), (4, 0.0, SIDE)][..],
                // The fourth is the subwoofer's, which small speakers cannot play.
                6 => &[(2, SIDE, SIDE), (4, SIDE, 0.0), (5, 0.0, SIDE)][..],
                _ => &[
                    (2, SIDE, SIDE),
                    (4, SIDE, 0.0),
                    (5, 0.0, SIDE),
                    (6, SIDE, 0.0),
                    (7, 0.0, SIDE),
                ][..],
            };
            for &(at, to_left, to_right) in rest {
                let sample = frame.get(at).copied().unwrap_or_default();
                left += sample * to_left;
                right += sample * to_right;
                most += to_left;
            }
            [left / most, right / most]
        })),
    }
}

#[cfg(test)]
mod tests {
    use rtrb::RingBuffer;

    use super::*;

    #[test]
    fn a_tone_is_the_same_tone_at_another_rate() {
        let tone = |rate: u32, frames: usize| -> Vec<f32> {
            let turn = std::f64::consts::TAU * 1000.0 / f64::from(rate);
            (0..frames)
                .map(|i| ((i as f64 * turn).sin() * 0.5) as f32)
                .collect()
        };
        for (from, to) in [(44_100, 48_000), (96_000, 48_000), (48_000, 44_100)] {
            let (store, mut heard) = RingBuffer::new(to as usize * SIDES * 2);
            let mut feed = Feed::new(store, to);
            // In pieces, as a song is read.
            for piece in tone(from, from as usize).chunks(1152) {
                feed.push(piece, from, 1).unwrap();
            }
            assert_eq!(feed.here(), u64::from(to));
            feed.finish().unwrap();
            assert_eq!(feed.here(), u64::from(to));
            let mut out = vec![0.0; heard.slots()];
            heard.pop_entire_slice(&mut out).unwrap();
            assert_eq!(out.len(), to as usize * SIDES);
            let right = tone(to, to as usize);
            // Its ends are cut out of nothing, which no filter can follow.
            let off = (2000..to as usize - 2000)
                .map(|i| {
                    (out[i * SIDES] - right[i])
                        .abs()
                        .max((out[i * SIDES + 1] - right[i]).abs())
                })
                .fold(0.0, f32::max);
            assert!(off < 1e-5, "{from} to {to}: off by {off}");
        }
    }

    #[test]
    fn six_channels_never_go_over() {
        let mut out = Vec::new();
        two_of(&[1.0; 6], 6, &mut out);
        assert!((out[0] - 1.0).abs() < 1e-6 && (out[1] - 1.0).abs() < 1e-6);
    }
}
