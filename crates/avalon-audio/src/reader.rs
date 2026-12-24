//! A song's samples, from any file avalon plays: MP3, FLAC, ALAC, AAC, Vorbis,
//! Opus, WAV and AIFF. What the encoder put before and after the song is cut
//! off, so one goes on into the next without a gap.

use std::{fs::File, io::ErrorKind, path::Path, sync::LazyLock};

use symphonia::core::{
    codecs::{
        audio::{
            AudioCodecParameters, AudioDecoder, AudioDecoderOptions,
            well_known::{CODEC_ID_ALAC, CODEC_ID_OPUS},
        },
        registry::CodecRegistry,
    },
    common::Tier,
    errors::Error,
    formats::{FormatOptions, FormatReader, SeekMode, SeekTo, TrackType, probe::Hint},
    io::{MediaSourceStream, MediaSourceStreamOptions},
    meta::MetadataOptions,
    units::{Time, Timestamp},
};
use symphonia_opus::OpusDecoder;

/// Read ahead from the disk at once.
const BUFFER_BYTES: usize = 256 * 1024;
/// Packets in a row that cannot be understood before the file is given up.
const MOST_BROKEN: u32 = 100;

static CODECS: LazyLock<CodecRegistry> = LazyLock::new(|| {
    let mut codecs = CodecRegistry::new();
    symphonia::default::register_enabled_codecs(&mut codecs);
    codecs.register_audio_decoder_at_tier::<OpusDecoder>(Tier::Fallback);
    codecs
});

pub struct Reader {
    format: Box<dyn FormatReader>,
    decoder: Box<dyn AudioDecoder>,
    track: u32,
    rate: u32,
    channels: usize,
    bits: Option<u32>,
    /// How many there are of each channel, if the file says.
    frames: Option<u64>,
    /// Frames before the song itself, which its decoder needs first.
    lead: u64,
    /// The song is over here, whatever more its last packet holds.
    end: Option<u64>,
    /// Which frame comes next.
    at: u64,
    /// Frames still to be left out after a jump, which lands before the place.
    skip: u64,
    samples: Vec<f32>,
    /// Those given last.
    given: Vec<f32>,
}

impl Reader {
    /// Says in words what is wrong with it.
    pub fn open(path: &Path) -> Result<Self, String> {
        let file = File::open(path).map_err(|cause| cause.to_string())?;
        let mut hint = Hint::new();
        if let Some(kind) = path.extension().and_then(|kind| kind.to_str()) {
            hint.with_extension(kind);
        }
        let options = MediaSourceStreamOptions {
            buffer_len: BUFFER_BYTES,
        };
        let stream = MediaSourceStream::new(Box::new(file), options);
        let format = symphonia::default::get_probe()
            .probe(
                &hint,
                stream,
                FormatOptions::default(),
                MetadataOptions::default(),
            )
            .map_err(|cause| cause.to_string())?;
        let track = format
            .default_track(TrackType::Audio)
            .ok_or("no sound in it")?;
        let params = track
            .codec_params
            .as_ref()
            .and_then(|params| params.audio())
            .ok_or("no sound in it")?;
        let decoder = CODECS
            .make_audio_decoder(params, &AudioDecoderOptions::default())
            .map_err(|cause| cause.to_string())?;
        let (track, frames) = (track.id, track.num_frames);
        let mut reader = Self {
            rate: params.sample_rate.unwrap_or_default(),
            channels: params.channels.as_ref().map_or(0, |them| them.count()),
            bits: bits_of(params),
            lead: lead_of(params),
            end: None,
            at: 0,
            format,
            decoder,
            track,
            frames,
            skip: 0,
            samples: Vec::new(),
            given: Vec::new(),
        };
        reader.skip = reader.lead;
        reader.frames = reader.frames.map(|all| all.saturating_sub(reader.lead));
        if reader.lead > 0 {
            reader.end = reader.frames;
        }
        // Some files say it only with their first sound.
        reader.fill()?;
        if reader.rate == 0 || reader.channels == 0 {
            return Err("no sound in it".to_owned());
        }
        Ok(reader)
    }

    pub fn rate(&self) -> u32 {
        self.rate
    }

    pub fn channels(&self) -> usize {
        self.channels
    }

    /// Of a file without loss.
    pub fn bits(&self) -> Option<u32> {
        self.bits
    }

    pub fn frames(&self) -> Option<u64> {
        self.frames
    }

    /// The next samples, channel after channel for each moment; none at the end.
    /// A whole number of up to 24 bits is in them exactly.
    pub fn read(&mut self) -> Result<Option<&[f32]>, String> {
        if self.samples.is_empty() {
            self.fill()?;
        }
        self.given.clear();
        std::mem::swap(&mut self.given, &mut self.samples);
        Ok((!self.given.is_empty()).then_some(&self.given))
    }

    /// The next sound is that of this moment.
    pub fn seek(&mut self, seconds: f64) -> Result<(), String> {
        let time = Time::try_from_secs_f64(seconds.max(0.0)).unwrap_or(Time::ZERO);
        let to = SeekTo::Time {
            time,
            track_id: Some(self.track),
        };
        let landed = self
            .format
            .seek(SeekMode::Accurate, to)
            .map_err(|cause| cause.to_string())?;
        self.decoder.reset();
        self.samples.clear();
        self.skip = self.frames_between(landed.actual_ts, landed.required_ts) + self.lead;
        self.at = (seconds.max(0.0) * f64::from(self.rate)).round() as u64;
        Ok(())
    }

    fn frames_between(&self, from: Timestamp, to: Timestamp) -> u64 {
        let track = self.format.tracks().iter().find(|one| one.id == self.track);
        let (Some(between), Some(base)) = (
            to.duration_from(from),
            track.and_then(|track| track.time_base),
        ) else {
            return 0;
        };
        let seconds = base.calc_duration_saturating(between).as_secs_f64();
        (seconds * f64::from(self.rate)).round() as u64
    }

    /// Decodes until there is some sound, or the song is over.
    fn fill(&mut self) -> Result<(), String> {
        let mut broken = 0;
        while self.samples.is_empty() {
            let packet = match self.format.next_packet() {
                Ok(Some(packet)) => packet,
                Ok(None) => return Ok(()),
                // Cut short, as a download that was stopped: it ends there.
                Err(Error::IoError(cause)) if cause.kind() == ErrorKind::UnexpectedEof => {
                    return Ok(());
                }
                Err(cause) => return Err(cause.to_string()),
            };
            if packet.track_id != self.track {
                continue;
            }
            let sound = match self.decoder.decode(&packet) {
                Ok(sound) => sound,
                Err(Error::DecodeError(cause)) => {
                    broken += 1;
                    if broken > MOST_BROKEN {
                        return Err(cause.to_string());
                    }
                    continue;
                }
                Err(cause) => return Err(cause.to_string()),
            };
            self.rate = sound.spec().rate();
            self.channels = sound.spec().channels().count();
            sound.copy_to_vec_interleaved(&mut self.samples);
            if self.skip > 0 {
                let there = self.samples.len() / self.channels.max(1);
                let away = self.skip.min(there as u64);
                self.samples.drain(..away as usize * self.channels);
                self.skip -= away;
            }
            if let Some(end) = self.end {
                let left = end.saturating_sub(self.at) as usize;
                self.samples.truncate(left * self.channels);
                if left == 0 {
                    return Ok(());
                }
            }
            self.at += (self.samples.len() / self.channels.max(1)) as u64;
        }
        Ok(())
    }
}

fn bits_of(params: &AudioCodecParameters) -> Option<u32> {
    let own = params.extra_data.as_deref();
    match params.codec {
        // In its own description, after the length of a frame and the version.
        CODEC_ID_ALAC => own.and_then(|them| them.get(5)).map(|&bits| bits.into()),
        _ => params.bits_per_sample,
    }
}

fn lead_of(params: &AudioCodecParameters) -> u64 {
    let own = params.extra_data.as_deref().unwrap_or_default();
    match (params.codec, own) {
        // RFC 7845, 5.1: the pre-skip.
        (CODEC_ID_OPUS, own) if own.starts_with(b"OpusHead") && own.len() >= 19 => {
            u64::from(u16::from_le_bytes([own[10], own[11]]))
        }
        _ => 0,
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A WAV of 24 bits as an encoder writes it.
    pub(crate) fn wav(name: &str, rate: u32, channels: u16, samples: &[i32]) -> std::path::PathBuf {
        let block = channels * 3;
        let data = samples.len() as u32 * 3;
        let mut file = Vec::new();
        file.extend(b"RIFF");
        file.extend((36 + data).to_le_bytes());
        file.extend(b"WAVEfmt ");
        file.extend(16_u32.to_le_bytes());
        file.extend(1_u16.to_le_bytes());
        file.extend(channels.to_le_bytes());
        file.extend(rate.to_le_bytes());
        file.extend((rate * u32::from(block)).to_le_bytes());
        file.extend(block.to_le_bytes());
        file.extend(24_u16.to_le_bytes());
        file.extend(b"data");
        file.extend(data.to_le_bytes());
        for sample in samples {
            file.extend(&sample.to_le_bytes()[..3]);
        }
        let path = std::env::temp_dir().join(format!("avalon-{name}-{}.wav", std::process::id()));
        std::fs::write(&path, file).unwrap();
        path
    }

    fn all(reader: &mut Reader) -> Vec<f32> {
        let mut samples = Vec::new();
        while let Some(some) = reader.read().unwrap() {
            samples.extend_from_slice(some);
        }
        samples
    }

    #[test]
    fn every_bit_comes_through_and_a_jump_lands_on_its_sample() {
        let frames = 96_000;
        let samples: Vec<i32> = (0..frames * 2)
            .map(|i| (i * 7919 % 16_777_216) - 8_388_608)
            .collect();
        let path = wav("reader", 96_000, 2, &samples);
        let mut reader = Reader::open(&path).unwrap();
        assert_eq!((reader.rate(), reader.channels()), (96_000, 2));
        assert_eq!(reader.bits(), Some(24));
        assert_eq!(reader.frames(), Some(frames as u64));
        let back: Vec<i32> = all(&mut reader)
            .iter()
            .map(|sample| (sample * 8_388_608.0) as i32)
            .collect();
        assert_eq!(back, samples);

        reader.seek(0.5).unwrap();
        let rest = all(&mut reader);
        assert_eq!(rest.len(), frames as usize);
        assert_eq!((rest[0] * 8_388_608.0) as i32, samples[frames as usize]);
        std::fs::remove_file(path).unwrap();
    }
}
