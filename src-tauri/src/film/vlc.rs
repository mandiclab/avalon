//! The little of VLC's engine (libVLC 3) that avalon uses, taken from the VLC
//! installed on this computer when a film is first played.

use std::{
    env,
    ffi::{CStr, CString, c_char, c_int, c_void},
    path::{Path, PathBuf},
    ptr::{self, NonNull},
    sync::OnceLock,
};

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
    video_set_mouse_input: fn(Handle, u32);
    video_set_key_input: fn(Handle, u32);
    audio_set_volume: fn(Handle, c_int) -> c_int;
    audio_get_track: fn(Handle) -> c_int;
    audio_set_track: fn(Handle, c_int) -> c_int;
    audio_get_track_description: fn(Handle) -> *mut TrackNode;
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
    pub fn play(path: &Path, window: HWND, from: f64, encoding: Option<&str>) -> Option<Self> {
        let engine = engine()?;
        // libVLC takes only the system's own separators.
        let path = CString::new(path.to_str()?.replace('/', "\\")).ok()?;
        let args = ARGS.map(CStr::as_ptr);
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

    pub fn pause(&self, paused: bool) {
        unsafe { (self.engine.media_player_set_pause)(self.player.as_ptr(), paused.into()) };
    }

    pub fn seek(&self, to: f64) {
        unsafe { (self.engine.media_player_set_time)(self.player.as_ptr(), (to * 1e3) as i64) };
    }

    /// 0 to 1.
    pub fn volume(&self, level: f64) {
        let percent = (level.clamp(0.0, 1.0) * 100.0).round() as c_int;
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

fn seconds(milliseconds: i64) -> f64 {
    milliseconds.max(0) as f64 / 1e3
}
