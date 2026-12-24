//! Between the one who reads songs and the output that plays them: a store of
//! samples, and what is to be done with them on their way out. The output's
//! side never waits for anything, so nothing the rest of avalon does is heard.

use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering},
    },
    time::Duration,
};

use rtrb::{Consumer, Producer, RingBuffer};

use crate::{
    equalizer::{BANDS, Equalizer, Gains, headroom},
    meters::Tap,
};

/// Left and right.
pub const SIDES: usize = 2;
/// So much is read ahead.
const STORE_SECONDS: usize = 2;
/// One begins, and one that ran dry goes on, with at least so much there.
const BEGIN_SECONDS: f32 = 0.1;
/// In and out at a pause or a jump: too short to be noticed, long enough not to click.
const FADE_SECONDS: f32 = 0.008;
/// From silence to full while the volume is moved.
const VOLUME_SECONDS: f32 = 0.05;

pub struct Link {
    pub rate: u32,
    /// Frames that have gone out of the store, heard or thrown away.
    taken: AtomicU64,
    /// All before this one is thrown away: a jump, or another song.
    skip_to: AtomicU64,
    /// What comes after a jump or a stall is faded in; not the beginning of a song.
    soft: AtomicBool,
    /// Nothing more goes in for now: what there is, is all.
    whole: AtomicBool,
    /// Heard; if not, it fades out and stays silent.
    open: AtomicBool,
    silent: AtomicBool,
    volume: AtomicU32,
    /// The equalizer's bands, and what is taken off all of it to make room for them.
    gains: [AtomicU32; BANDS],
    room: AtomicU32,
    /// From the store to the ear, in microseconds.
    delay: AtomicU32,
    /// The output is gone, or has changed under it.
    lost: AtomicBool,
}

pub struct Feeder {
    samples: Consumer<f32>,
    link: Arc<Link>,
    taken: u64,
    /// How far in it is, 0 to 1.
    fade: f32,
    volume: Slide,
    room: Slide,
    equalizer: Equalizer,
    tap: Arc<Tap>,
    shown: Producer<f32>,
    /// Nothing was there the last time.
    stalled: bool,
}

/// What it is to do with every song.
#[derive(Clone, Copy, Debug)]
pub struct Sound {
    pub volume: f32,
    pub gains: Gains,
}

impl Default for Sound {
    fn default() -> Self {
        Self {
            volume: 1.0,
            gains: [0.0; BANDS],
        }
    }
}

pub fn link(rate: u32, sound: &Sound, tap: Arc<Tap>) -> (Arc<Link>, Producer<f32>, Feeder) {
    let (to, samples) = RingBuffer::new(rate as usize * STORE_SECONDS * SIDES);
    let link = Arc::new(Link {
        rate,
        taken: AtomicU64::new(0),
        skip_to: AtomicU64::new(0),
        soft: AtomicBool::new(true),
        whole: AtomicBool::new(false),
        open: AtomicBool::new(true),
        silent: AtomicBool::new(false),
        volume: AtomicU32::default(),
        gains: Default::default(),
        room: AtomicU32::default(),
        delay: AtomicU32::new(0),
        lost: AtomicBool::new(false),
    });
    link.set_sound(sound);
    let feeder = Feeder {
        samples,
        link: link.clone(),
        taken: 0,
        fade: 0.0,
        volume: Slide::new(rate, sound.volume),
        room: Slide::new(rate, room_for(&sound.gains)),
        equalizer: Equalizer::new(rate, &sound.gains),
        shown: tap.begin(rate),
        tap,
        stalled: true,
    };
    (link, to, feeder)
}

fn room_for(gains: &Gains) -> f32 {
    10_f32.powf(-headroom(gains) / 20.0)
}

impl Link {
    pub fn taken(&self) -> u64 {
        self.taken.load(Ordering::Acquire)
    }

    /// Frames between the store and the ear.
    pub fn delay(&self) -> u64 {
        u64::from(self.delay.load(Ordering::Relaxed)) * u64::from(self.rate) / 1_000_000
    }

    pub fn delay_time(&self) -> Duration {
        Duration::from_micros(self.delay.load(Ordering::Relaxed).into())
    }

    pub fn skip_to(&self, frame: u64, soft: bool) {
        self.soft.store(soft, Ordering::Relaxed);
        self.skip_to.store(frame, Ordering::Release);
    }

    pub fn set_whole(&self, whole: bool) {
        self.whole.store(whole, Ordering::Release);
    }

    pub fn set_open(&self, open: bool) {
        self.silent.store(false, Ordering::Relaxed);
        self.open.store(open, Ordering::Release);
    }

    pub fn is_silent(&self) -> bool {
        self.silent.load(Ordering::Acquire)
    }

    pub fn set_sound(&self, sound: &Sound) {
        let set = |to: &AtomicU32, value: f32| to.store(value.to_bits(), Ordering::Relaxed);
        set(&self.volume, sound.volume);
        set(&self.room, room_for(&sound.gains));
        for (to, gain) in self.gains.iter().zip(sound.gains) {
            set(to, gain);
        }
    }

    pub fn is_lost(&self) -> bool {
        self.lost.load(Ordering::Relaxed)
    }
}

impl Feeder {
    /// For the output to say that it is gone.
    pub fn loss(&self) -> impl Fn() + Send + Sync + 'static {
        let link = self.link.clone();
        move || link.lost.store(true, Ordering::Relaxed)
    }

    pub fn set_delay(&self, delay: Duration) {
        let micros = delay.as_micros().min(1_000_000) as u32;
        self.link.delay.store(micros, Ordering::Relaxed);
    }

    /// The next frames, left and right in turn; silence where there are none.
    pub fn fill(&mut self, mut out: &mut [f32]) {
        let open = self.link.open.load(Ordering::Acquire);
        while !out.is_empty() {
            let skip_to = self.link.skip_to.load(Ordering::Acquire);
            let there = (self.samples.slots() / SIDES) as u64;
            let skipped = skip_to.saturating_sub(self.taken);
            if skipped > 0 && (self.fade == 0.0 || self.stalled) {
                let away = skipped.min(there);
                if let Ok(gone) = self.samples.read_chunk(away as usize * SIDES) {
                    gone.commit_all();
                }
                self.taken += away;
                self.stalled = true;
                if away == 0 {
                    break;
                }
                continue;
            }
            if (!open && self.fade == 0.0) || there == 0 {
                break;
            }
            if self.stalled {
                let enough = there as f32 >= BEGIN_SECONDS * self.link.rate as f32;
                if !enough && !self.link.whole.load(Ordering::Acquire) {
                    break;
                }
                self.stalled = false;
                let soft = !open || self.link.soft.load(Ordering::Relaxed);
                self.fade = if soft { 0.0 } else { 1.0 };
            }
            let goal = if open && skipped == 0 { 1.0 } else { 0.0 };
            let mut frames = (out.len() / SIDES).min(there as usize);
            if skipped > 0 {
                frames = frames.min(skipped as usize);
            }
            let step = 1.0 / (FADE_SECONDS * self.link.rate as f32);
            if self.fade != goal {
                // To where it is all in, or all out, and then on as it is.
                frames = frames.min(((goal - self.fade).abs() / step).ceil().max(1.0) as usize);
            }
            let (now, rest) = out.split_at_mut(frames * SIDES);
            if self.samples.pop_entire_slice(now).is_err() {
                now.fill(0.0);
            }
            self.taken += frames as u64;
            if self.fade != goal {
                for frame in now.as_chunks_mut::<SIDES>().0 {
                    let by = (goal - self.fade).clamp(-step, step);
                    self.fade += by;
                    frame.iter_mut().for_each(|sample| *sample *= self.fade);
                }
            }
            self.turn(now);
            out = rest;
        }
        if !out.is_empty() {
            out.fill(0.0);
            // What was cut off in the middle comes back softly.
            self.stalled |= open;
        }
        self.link.taken.store(self.taken, Ordering::Release);
        if !open && self.fade == 0.0 {
            self.link.silent.store(true, Ordering::Release);
        }
    }

    /// With the equalizer flat and at full volume the samples stay exactly as they are.
    fn turn(&mut self, samples: &mut [f32]) {
        let get = |from: &AtomicU32| f32::from_bits(from.load(Ordering::Relaxed));
        self.room.over(samples, get(&self.link.room));
        self.equalizer.set(&self.link.gains.each_ref().map(get));
        self.equalizer.change(samples);
        // The instruments show the song, however quietly it is played.
        if self.tap.is_watched() {
            let _ = self.shown.push_partial_slice(samples);
        }
        self.volume.over(samples, get(&self.link.volume));
    }
}

/// Something all of it is multiplied with, which never jumps.
struct Slide {
    at: f32,
    step: f32,
}

impl Slide {
    fn new(rate: u32, at: f32) -> Self {
        let step = 1.0 / (VOLUME_SECONDS * rate as f32);
        Self { at, step }
    }

    fn over(&mut self, samples: &mut [f32], goal: f32) {
        if self.at == 1.0 && goal == 1.0 {
            return;
        }
        for frame in samples.as_chunks_mut::<SIDES>().0 {
            self.at += (goal - self.at).clamp(-self.step, self.step);
            frame.iter_mut().for_each(|sample| *sample *= self.at);
        }
    }
}
