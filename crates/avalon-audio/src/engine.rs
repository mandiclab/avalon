//! Plays songs: one after another without a gap, on its own thread. It is told
//! what to do and says what became of it; which song comes next is not its
//! business but to be told in time.

use std::{
    collections::{HashMap, VecDeque},
    path::{Path, PathBuf},
    sync::{
        Arc,
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
    },
    thread,
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};

use crate::{
    equalizer::{Gains, MOST_DB},
    feed::Feed,
    link::{Link, Sound, link},
    meters::{self, Reading, Tap, Watching},
    output::{About, Kind, Open, Output, Want},
    reader::Reader,
};

/// Between two looks at how far it is.
const LOOK: Duration = Duration::from_millis(40);
/// After the last sample has gone out, until it has surely been heard.
const LAST_OF_IT: Duration = Duration::from_millis(120);
/// Longer than it takes to fade out.
const FADES: Duration = Duration::from_millis(80);
/// So far from where it was said to be, in seconds, it is said again.
const OFF: f64 = 0.15;
/// An output that is gone is asked for again this often, and so many times.
const AGAIN: Duration = Duration::from_millis(400);
const TIMES: u32 = 10;
/// Songs are to be equally loud, and how loud this one is is not known yet: most are too loud.
const UNKNOWN_GAIN: f32 = 0.6;
/// From what was guessed to what is known, in seconds.
const GAIN_SECONDS: f32 = 1.0;

/// `key` names one playing of a song: the same song again is another one.
#[derive(Debug, Deserialize)]
#[serde(tag = "action", rename_all = "lowercase")]
pub enum Order {
    Play {
        song: Cue,
        at: f64,
    },
    /// What comes after the one on now, instead of whatever was to come.
    Next {
        song: Option<Cue>,
    },
    /// The output is let go of.
    Pause,
    Resume,
    Seek {
        at: f64,
    },
    /// 0 to 1, as it is multiplied with.
    Volume {
        level: f32,
    },
    /// In dB, each up to 12 up or down.
    Equalizer {
        gains: Gains,
    },
    Want {
        want: Want,
    },
    /// What a song is multiplied with to be as loud as the others.
    Loudness {
        file: PathBuf,
        gain: f32,
    },
    /// Forgets the song.
    Stop,
}

#[derive(Debug, Deserialize)]
pub struct Cue {
    pub key: u64,
    pub file: PathBuf,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "what", rename_all = "lowercase")]
pub enum Told {
    /// Whenever something about it changes that time alone does not.
    On {
        key: u64,
        position: f64,
        duration: Option<f64>,
        playing: bool,
        /// None while it is paused.
        output: Option<About>,
    },
    /// It cannot be read.
    Failed { key: u64, cause: String },
    /// There is nothing to play on: it waits where it is.
    Silent { key: u64, cause: String },
    /// It was heard to its end, and nothing was to come after it.
    Ended { key: u64 },
}

pub struct Engine {
    orders: Sender<Order>,
    tap: Arc<Tap>,
}

impl Engine {
    pub fn new(open: Open, tell: impl FnMut(Told) + Send + 'static) -> Self {
        let (orders, from) = mpsc::channel();
        let tap = Arc::<Tap>::default();
        let shown = tap.clone();
        thread::Builder::new()
            .name("songs".to_owned())
            .spawn(move || {
                // Made here: some systems' outputs stay on the thread that opened them.
                let player = Player {
                    open,
                    tell: Box::new(tell),
                    want: Want::default(),
                    sound: Sound::default(),
                    gains: HashMap::new(),
                    tap: shown,
                    on: None,
                    at: 0.0,
                    next: None,
                    playing: None,
                    told: None,
                };
                player.run(&from);
            })
            .expect("a thread can be begun");
        Self { orders, tap }
    }

    /// What the instruments show, so many times a second, for as long as it is held.
    pub fn watch(&self, times: u32, tell: impl FnMut(Reading) + Send + 'static) -> Watching {
        meters::watch(self.tap.clone(), times, tell)
    }

    pub fn order(&self, order: Order) {
        // It is there for as long as this is.
        let _ = self.orders.send(order);
    }
}

#[derive(Debug)]
struct Song {
    key: u64,
    file: PathBuf,
    kind: Kind,
    duration: Option<f64>,
}

struct Track {
    song: Arc<Song>,
    reader: Reader,
    /// What it is multiplied with now; none: it has not begun.
    gain: Option<f32>,
    louder: Vec<f32>,
}

impl Track {
    /// The next of its samples, as loud as they are to be.
    fn read(&mut self, goal: f32) -> Option<&[f32]> {
        let channels = self.reader.channels();
        let samples = self.reader.read().ok()??;
        let gain = self.gain.get_or_insert(goal);
        if *gain == 1.0 && goal == 1.0 {
            return Some(samples);
        }
        let step = 1.0 / (GAIN_SECONDS * self.song.kind.rate as f32);
        self.louder.clear();
        for frame in samples.chunks_exact(channels) {
            *gain += (goal - *gain).clamp(-step, step);
            self.louder
                .extend(frame.iter().map(|sample| sample * *gain));
        }
        Some(&self.louder)
    }
}

impl Track {
    fn open(key: u64, file: &Path, at: f64) -> Result<Self, String> {
        let mut reader = Reader::open(file)?;
        if at > 0.0 {
            reader.seek(at)?;
        }
        let rate = reader.rate();
        let song = Song {
            key,
            file: file.to_owned(),
            kind: Kind {
                rate,
                bits: reader.bits(),
            },
            duration: reader
                .frames()
                .map(|frames| frames as f64 / f64::from(rate)),
        };
        Ok(Self {
            song: Arc::new(song),
            reader,
            gain: None,
            louder: Vec::new(),
        })
    }
}

/// From this frame of the output on it is this song, that far into it.
struct Mark {
    from: u64,
    at: f64,
    song: Arc<Song>,
}

struct Playing {
    output: Output,
    /// The song it was opened for.
    kind: Kind,
    /// It was to be direct.
    direct: bool,
    link: Arc<Link>,
    feed: Feed,
    /// The first one is heard now.
    marks: VecDeque<Mark>,
    /// None: all of it is in the store.
    reading: Option<Track>,
    /// Since when all of it has gone out.
    gone: Option<Instant>,
    /// It fades out, and then it rests.
    pausing: bool,
}

struct Player {
    open: Open,
    tell: Box<dyn FnMut(Told) + Send>,
    want: Want,
    sound: Sound,
    /// Of the songs whose loudness is known.
    gains: HashMap<PathBuf, f32>,
    tap: Arc<Tap>,
    /// The song on now; while it rests, `at` says where.
    on: Option<Arc<Song>>,
    at: f64,
    next: Option<Track>,
    playing: Option<Playing>,
    /// Where it was said to be, and when.
    told: Option<(Instant, f64)>,
}

impl Player {
    fn run(mut self, orders: &Receiver<Order>) {
        loop {
            let order = if let Some(playing) = &self.playing {
                let wait = if playing.has_room() {
                    Duration::ZERO
                } else {
                    LOOK
                };
                match orders.recv_timeout(wait) {
                    Ok(order) => Some(order),
                    Err(RecvTimeoutError::Timeout) => None,
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            } else {
                match orders.recv() {
                    Ok(order) => Some(order),
                    Err(_) => return,
                }
            };
            if let Some(order) = order {
                self.follow(order);
            }
            self.go_on();
        }
    }

    fn follow(&mut self, order: Order) {
        match order {
            Order::Play {
                song: Cue { key, file },
                at,
            } => {
                self.next = None;
                match Track::open(key, &file, at) {
                    Ok(track) => self.start(track, at),
                    Err(cause) => {
                        self.rest();
                        self.on = None;
                        (self.tell)(Told::Failed { key, cause });
                    }
                }
            }
            Order::Next { song } => self.set_next(song),
            Order::Pause => {
                if let Some(playing) = self.playing.as_ref().filter(|playing| !playing.pausing) {
                    playing.link.set_open(false);
                    self.at = self.position();
                    if let Some(playing) = &mut self.playing {
                        playing.pausing = true;
                    }
                    self.say();
                }
            }
            Order::Resume => {
                if self.playing.as_ref().is_none_or(|playing| playing.pausing) {
                    self.play_here();
                }
            }
            Order::Seek { at } => {
                self.at = at.max(0.0);
                if self
                    .playing
                    .as_ref()
                    .is_some_and(|playing| !playing.pausing)
                {
                    self.play_here();
                } else {
                    self.rest_at();
                    self.say();
                }
            }
            Order::Volume { level } => {
                self.sound.volume = level.clamp(0.0, 1.0);
                self.set_sound();
            }
            Order::Equalizer { gains } => {
                self.sound.gains = gains.map(|gain| gain.clamp(-MOST_DB, MOST_DB));
                self.set_sound();
            }
            Order::Loudness { file, gain } => {
                self.gains.insert(file, gain);
            }
            Order::Want { want } => {
                let (before, reads_on) = (self.want, self.playing.is_some() && !self.is_pausing());
                self.want = want;
                if reads_on && want.direct != before.direct {
                    self.reopen();
                } else if reads_on && want.level != before.level {
                    self.at = self.position();
                    self.play_here();
                }
            }
            Order::Stop => {
                self.put_down();
                self.on = None;
                self.next = None;
            }
        }
    }

    fn set_sound(&self) {
        if let Some(playing) = &self.playing {
            playing.link.set_sound(&self.sound);
        }
    }

    /// The song on now, where it is.
    fn position(&self) -> f64 {
        let Some(Playing {
            link,
            marks,
            pausing: false,
            ..
        }) = &self.playing
        else {
            return self.at;
        };
        let Some(mark) = marks.front() else {
            return self.at;
        };
        let heard = link.taken().saturating_sub(link.delay());
        let at = mark.at + heard.saturating_sub(mark.from) as f64 / f64::from(link.rate);
        mark.song.duration.map_or(at, |most| at.min(most))
    }

    fn say(&mut self) {
        let Some(song) = &self.on else { return };
        let (key, duration) = (song.key, song.duration);
        let position = self.position();
        let playing = self.playing.as_ref().filter(|playing| !playing.pausing);
        self.told = playing.map(|_| (Instant::now(), position));
        let output = playing.map(|playing| playing.output.about.clone());
        (self.tell)(Told::On {
            key,
            position,
            duration,
            playing: output.is_some(),
            output,
        });
    }

    /// Where it rests, no more is played.
    fn rest_at(&mut self) {
        if self.playing.take_if(|playing| playing.pausing).is_some() {
            self.next_from_the_start();
        }
    }

    fn rest(&mut self) {
        self.at = self.position();
        self.playing = None;
        self.next_from_the_start();
    }

    /// The song on now from `at`, read anew.
    fn play_here(&mut self) {
        let Some(song) = self.on.clone() else { return };
        let end = song.duration.unwrap_or(f64::MAX);
        let at = self.at.min(end);
        self.keep_next();
        match Track::open(song.key, &song.file, at) {
            Ok(track) => self.start(track, at),
            Err(cause) => {
                self.rest();
                (self.tell)(Told::Failed {
                    key: song.key,
                    cause,
                });
            }
        }
    }

    /// One that is being read already though it is not heard yet waits its turn again.
    fn keep_next(&mut self) {
        let Some(playing) = &mut self.playing else {
            return;
        };
        let ahead = playing.marks.len() > 1;
        if let Some(track) = playing.reading.take_if(|_| ahead) {
            self.next = Some(track);
            self.next_from_the_start();
        }
    }

    fn next_from_the_start(&mut self) {
        if let Some(next) = self.next.take() {
            self.next = Track::open(next.song.key, &next.song.file, 0.0).ok();
        }
    }

    fn set_next(&mut self, next: Option<Cue>) {
        let key = next.as_ref().map(|cue| cue.key);
        let ahead = self
            .playing
            .as_ref()
            .and_then(|playing| playing.marks.get(1));
        let coming = ahead.map(|mark| mark.song.key);
        if coming.is_some() && coming == key {
            return;
        }
        // What cannot be read is found out when it is its turn.
        self.next = next.and_then(|cue| Track::open(cue.key, &cue.file, 0.0).ok());
        let Some(playing) = &mut self.playing else {
            return;
        };
        // The end of this one is in the store already, with another after it or with none.
        if coming.is_some() || (playing.reading.is_none() && self.next.is_some()) {
            playing.reading = None;
            self.at = self.position();
            if let Some(song) = self.on.clone().filter(|_| !self.is_pausing()) {
                let next = self.next.take();
                if let Ok(track) = Track::open(song.key, &song.file, self.at) {
                    self.start(track, self.at);
                }
                self.next = next;
            }
        }
    }

    fn is_pausing(&self) -> bool {
        self.playing.as_ref().is_some_and(|playing| playing.pausing)
    }

    /// Plays it now, instead of whatever is on.
    fn start(&mut self, track: Track, at: f64) {
        let song = track.song.clone();
        self.on = Some(song.clone());
        self.at = at;
        // One of the same rate goes on on the same output.
        let fits = |playing: &Playing| playing.fits(&song) && !playing.link.is_lost();
        if !self.playing.as_ref().is_some_and(fits) {
            // The old one is let go of first: a direct one is nobody else's until then.
            self.put_down();
            match self.begin(&song) {
                Ok(playing) => self.playing = Some(playing),
                Err(cause) => {
                    self.say();
                    return (self.tell)(Told::Silent {
                        key: song.key,
                        cause,
                    });
                }
            }
        }
        let playing = self.playing.as_mut().expect("there is one by now");
        playing.feed.forget();
        let from = playing.feed.here();
        playing.link.set_whole(false);
        playing.link.skip_to(from, at > 0.0);
        playing.link.set_open(true);
        playing.marks = VecDeque::from([Mark { from, at, song }]);
        playing.reading = Some(track);
        playing.gone = None;
        playing.pausing = false;
        self.say();
    }

    fn begin(&mut self, song: &Song) -> Result<Playing, String> {
        let mut made = None;
        let (sound, tap) = (self.sound, &self.tap);
        let output = (self.open)(self.want, song.kind, &mut |rate| {
            let (link, to, feeder) = link(rate, &sound, tap.clone());
            made = Some((link, Feed::new(to, rate)));
            feeder
        })?;
        let (link, feed) = made.ok_or("the output asked for nothing")?;
        Ok(Playing {
            output,
            kind: song.kind,
            direct: self.want.direct,
            link,
            feed,
            marks: VecDeque::new(),
            reading: None,
            gone: None,
            pausing: false,
        })
    }

    /// On another output, or the same one in another way.
    fn reopen(&mut self) {
        self.at = self.position();
        self.keep_next();
        self.put_down();
        self.play_here();
    }

    /// Lets go of the output, but not in the middle of a sound.
    fn put_down(&mut self) {
        let Some(Playing { link, .. }) = &self.playing else {
            return;
        };
        link.set_open(false);
        let start = Instant::now();
        while !link.is_silent() && !link.is_lost() && start.elapsed() < FADES {
            thread::sleep(Duration::from_millis(4));
        }
        thread::sleep(link.delay_time());
        self.playing = None;
    }

    fn go_on(&mut self) {
        let Some(playing) = &mut self.playing else {
            return;
        };
        if playing.link.is_lost() {
            return self.after_loss();
        }
        if playing.pausing {
            if playing.link.is_silent() {
                self.keep_next();
                self.put_down();
            }
            return;
        }

        let heard = playing.link.taken().saturating_sub(playing.link.delay());
        if playing.marks.get(1).is_some_and(|mark| mark.from <= heard) {
            playing.marks.pop_front();
            self.on = playing.marks.front().map(|mark| mark.song.clone());
            return self.say();
        }
        self.read();

        let Some(playing) = &mut self.playing else {
            return;
        };
        if playing.reading.is_none() && playing.link.taken() >= playing.feed.here() {
            let gone = *playing.gone.get_or_insert_with(Instant::now);
            if gone.elapsed() > LAST_OF_IT {
                return self.over();
            }
        }
        let position = self.position();
        let off = self
            .told
            .is_none_or(|(when, at)| (at + when.elapsed().as_secs_f64() - position).abs() > OFF);
        // While it is only beginning, or ending, it stands still.
        let runs = self.playing.as_ref().is_some_and(|playing| {
            playing.gone.is_none() && playing.marks.front().is_some_and(|mark| mark.from < heard)
        });
        if off && runs {
            self.say();
        }
    }

    /// Reads a little further, if there is room.
    fn read(&mut self) {
        let Some(playing) = &mut self.playing else {
            return;
        };
        playing.feed.pump();
        if playing.feed.is_full() {
            return;
        }
        let Some(track) = &mut playing.reading else {
            return;
        };
        let (rate, channels) = (track.reader.rate(), track.reader.channels());
        let goal = if self.want.level {
            let known = self.gains.get(&track.song.file);
            known.copied().unwrap_or(UNKNOWN_GAIN)
        } else {
            1.0
        };
        // What cannot be read any further ends there.
        if let Some(samples) = track.read(goal)
            && playing.feed.push(samples, rate, channels).is_ok()
        {
            return;
        }
        playing.reading = None;
        let goes_on = self.next.take_if(|next| playing.fits(&next.song));
        if let Some(next) = goes_on {
            // At another rate than the output's the end of this one and the beginning of that one are turned together.
            let from = playing.feed.here();
            let song = next.song.clone();
            playing.marks.push_back(Mark {
                from,
                at: 0.0,
                song,
            });
            playing.reading = Some(next);
        } else {
            let _ = playing.feed.finish();
            playing.link.set_whole(true);
        }
    }

    fn over(&mut self) {
        if let Some(next) = self.next.take() {
            return self.start(next, 0.0);
        }
        self.playing = None;
        self.at = 0.0;
        if let Some(song) = self.on.take() {
            (self.tell)(Told::Ended { key: song.key });
        }
    }

    /// Unplugged, or another one was chosen: it goes on there.
    fn after_loss(&mut self) {
        self.at = self.position();
        self.keep_next();
        let paused = self.is_pausing();
        self.playing = None;
        let Some(song) = self.on.clone().filter(|_| !paused) else {
            return;
        };
        let mut cause = String::new();
        for _ in 0..TIMES {
            match self.begin(&song) {
                Ok(playing) => {
                    self.playing = Some(playing);
                    return self.play_here();
                }
                Err(why) => cause = why,
            }
            thread::sleep(AGAIN);
        }
        self.say();
        (self.tell)(Told::Silent {
            key: song.key,
            cause,
        });
    }
}

impl Playing {
    fn has_room(&self) -> bool {
        !self.pausing && self.reading.is_some() && !self.feed.is_full()
    }

    /// The output can play this one too, as it is.
    fn fits(&self, song: &Song) -> bool {
        // One that would not be direct at that rate may be at this one.
        !self.direct || self.kind.rate == song.kind.rate
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{
        Mutex,
        atomic::{AtomicBool, Ordering},
    };

    use super::*;
    use crate::{output::SIDES, reader::tests::wav};

    type Heard = Arc<Mutex<Vec<f32>>>;

    /// Stops the output's thread when the engine lets go of it.
    struct Stops(Arc<AtomicBool>);
    impl Drop for Stops {
        fn drop(&mut self) {
            self.0.store(true, Ordering::Relaxed);
        }
    }

    /// An output that writes down what it is given, `speed` times faster than it would be heard.
    fn tape(rate: u32, speed: u32) -> (Open, Heard) {
        let heard = Heard::default();
        let tape = heard.clone();
        let open: Open = Box::new(move |_, _, feeder| {
            let mut feeder = feeder(rate);
            let stop = Arc::new(AtomicBool::new(false));
            let (stopped, tape) = (stop.clone(), tape.clone());
            thread::spawn(move || {
                let start = Instant::now();
                let mut done = 0;
                while !stopped.load(Ordering::Relaxed) {
                    let due = start.elapsed().as_secs_f64() * f64::from(rate * speed);
                    while done < due as usize {
                        let mut some = [0.0; 480 * SIDES];
                        feeder.fill(&mut some);
                        tape.lock().unwrap().extend(some);
                        done += 480;
                    }
                    thread::sleep(Duration::from_millis(1));
                }
            });
            let about = About {
                rate,
                ..About::default()
            };
            Ok(Output::new(about, Stops(stop)))
        });
        (open, heard)
    }

    /// Every sample is another one, and none is silence.
    fn count(from: i32, frames: i32) -> Vec<i32> {
        (from..from + frames)
            .flat_map(|i| [i * 2 + 1, -(i * 2 + 1)])
            .collect()
    }

    fn whole(heard: &Heard) -> Vec<i32> {
        let heard = heard.lock().unwrap();
        let start = heard.iter().position(|sample| *sample != 0.0).unwrap_or(0);
        let end = heard
            .iter()
            .rposition(|sample| *sample != 0.0)
            .map_or(0, |at| at + 1);
        heard[start..end]
            .iter()
            .map(|sample| (sample * 8_388_608.0) as i32)
            .collect()
    }

    fn cue(key: u64, file: &Path) -> Cue {
        Cue {
            key,
            file: file.to_owned(),
        }
    }

    fn engine(open: Open) -> (Engine, Receiver<Told>) {
        let (to, told) = mpsc::channel();
        (Engine::new(open, move |one| drop(to.send(one))), told)
    }

    fn until(told: &Receiver<Told>, is: impl Fn(&Told) -> bool) -> Told {
        loop {
            let one = told
                .recv_timeout(Duration::from_secs(5))
                .expect("it is told in time");
            if is(&one) {
                return one;
            }
        }
    }

    #[test]
    fn songs_follow_each_other_without_a_gap_and_untouched() {
        let one = wav("engine-1", 48_000, 2, &count(0, 100_000));
        let two = wav("engine-2", 48_000, 2, &count(100_000, 70_001));
        let (open, heard) = tape(48_000, 8);
        let (engine, told) = engine(open);
        engine.order(Order::Play {
            song: cue(1, &one),
            at: 0.0,
        });
        engine.order(Order::Next {
            song: Some(cue(2, &two)),
        });
        until(&told, |one| {
            matches!(
                one,
                Told::On {
                    key: 1,
                    playing: true,
                    ..
                }
            )
        });
        until(&told, |one| {
            matches!(
                one,
                Told::On {
                    key: 2,
                    playing: true,
                    ..
                }
            )
        });
        assert_eq!(
            until(&told, |one| !matches!(one, Told::On { .. })),
            Told::Ended { key: 2 }
        );
        let (heard, all) = (whole(&heard), count(0, 170_001));
        let off = heard.iter().zip(&all).position(|(one, other)| one != other);
        assert_eq!((off, heard.len()), (None, all.len()));
        for file in [one, two] {
            std::fs::remove_file(file).unwrap();
        }
    }

    #[test]
    fn another_after_it_is_heard_instead_of_the_one_that_was_to_come() {
        let one = wav("engine-3", 48_000, 2, &count(0, 48_000));
        let two = wav("engine-4", 48_000, 2, &count(100_000, 48_000));
        let three = wav("engine-5", 48_000, 2, &count(200_000, 48_000));
        let (open, heard) = tape(48_000, 1);
        let (engine, told) = engine(open);
        engine.order(Order::Play {
            song: cue(1, &one),
            at: 0.0,
        });
        engine.order(Order::Next {
            song: Some(cue(2, &two)),
        });
        thread::sleep(Duration::from_millis(300));
        // Both are in the store by now.
        engine.order(Order::Next {
            song: Some(cue(3, &three)),
        });
        until(&told, |one| matches!(one, Told::On { key: 3, .. }));
        until(&told, |one| matches!(one, Told::Ended { key: 3 }));
        let heard = whole(&heard);
        assert!(!heard.iter().any(|one| (200_001..296_001).contains(one)));
        assert!(heard.ends_with(&count(200_000, 48_000)));
        // The end of the first one is whole too.
        let at = heard.len() - 96_000;
        assert!(heard[..at].ends_with(&count(40_000, 8_000)));
        for file in [one, two, three] {
            std::fs::remove_file(file).unwrap();
        }
    }

    #[test]
    fn it_jumps_rests_and_goes_on_where_it_was() {
        let song = wav("engine-6", 48_000, 2, &count(0, 480_000));
        let (open, heard) = tape(48_000, 1);
        let (engine, told) = engine(open);
        engine.order(Order::Play {
            song: cue(1, &song),
            at: 0.0,
        });
        until(&told, |one| matches!(one, Told::On { playing: true, .. }));
        engine.order(Order::Seek { at: 5.0 });
        let there = |one: &Told| matches!(one, Told::On { position, .. } if *position >= 5.0);
        until(&told, there);
        thread::sleep(Duration::from_millis(200));
        engine.order(Order::Pause);
        let Told::On { position, .. } =
            until(&told, |one| matches!(one, Told::On { playing: false, .. }))
        else {
            unreachable!()
        };
        assert!((5.1..5.5).contains(&position), "at {position}");
        thread::sleep(Duration::from_millis(100));
        let before = heard.lock().unwrap().len();
        thread::sleep(Duration::from_millis(100));
        assert_eq!(
            heard.lock().unwrap().len(),
            before,
            "the output is let go of"
        );

        engine.order(Order::Resume);
        until(
            &told,
            |one| matches!(one, Told::On { playing: true, position: at, .. } if (at - position).abs() < 0.01),
        );
        engine.order(Order::Seek { at: 9.9 });
        until(&told, |one| matches!(one, Told::Ended { key: 1 }));
        std::fs::remove_file(song).unwrap();
    }

    #[test]
    fn it_is_as_loud_as_the_others_and_the_instruments_show_it_however_quietly_it_plays() {
        let turn = std::f64::consts::TAU * 1000.0 / 48_000.0;
        let tone: Vec<i32> = (0..96_000)
            .flat_map(|i| [((f64::from(i) * turn).sin() * 0.8 * 8_388_607.0) as i32; 2])
            .collect();
        let song = wav("engine-7", 48_000, 2, &tone);
        let (open, heard) = tape(48_000, 1);
        let (engine, told) = engine(open);
        let (level, direct) = (true, false);
        engine.order(Order::Want {
            want: Want { direct, level },
        });
        let (file, gain) = (song.clone(), 0.5);
        engine.order(Order::Loudness { file, gain });
        engine.order(Order::Volume { level: 0.1 });
        let (to, readings) = mpsc::channel();
        let _watching = engine.watch(60, move |reading| drop(to.send(reading)));
        engine.order(Order::Play {
            song: cue(1, &song),
            at: 0.0,
        });
        until(&told, |one| matches!(one, Told::On { playing: true, .. }));
        thread::sleep(Duration::from_millis(900));
        let shown = readings.try_iter().last().unwrap();
        // 0.8 by 0.5.
        assert!((shown.needles[0] + 8.0).abs() < 0.3, "{shown:?}");
        let top = heard.lock().unwrap().iter().copied().fold(0.0, f32::max);
        assert!((top - 0.04).abs() < 0.001, "{top}");
        std::fs::remove_file(song).unwrap();
    }

    #[test]
    fn what_cannot_be_read_is_told() {
        let (open, _) = tape(48_000, 1);
        let (engine, told) = engine(open);
        engine.order(Order::Play {
            song: cue(7, Path::new("nowhere.flac")),
            at: 0.0,
        });
        until(&told, |one| matches!(one, Told::Failed { key: 7, .. }));
    }
}
