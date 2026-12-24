//! A whole song as a small grey picture: time from left to right, pitch from
//! the bottom up, and how bright says how loud. And from it where the sound
//! stops dead, which tells a FLAC that was made from an MP3; and how loud it is
//! to the ear, all in all (EBU R 128).

use std::{
    fs::File,
    io::{self, BufReader, BufWriter},
    path::Path,
};

use ebur128::{EbuR128, Mode};
use realfft::RealFftPlanner;

use serde::{Deserialize, Serialize};

use crate::reader::Reader;

pub const COLUMNS: usize = 1600;
pub const ROWS: usize = 384;

/// Looks for each column.
const LOOKS: usize = 2;
/// Between looks at a song that does not say how long it is.
const UNKNOWN_HOP: f64 = 4096.0;
/// The quietest that is seen, and from it to the brightest, in dB.
const FLOOR_DB: f32 = 112.0;
const RANGE_DB: f32 = 82.0;

/// An MP3 of any quality ends below this; higher up a record itself may.
const HIGHEST_CLIFF_HZ: f32 = 20_700.0;
/// How much must be gone within so many Hz to be a cliff, of 255; and how little is left above.
const FALL: i32 = 42;
const REACH_HZ: f32 = 700.0;
const SILENCE: i32 = 60;
/// A row is as loud as this share of it is at most: a click over all the pitches does not hide a cliff.
const SHARE: f32 = 0.95;
/// Music may end by itself this low.
const LOWEST_ROW: usize = ROWS / 9;
/// All songs are brought to this, in LUFS: as loud as the streaming services play them.
const AS_LOUD_AS: f32 = -14.0;
/// Nothing is heard.
const SILENT: f32 = -70.0;
/// It is said to the nearest of these.
const STEP_HZ: f32 = 500.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    /// [`COLUMNS`] × [`ROWS`], the highest pitch first.
    pub grey: Vec<u8>,
    /// The highest pitch the file can hold, in Hz.
    pub top: u32,
    pub loudness: Loudness,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Loudness {
    /// In LUFS.
    pub all: f32,
    /// Its highest sample; 1 is as high as one can be.
    pub peak: f32,
}

impl Loudness {
    /// What the song is multiplied with to be as loud as every other; a quiet one with high peaks only as far as they fit.
    pub fn gain(self) -> f32 {
        if self.all <= SILENT {
            return 1.0;
        }
        10_f32
            .powf((AS_LOUD_AS - self.all) / 20.0)
            .min(1.0 / self.peak.max(0.01))
    }
}

/// Reads all of the song; none once `stop` says so.
pub fn look(path: &Path, stop: impl Fn() -> bool) -> Result<Option<Picture>, String> {
    let mut reader = Reader::open(path)?;
    let (rate, channels) = (reader.rate(), reader.channels());
    let size = match rate {
        ..50_000 => 2048,
        50_000..100_000 => 4096,
        _ => 8192,
    };
    let hop = reader.frames().map_or(UNKNOWN_HOP, |frames| {
        (frames.saturating_sub(size as u64) as f64 / (COLUMNS * LOOKS) as f64).max(1.0)
    });

    let fft = RealFftPlanner::<f32>::new().plan_fft_forward(size);
    let window: Vec<f32> = (0..size)
        .map(|i| 0.5 - 0.5 * (std::f32::consts::TAU * i as f32 / size as f32).cos())
        .collect();
    let mut input = fft.make_input_vec();
    let mut output = fft.make_output_vec();
    let mut scratch = fft.make_scratch_vec();

    // One moment after another, all channels together; what is behind is let go of.
    let mut sound: Vec<f32> = Vec::new();
    let mut before = 0_usize;
    let mut looks: Vec<[f32; ROWS]> = Vec::new();
    let mut ended = false;
    let mut meter = EbuR128::new(channels as u32, rate, Mode::I | Mode::SAMPLE_PEAK)
        .map_err(|cause| cause.to_string())?;
    while !ended {
        if stop() {
            return Ok(None);
        }
        match reader.read() {
            Ok(Some(samples)) => {
                meter
                    .add_frames_f32(samples)
                    .map_err(|cause| cause.to_string())?;
                let share = 1.0 / channels as f32;
                let moments = samples.chunks_exact(channels);
                sound.extend(moments.map(|them| them.iter().sum::<f32>() * share));
            }
            Ok(None) => ended = true,
            // What there is of it is shown.
            Err(_) if !looks.is_empty() => ended = true,
            Err(cause) => return Err(cause),
        }
        loop {
            let at = (looks.len() as f64 * hop) as usize;
            let from = at.saturating_sub(before);
            if from + size > sound.len() {
                let gone = from.min(sound.len());
                sound.drain(..gone);
                before += gone;
                break;
            }
            for (place, (sample, share)) in input.iter_mut().zip(sound[from..].iter().zip(&window))
            {
                *place = sample * share;
            }
            fft.process_with_scratch(&mut input, &mut output, &mut scratch)
                .map_err(|cause| cause.to_string())?;
            looks.push(std::array::from_fn(|row| {
                let half = size / 2;
                let from = row * half / ROWS;
                let to = ((row + 1) * half / ROWS).max(from + 1);
                // The very first is what is not sound at all.
                let powers = output[from.max(1)..to.max(2)].iter();
                powers.map(|one| one.norm_sqr()).fold(0.0, f32::max)
            }));
        }
    }
    if looks.is_empty() {
        return Err("too short to be looked at".to_owned());
    }

    let whole = (size as f32 / 4.0).powi(2);
    let mut grey = vec![0; COLUMNS * ROWS];
    for column in 0..COLUMNS {
        let from = column * looks.len() / COLUMNS;
        let to = ((column + 1) * looks.len()).div_ceil(COLUMNS).max(from + 1);
        let here = &looks[from..to.min(looks.len())];
        for row in 0..ROWS {
            let power = here.iter().map(|look| look[row]).sum::<f32>() / here.len() as f32;
            let loud = 10.0 * (power / whole + 1e-14).log10();
            grey[(ROWS - 1 - row) * COLUMNS + column] =
                ((loud + FLOOR_DB) / RANGE_DB * 255.0) as u8;
        }
    }
    Ok(Some(Picture {
        grey,
        top: rate / 2,
        loudness: Loudness {
            all: (meter.loudness_global().unwrap_or_default() as f32).max(SILENT),
            peak: (0..channels as u32)
                .filter_map(|channel| meter.sample_peak(channel).ok())
                .fold(0.0, f64::max) as f32,
        },
    }))
}

impl Picture {
    /// Where the sound stops dead, in Hz; none where it fades out by itself, as music does.
    pub fn cliff(&self) -> Option<u32> {
        let loud: Vec<i32> = (0..ROWS)
            .map(|row| {
                let from = (ROWS - 1 - row) * COLUMNS;
                let mut across = self.grey[from..from + COLUMNS].to_vec();
                let at = (COLUMNS as f32 * SHARE) as usize;
                i32::from(*across.select_nth_unstable(at).1)
            })
            .collect();
        let step = self.top as f32 / ROWS as f32;
        let reach = ((REACH_HZ / step).round() as usize).max(2);
        (LOWEST_ROW..ROWS - reach)
            .rev()
            .filter(|&row| row as f32 * step <= HIGHEST_CLIFF_HZ)
            .find(|&row| {
                let rest = loud[row + reach..]
                    .iter()
                    .copied()
                    .max()
                    .unwrap_or_default();
                loud[row] - rest > FALL && rest < SILENCE
            })
            // A little of the last pitch is seen above it: the middle is rounded down.
            .map(|row| (((row + 1) as f32 * step / STEP_HZ - 0.5).ceil() * STEP_HZ) as u32)
    }

    pub fn save(&self, path: &Path) -> io::Result<()> {
        let mut encoder = png::Encoder::new(
            BufWriter::new(File::create(path)?),
            COLUMNS as u32,
            ROWS as u32,
        );
        encoder.set_color(png::ColorType::Grayscale);
        encoder.set_depth(png::BitDepth::Eight);
        encoder
            .add_text_chunk(TOP.to_owned(), self.top.to_string())
            .and_then(|()| encoder.add_text_chunk(LOUD.to_owned(), self.loudness.all.to_string()))
            .and_then(|()| encoder.add_text_chunk(PEAK.to_owned(), self.loudness.peak.to_string()))
            .and_then(|()| encoder.write_header())
            .and_then(|mut writer| {
                writer.write_image_data(&self.grey)?;
                writer.finish()
            })
            .map_err(io::Error::other)
    }

    pub fn open(path: &Path) -> io::Result<Self> {
        let decoder = png::Decoder::new(BufReader::new(File::open(path)?));
        let mut reader = decoder.read_info().map_err(io::Error::other)?;
        let mut grey = vec![0; COLUMNS * ROWS];
        if reader.output_buffer_size() != Some(grey.len()) {
            return Err(io::Error::other("not a picture of a song"));
        }
        reader.next_frame(&mut grey).map_err(io::Error::other)?;
        let texts = &reader.info().uncompressed_latin1_text;
        let number = |of: &str| {
            let text = texts.iter().find(|text| text.keyword == of);
            let number = text.and_then(|text| text.text.parse::<f32>().ok());
            number.ok_or_else(|| io::Error::other(format!("no {of} in it")))
        };
        Ok(Self {
            grey,
            top: number(TOP)? as u32,
            loudness: Loudness {
                all: number(LOUD)?,
                peak: number(PEAK)?,
            },
        })
    }
}

const TOP: &str = "top";
const LOUD: &str = "loudness";
const PEAK: &str = "peak";

#[cfg(test)]
mod tests {
    use super::*;
    use crate::reader::tests::wav;

    /// Every pitch up to `top` at once, for some seconds.
    fn noise(rate: u32, top: f64, seconds: u32) -> Vec<i32> {
        let mut phases: Vec<(f64, f64)> = Vec::new();
        let mut hertz = 40.0;
        while hertz < top {
            phases.push((hertz * hertz * 0.37, hertz / f64::from(rate)));
            hertz += 90.0;
        }
        (0..rate * seconds)
            .map(|i| {
                let turn = std::f64::consts::TAU;
                let all: f64 = phases
                    .iter()
                    .map(|(start, by)| ((start + by * f64::from(i)) * turn).sin())
                    .sum();
                (all / phases.len().max(1) as f64 * 4_000_000.0) as i32
            })
            .collect()
    }

    fn picture(name: &str, rate: u32, top: f64) -> Picture {
        let path = wav(name, rate, 1, &noise(rate, top, 2));
        let picture = look(&path, || false).unwrap().unwrap();
        std::fs::remove_file(path).unwrap();
        picture
    }

    #[test]
    fn a_song_that_stops_at_16_khz_is_known() {
        assert_eq!(picture("cut", 44_100, 16_000.0).cliff(), Some(16_000));
        assert_eq!(picture("cut-high", 96_000, 16_000.0).cliff(), Some(16_000));
        assert_eq!(picture("whole", 44_100, 22_000.0).cliff(), None);
    }

    #[test]
    fn a_picture_is_kept_as_it_is() {
        let picture = picture("kept", 44_100, 9_000.0);
        let path = std::env::temp_dir().join(format!("avalon-look-{}.png", std::process::id()));
        picture.save(&path).unwrap();
        assert_eq!(Picture::open(&path).unwrap(), picture);
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn songs_are_brought_to_the_same_loudness() {
        // A full tone of 1 kHz on both sides is 0 LUFS.
        let tone: Vec<i32> = (0..44_100 * 3)
            .flat_map(|i| {
                let turn = std::f64::consts::TAU * 1000.0 / 44_100.0;
                [((f64::from(i) * turn).sin() * 0.5 * 8_388_607.0) as i32; 2]
            })
            .collect();
        let path = wav("loud", 44_100, 2, &tone);
        let Loudness { all, peak } = look(&path, || false).unwrap().unwrap().loudness;
        assert!((all + 6.0).abs() < 0.2, "{all}");
        assert!((peak - 0.5).abs() < 0.01, "{peak}");
        let gain = Loudness { all, peak }.gain();
        assert!((20.0 * gain.log10() + 8.0).abs() < 0.2, "{gain}");
        // It would be cut off if it were raised all the way.
        let quiet = Loudness {
            all: -30.0,
            peak: 0.5,
        };
        assert_eq!(quiet.gain(), 2.0);
        assert_eq!(
            Loudness {
                all: SILENT,
                peak: 0.0
            }
            .gain(),
            1.0
        );
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn it_stops_when_it_is_told_to() {
        let path = wav("stop", 44_100, 1, &noise(44_100, 1_000.0, 1));
        assert_eq!(look(&path, || true).unwrap(), None);
        std::fs::remove_file(path).unwrap();
    }
}
