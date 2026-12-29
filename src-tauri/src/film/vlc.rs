//! The little of VLC's engine (libVLC 3) that avalon uses, taken from the VLC
//! installed on this computer when a film is first played.

use std::{
    env,
    ffi::{CStr, CString, c_char, c_int, c_void},
    fs,
    path::{Path, PathBuf},
    ptr::{self, NonNull},
    sync::OnceLock,
    thread,
    time::{Duration, Instant},
};

use super::{Picture, Subtitles};
use avalon_media::{Heard, LISTENED_S, RATE};
use libloading::os::windows::{LOAD_WITH_ALTERED_SEARCH_PATH, Library};
use windows::{
    Win32::{
        Foundation::HWND,
        System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW},
    },
    core::w,
};

const ARGS: [&CStr; 5] = [
    c"--quiet",
    c"--no-osd",
    c"--no-stats",
    c"--no-video-title-show",
    // Clear of the lower edge.
    c"--sub-margin=36",
];

#[repr(C)]
struct TrackNode {
    id: c_int,
    name: *mut c_char,
    next: *mut TrackNode,
}

/// The beginning of what the engine knows of a track; the rest is not read.
#[repr(C)]
struct MediaTrack {
    codec: u32,
    original: u32,
    id: c_int,
    kind: c_int,
    profile: c_int,
    level: c_int,
    /// Of a track with a picture.
    video: *const VideoTrack,
}

#[repr(C)]
struct VideoTrack {
    height: u32,
    width: u32,
    /// The shape of a dot of it.
    dot_width: u32,
    dot_height: u32,
}

/// `kind` of a track with a picture.
const VIDEO: c_int = 1;

macro_rules! engine {
    ($($name:ident: fn($($arg:ty),*) $(-> $out:ty)?;)*) => {
        struct Engine {
            $($name: unsafe extern "C" fn($($arg),*) $(-> $out)?,)*
        }

        impl Engine {
            /// # Safety
            /// `library` must be libVLC 3, and stay loaded.
            unsafe fn of(library: &Library) -> Option<Self> {
                // SAFETY: the types are those of libVLC 3's own headers.
                unsafe {
                    Some(Self {
                        $($name: *library.get(concat!("libvlc_", stringify!($name)).as_bytes()).ok()?,)*
                    })
                }
            }
        }
    };
}

type Handle = *mut c_void;

engine! {
    new: fn(c_int, *const *const c_char) -> Handle;
    release: fn(Handle);
    media_new_path: fn(Handle, *const c_char) -> Handle;
    media_add_option: fn(Handle, *const c_char);
    media_release: fn(Handle);
    media_player_new_from_media: fn(Handle) -> Handle;
    media_player_release: fn(Handle);
    media_player_set_hwnd: fn(Handle, *mut c_void);
    media_player_play: fn(Handle) -> c_int;
    media_player_set_pause: fn(Handle, c_int);
    media_player_stop: fn(Handle);
    media_player_get_state: fn(Handle) -> c_int;
    media_player_get_time: fn(Handle) -> i64;
    media_player_set_time: fn(Handle, i64);
    media_player_get_length: fn(Handle) -> i64;
    media_player_set_rate: fn(Handle, f32) -> c_int;
    video_set_crop_geometry: fn(Handle, *const c_char);
    video_set_aspect_ratio: fn(Handle, *const c_char);
    video_set_scale: fn(Handle, f32);
    media_player_get_media: fn(Handle) -> Handle;
    media_tracks_get: fn(Handle, *mut *mut *mut MediaTrack) -> u32;
    media_tracks_release: fn(*mut *mut MediaTrack, u32);
    video_set_mouse_input: fn(Handle, u32);
    video_set_key_input: fn(Handle, u32);
    audio_set_volume: fn(Handle, c_int) -> c_int;
    audio_get_track: fn(Handle) -> c_int;
    audio_set_track: fn(Handle, c_int) -> c_int;
    audio_get_track_description: fn(Handle) -> *mut TrackNode;
    audio_set_delay: fn(Handle, i64) -> c_int;
    video_get_spu: fn(Handle) -> c_int;
    video_set_spu: fn(Handle, c_int) -> c_int;
    video_get_spu_description: fn(Handle) -> *mut TrackNode;
    video_set_spu_delay: fn(Handle, i64) -> c_int;
    track_description_list_release: fn(*mut TrackNode);
}

/// What a film is doing, as the engine says it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Doing {
    Opening,
    Playing,
    Paused,
    Ended,
    Failed,
}

/// The engine is loaded once and stays: taking it out again is not safe.
fn engine() -> Option<&'static Engine> {
    static ENGINE: OnceLock<Option<Engine>> = OnceLock::new();
    if let Some(engine) = ENGINE.get() {
        return engine.as_ref();
    }
    // Not found is not remembered: VLC may be installed while avalon runs.
    let loaded = folders().iter().find_map(|folder| load(folder))?;
    ENGINE.get_or_init(|| Some(loaded)).as_ref()
}

pub fn is_here() -> bool {
    engine().is_some()
}

fn folders() -> Vec<PathBuf> {
    let installed = || {
        let mut path = [0_u16; 260];
        let mut size = size_of_val(&path) as u32;
        // SAFETY: the buffer is as large as it is said to be.
        unsafe {
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                w!("SOFTWARE\\VideoLAN\\VLC"),
                w!("InstallDir"),
                RRF_RT_REG_SZ,
                None,
                Some(path.as_mut_ptr().cast()),
                Some(&mut size),
            )
        }
        .ok()
        .ok()?;
        let end = path.iter().position(|&unit| unit == 0)?;
        Some(PathBuf::from(String::from_utf16(&path[..end]).ok()?))
    };
    let usual = || Some(PathBuf::from(env::var_os("ProgramFiles")?).join("VideoLAN\\VLC"));
    [installed(), usual()].into_iter().flatten().collect()
}

fn load(folder: &Path) -> Option<Engine> {
    // SAFETY: VLC's own library, from where VLC is installed; it finds its parts beside itself.
    unsafe {
        let library =
            Library::load_with_flags(folder.join("libvlc.dll"), LOAD_WITH_ALTERED_SEARCH_PATH)
                .ok()?;
        let engine = Engine::of(&library)?;
        std::mem::forget(library);
        Some(engine)
    }
}

/// One film in the engine. Everything but `stop` answers at once.
pub struct Film {
    engine: &'static Engine,
    instance: NonNull<c_void>,
    player: NonNull<c_void>,
}

// SAFETY: libVLC may be called from any thread.
unsafe impl Send for Film {}

impl Film {
    /// Starts playing `path` in `window`. `encoding`: how the subtitles beside it are written, if known.
    pub fn play(
        path: &Path,
        window: HWND,
        from: f64,
        subtitles: Subtitles,
        encoding: Option<&str>,
    ) -> Option<Self> {
        let engine = engine()?;
        // libVLC takes only the system's own separators.
        let path = CString::new(path.to_str()?.replace('/', "\\")).ok()?;
        // How they look the engine is told only when it is made.
        let look = [
            Some(format!("--sub-text-scale={}", subtitles.size)),
            (subtitles.ground).then(|| "--freetype-background-opacity=170".to_owned()),
        ];
        let look: Vec<_> = (look.into_iter().flatten())
            .filter_map(|arg| CString::new(arg).ok())
            .collect();
        let args: Vec<_> = (ARGS.iter().copied())
            .chain(look.iter().map(CString::as_c_str))
            .map(CStr::as_ptr)
            .collect();
        let options = [
            (from > 0.0).then(|| format!(":start-time={from:.1}")),
            encoding.map(|encoding| format!(":subsdec-encoding={encoding}")),
        ];
        // SAFETY: as libVLC's headers ask; what is made is released in `drop`.
        unsafe {
            let instance = NonNull::new((engine.new)(args.len() as c_int, args.as_ptr()))?;
            let media = (engine.media_new_path)(instance.as_ptr(), path.as_ptr());
            for option in options.iter().flatten() {
                if let Ok(option) = CString::new(option.as_str())
                    && !media.is_null()
                {
                    (engine.media_add_option)(media, option.as_ptr());
                }
            }
            let player = if media.is_null() {
                ptr::null_mut()
            } else {
                (engine.media_player_new_from_media)(media)
            };
            if !media.is_null() {
                (engine.media_release)(media);
            }
            let Some(player) = NonNull::new(player) else {
                (engine.release)(instance.as_ptr());
                return None;
            };
            let film = Self {
                engine,
                instance,
                player,
            };
            (engine.media_player_set_hwnd)(player.as_ptr(), window.0);
            // The window over it hears everything.
            (engine.video_set_mouse_input)(player.as_ptr(), 0);
            (engine.video_set_key_input)(player.as_ptr(), 0);
            ((engine.media_player_play)(player.as_ptr()) == 0).then_some(film)
        }
    }

    pub fn doing(&self) -> Doing {
        // SAFETY: the player is there for as long as `self`.
        match unsafe { (self.engine.media_player_get_state)(self.player.as_ptr()) } {
            3 => Doing::Playing,
            4 => Doing::Paused,
            5 | 6 => Doing::Ended,
            7 => Doing::Failed,
            _ => Doing::Opening,
        }
    }

    /// Seconds into it.
    pub fn position(&self) -> f64 {
        // SAFETY: as above, and so in all that follows.
        seconds(unsafe { (self.engine.media_player_get_time)(self.player.as_ptr()) })
    }

    /// Seconds in all; 0 while not known.
    pub fn duration(&self) -> f64 {
        seconds(unsafe { (self.engine.media_player_get_length)(self.player.as_ptr()) })
    }

    /// Nothing while it is only opening: asked to pause then, the engine stops altogether.
    pub fn pause(&self, paused: bool) {
        if !matches!(self.doing(), Doing::Playing | Doing::Paused) {
            return;
        }
        unsafe { (self.engine.media_player_set_pause)(self.player.as_ptr(), paused.into()) };
    }

    pub fn seek(&self, to: f64) {
        unsafe { (self.engine.media_player_set_time)(self.player.as_ptr(), (to * 1e3) as i64) };
    }

    /// 1 as it was made; the voices stay as high as they are.
    pub fn speed(&self, times: f64) {
        unsafe { (self.engine.media_player_set_rate)(self.player.as_ptr(), times as f32) };
    }

    /// How the picture is put on a screen this wide and high.
    pub fn picture(&self, picture: Picture, (width, height): (i32, i32)) {
        let screen = CString::new(format!("{width}:{height}")).unwrap_or_default();
        let when = |wanted| if wanted { screen.as_ptr() } else { ptr::null() };
        let (width, height) = (f64::from(width), f64::from(height));
        // A picture wider than the screen is made as high as it is, and its sides
        // fall off. Cut to shape by the engine, its subtitles would not be in the
        // middle; a higher one is cut, or they would fall off its foot.
        let scale = (self.size())
            .filter(|(wide, high)| picture == Picture::Fill && wide / high > width / height)
            .map(|(_, high)| height / high);
        let player = self.player.as_ptr();
        unsafe {
            (self.engine.video_set_scale)(player, scale.unwrap_or(0.0) as f32);
            let cut = picture == Picture::Fill && scale.is_none();
            (self.engine.video_set_crop_geometry)(player, when(cut));
            (self.engine.video_set_aspect_ratio)(player, when(picture == Picture::Stretch));
        }
    }

    /// How wide and high the picture is, in square dots.
    fn size(&self) -> Option<(f64, f64)> {
        let mut tracks = ptr::null_mut();
        // SAFETY: the list is the engine's, read before it is given back.
        unsafe {
            let media = (self.engine.media_player_get_media)(self.player.as_ptr());
            if media.is_null() {
                return None;
            }
            let count = (self.engine.media_tracks_get)(media, &mut tracks);
            let size = (0..count as usize)
                .filter_map(|i| (*tracks.add(i)).as_ref())
                .filter(|track| track.kind == VIDEO)
                .find_map(|track| track.video.as_ref())
                .filter(|video| video.width > 0 && video.height > 0)
                .map(|video| {
                    let dot =
                        f64::from(video.dot_width.max(1)) / f64::from(video.dot_height.max(1));
                    (f64::from(video.width) * dot, f64::from(video.height))
                });
            if count > 0 {
                (self.engine.media_tracks_release)(tracks, count);
            }
            (self.engine.media_release)(media);
            size
        }
    }

    /// The gain, 0 to 1. VLC cubes what it is told.
    pub fn volume(&self, gain: f64) {
        let percent = (gain.clamp(0.0, 1.0).cbrt() * 100.0).round() as c_int;
        unsafe { (self.engine.audio_set_volume)(self.player.as_ptr(), percent) };
    }

    pub fn audio(&self) -> (i32, Vec<(i32, String)>) {
        let player = self.player.as_ptr();
        unsafe {
            let tracks = (self.engine.audio_get_track_description)(player);
            ((self.engine.audio_get_track)(player), self.list(tracks))
        }
    }

    pub fn set_audio(&self, track: i32) {
        unsafe { (self.engine.audio_set_track)(self.player.as_ptr(), track) };
    }

    pub fn audio_delay(&self, seconds: f64) {
        unsafe { (self.engine.audio_set_delay)(self.player.as_ptr(), (seconds * 1e6) as i64) };
    }

    pub fn subtitles(&self) -> (i32, Vec<(i32, String)>) {
        let player = self.player.as_ptr();
        unsafe {
            let tracks = (self.engine.video_get_spu_description)(player);
            ((self.engine.video_get_spu)(player), self.list(tracks))
        }
    }

    pub fn set_subtitles(&self, track: i32) {
        unsafe { (self.engine.video_set_spu)(self.player.as_ptr(), track) };
    }

    pub fn subtitle_delay(&self, seconds: f64) {
        unsafe {
            (self.engine.video_set_spu_delay)(self.player.as_ptr(), (seconds * 1e6) as i64);
        }
    }

    /// The tracks, without the engine's own "Disable"; the list is given back to the engine.
    unsafe fn list(&self, first: *mut TrackNode) -> Vec<(i32, String)> {
        let mut tracks = Vec::new();
        // SAFETY: a list the engine made, read before it is released.
        unsafe {
            let mut next = first;
            while let Some(node) = next.as_ref() {
                if node.id >= 0 && !node.name.is_null() {
                    let name = CStr::from_ptr(node.name).to_string_lossy().into_owned();
                    tracks.push((node.id, name));
                }
                next = node.next;
            }
            if !first.is_null() {
                (self.engine.track_description_list_release)(first);
            }
        }
        tracks
    }
}

impl Drop for Film {
    /// Waits until the engine has let go of the window: not on the window's own thread.
    fn drop(&mut self) {
        unsafe {
            (self.engine.media_player_stop)(self.player.as_ptr());
            (self.engine.media_player_release)(self.player.as_ptr());
            (self.engine.release)(self.instance.as_ptr());
        }
    }
}

/// How often it is asked whether it has heard enough.
const LOOK: Duration = Duration::from_millis(100);
/// A file that takes longer than this to be heard is given up for good: its
/// disk is too slow, or failing, and is not to be made to work for this.
const PATIENCE: Duration = Duration::from_secs(60);

/// Hears the beginning of a film as fast as the disk gives it, without a
/// window and without a sound: only its sound is unpacked, into a small file
/// in `workshop` that is gone at the end.
pub fn listen(path: &Path, workshop: &Path, stop: impl Fn() -> bool) -> Heard {
    let file = workshop.join(format!("heard-{}.wav", std::process::id()));
    let heard = hear(path, &file, stop);
    let _ = fs::remove_file(&file);
    heard.unwrap_or(Heard::Nothing)
}

fn hear(path: &Path, file: &Path, stop: impl Fn() -> bool) -> Option<Heard> {
    let engine = engine()?;
    fs::create_dir_all(file.parent()?).ok()?;
    let path = CString::new(path.to_str()?.replace('/', "\\")).ok()?;
    // Quoted, as the engine's own language wants it.
    let into = file.to_str()?.replace('\\', "\\\\").replace('\'', "\\'");
    let options = [
        format!(
            ":sout=#transcode{{vcodec=none,scodec=none,acodec=s16l,channels=1,samplerate={RATE}}}\
             :std{{access=file,mux=wav,dst='{into}'}}"
        ),
        // The first of its sounds only: with a commentary besides, either could come.
        ":no-sout-all".to_owned(),
        ":audio-track=0".to_owned(),
        ":no-sout-video".to_owned(),
        ":no-sout-spu".to_owned(),
        ":no-video".to_owned(),
        format!(":stop-time={LISTENED_S}"),
    ];
    // SAFETY: as in `Film::play`; everything made is let go of below.
    let ended = unsafe {
        let args = [c"--quiet".as_ptr(), c"--no-stats".as_ptr()];
        let instance = NonNull::new((engine.new)(args.len() as c_int, args.as_ptr()))?;
        let media = (engine.media_new_path)(instance.as_ptr(), path.as_ptr());
        let player = if media.is_null() {
            None
        } else {
            for option in options {
                if let Ok(option) = CString::new(option) {
                    (engine.media_add_option)(media, option.as_ptr());
                }
            }
            let player = (engine.media_player_new_from_media)(media);
            (engine.media_release)(media);
            NonNull::new(player)
        };
        let Some(player) = player else {
            (engine.release)(instance.as_ptr());
            return None;
        };
        // It has no window to wait for: dropped, it is stopped and gone.
        let film = Film {
            engine,
            instance,
            player,
        };
        let begun = Instant::now();
        (engine.media_player_play)(player.as_ptr());
        loop {
            match film.doing() {
                Doing::Ended => break Some(true),
                Doing::Failed => break None,
                _ if begun.elapsed() > PATIENCE => break None,
                _ if stop() => break Some(false),
                _ => thread::sleep(LOOK),
            }
        }
    }?;
    if !ended {
        return Some(Heard::Interrupted);
    }
    let sound = fs::read(file).ok()?;
    // After the word "data" and how much there is of it.
    let begins = sound.windows(4).position(|word| word == b"data")? + 8;
    let dots = (sound.get(begins..)?.as_chunks().0.iter())
        .map(|&dot| i16::from_le_bytes(dot))
        .collect();
    Some(Heard::Sound(dots))
}

fn seconds(milliseconds: i64) -> f64 {
    milliseconds.max(0) as f64 / 1e3
}

#[cfg(test)]
mod tests {
    use std::{env, thread::sleep, time::Duration};

    use windows::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, DispatchMessageW, MSG, PM_REMOVE, PeekMessageW,
        WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP, WS_VISIBLE,
    };

    use super::*;

    /// `AVALON_SEASON=C:\series\season-1 cargo test --release -p avalon titles -- --ignored --nocapture`
    #[test]
    #[ignore = "needs VLC and a season of a series"]
    fn the_titles_of_a_season_are_found() {
        let season = env::var_os("AVALON_SEASON").expect("which season?");
        let mut files: Vec<_> = (fs::read_dir(season).unwrap())
            .map(|entry| entry.unwrap().path())
            .filter(|path| path.is_file())
            .collect();
        files.sort();
        files.truncate(4);
        let season = [files
            .iter()
            .map(|path| avalon_media::Sight {
                path: path.clone(),
                size: 0,
                modified: 0,
            })
            .collect()];
        let workshop = env::temp_dir().join("avalon-titles-test");
        let mut intros = avalon_media::Intros::open(workshop.join("intros.json"));
        let begun = Instant::now();
        while intros.step(&season, |path| {
            let heard = listen(path, &workshop, || false);
            if let Heard::Sound(sound) = &heard {
                println!(
                    "{} s heard after {:?}",
                    sound.len() / RATE as usize,
                    begun.elapsed()
                );
            }
            heard
        }) {}
        println!("done in {:?}", begun.elapsed());
        for file in &files {
            println!("{:?} {:?}", file.file_name().unwrap(), intros.of(file));
        }
        fs::remove_dir_all(workshop).unwrap();
    }

    /// The film is in a window outside of the screen.
    /// `AVALON_FILM=C:\film.mkv cargo test -p avalon engine -- --ignored --nocapture`
    #[test]
    #[ignore = "needs VLC and a film"]
    fn the_engine_does_as_it_is_told() {
        let path = PathBuf::from(env::var_os("AVALON_FILM").expect("which film?"));
        // SAFETY: a window of this thread's, let go of at the end.
        let window = unsafe {
            CreateWindowExW(
                WS_EX_NOACTIVATE | WS_EX_TOOLWINDOW,
                w!("Static"),
                w!("avalon film test"),
                WS_POPUP | WS_VISIBLE,
                -6000,
                -6000,
                1280,
                720,
                None,
                None,
                None,
                None,
            )
        }
        .unwrap();
        let wait = |seconds: f64| {
            for _ in 0..(seconds * 50.0) as u32 {
                let mut message = MSG::default();
                // SAFETY: this thread's own messages.
                unsafe {
                    while PeekMessageW(&mut message, None, 0, 0, PM_REMOVE).as_bool() {
                        DispatchMessageW(&message);
                    }
                }
                sleep(Duration::from_millis(20));
            }
        };
        let look = Subtitles {
            size: 165,
            ground: true,
        };
        let film = Film::play(&path, window, 2.0, look, None).unwrap();
        film.pause(true);
        film.volume(0.0);
        wait(1.0);
        assert_eq!(film.doing(), Doing::Playing);
        assert!(film.position() >= 2.0);
        println!(
            "{:?} {:?} {:?}",
            film.size(),
            film.audio(),
            film.subtitles()
        );

        if let Some((track, _)) = film.subtitles().1.first() {
            film.set_subtitles(*track);
        }
        film.picture(Picture::Fill, (1280, 720));
        film.speed(2.0);
        let before = film.position();
        wait(2.0);
        let gone = film.position() - before;
        assert!(
            (3.0..5.0).contains(&gone),
            "{gone} s in two at twice the speed"
        );

        film.speed(1.0);
        film.picture(Picture::Stretch, (1280, 720));
        film.audio_delay(0.1);
        film.subtitle_delay(-0.5);
        film.pause(true);
        wait(1.0);
        assert_eq!(film.doing(), Doing::Paused);
        // The engine waits for the window's messages when it stops.
        let stopping = std::thread::spawn(move || drop(film));
        while !stopping.is_finished() {
            wait(0.1);
        }
        // SAFETY: made above, and the engine has let go of it.
        unsafe { DestroyWindow(window) }.unwrap();
    }
}
