//! Windows' side of it: the screens connected, the layout they are in, and
//! word of it changing (the "Connecting and Configuring Displays" API).

use std::{ffi::c_void, mem::size_of, ptr};

use tauri::WebviewWindow;

use super::Screen;

type Handle = *mut c_void;

const ALL_PATHS: u32 = 0x1;
const ACTIVE_PATHS: u32 = 0x2;
/// The layout the user last set, whatever is on now.
const REMEMBERED_PATHS: u32 = 0x4;

const USE_SUPPLIED: u32 = 0x20;
#[cfg(test)]
const VALIDATE: u32 = 0x40;
const APPLY: u32 = 0x80;
const ALLOW_CHANGES: u32 = 0x400;
/// The layout Windows remembers for the screens connected now.
const REMEMBERED: u32 = 0xF;

const OK: i32 = 0;
const TOO_SMALL: i32 = 122; // ERROR_INSUFFICIENT_BUFFER: a screen came in between

const TARGET_NAME: u32 = 2;
const PREFERRED_MODE: u32 = 3;

const PATH_ACTIVE: u32 = 1;
const MODE_SOURCE: u32 = 1;
const MODE_TARGET: u32 = 2;
const NO_MODE: u32 = u32::MAX;
const PIXELS_32: u32 = 4;
const SCALING_PREFERRED: u32 = 128;

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq)]
struct Adapter {
    low: u32,
    high: i32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Ratio {
    over: u32,
    under: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Source {
    adapter: Adapter,
    id: u32,
    mode: u32,
    status: u32,
}

#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Target {
    adapter: Adapter,
    id: u32,
    mode: u32,
    technology: u32,
    rotation: u32,
    scaling: u32,
    refresh: Ratio,
    scan_lines: u32,
    available: i32,
    status: u32,
}

/// What one screen (the target) shows: a part of the desktop (the source).
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Path {
    source: Source,
    target: Target,
    flags: u32,
}

/// The signal a screen is sent.
#[repr(C)]
#[derive(Clone, Copy, Default)]
struct Signal {
    pixel_rate: u64,
    horizontal: Ratio,
    vertical: Ratio,
    active: [u32; 2],
    total: [u32; 2],
    standard: u32,
    scan_lines: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Desktop {
    width: u32,
    height: u32,
    pixels: u32,
    x: i32,
    y: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
union Picture {
    signal: Signal,
    desktop: Desktop,
}

#[repr(C)]
#[derive(Clone, Copy)]
struct Mode {
    kind: u32,
    id: u32,
    adapter: Adapter,
    picture: Picture,
}

impl Mode {
    const NONE: Self = Self {
        kind: 0,
        id: 0,
        adapter: Adapter { low: 0, high: 0 },
        picture: Picture {
            signal: Signal {
                pixel_rate: 0,
                horizontal: Ratio { over: 0, under: 0 },
                vertical: Ratio { over: 0, under: 0 },
                active: [0; 2],
                total: [0; 2],
                standard: 0,
                scan_lines: 0,
            },
        },
    };
}

#[repr(C)]
#[derive(Default)]
struct Ask {
    kind: u32,
    size: u32,
    adapter: Adapter,
    id: u32,
}

#[repr(C)]
struct TargetName {
    ask: Ask,
    flags: u32,
    technology: u32,
    maker: u16,
    product: u16,
    connector: u32,
    name: [u16; 64],
    path: [u16; 128],
}

#[repr(C)]
#[derive(Default)]
struct PreferredMode {
    ask: Ask,
    width: u32,
    height: u32,
    signal: Signal,
}

#[repr(C)]
#[derive(Clone, Copy, Default, PartialEq)]
struct Rect {
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
}

#[repr(C)]
struct MonitorInfo {
    size: u32,
    monitor: Rect,
    work: Rect,
    flags: u32,
}

type Subclass = unsafe extern "system" fn(Handle, u32, usize, isize, usize, usize) -> isize;

#[link(name = "user32")]
unsafe extern "system" {
    fn GetDisplayConfigBufferSizes(flags: u32, paths: *mut u32, modes: *mut u32) -> i32;
    fn QueryDisplayConfig(
        flags: u32,
        path_count: *mut u32,
        paths: *mut Path,
        mode_count: *mut u32,
        modes: *mut Mode,
        topology: *mut u32,
    ) -> i32;
    fn SetDisplayConfig(
        path_count: u32,
        paths: *const Path,
        mode_count: u32,
        modes: *const Mode,
        flags: u32,
    ) -> i32;
    fn DisplayConfigGetDeviceInfo(ask: *mut Ask) -> i32;
    fn MonitorFromWindow(window: Handle, flags: u32) -> Handle;
    fn GetMonitorInfoW(monitor: Handle, info: *mut MonitorInfo) -> i32;
    fn GetWindowRect(window: Handle, rect: *mut Rect) -> i32;
    fn SetWindowPos(
        window: Handle,
        after: Handle,
        x: i32,
        y: i32,
        width: i32,
        height: i32,
        flags: u32,
    ) -> i32;
}

#[link(name = "comctl32")]
unsafe extern "system" {
    fn SetWindowSubclass(window: Handle, procedure: Subclass, id: usize, data: usize) -> i32;
    fn DefSubclassProc(window: Handle, message: u32, wparam: usize, lparam: isize) -> isize;
}

/// The paths there are (`ALL_PATHS`: every screen with every part of the
/// desktop it could show; `ACTIVE_PATHS`: the layout now; `REMEMBERED_PATHS`:
/// the user's) and their modes.
fn layout(which: u32) -> Option<(Vec<Path>, Vec<Mode>)> {
    loop {
        let (mut path_count, mut mode_count) = (0, 0);
        // SAFETY: both counts are valid to write to.
        if unsafe { GetDisplayConfigBufferSizes(which, &mut path_count, &mut mode_count) } != OK {
            return None;
        }
        let mut paths = vec![Path::default(); path_count as usize];
        let mut modes = vec![Mode::NONE; mode_count as usize];
        // Asked for with the remembered layout, and refused with the others.
        let mut topology = 0;
        let topology = if which == REMEMBERED_PATHS {
            &raw mut topology
        } else {
            ptr::null_mut()
        };
        // SAFETY: the buffers hold as many entries as the counts say.
        let result = unsafe {
            QueryDisplayConfig(
                which,
                &mut path_count,
                paths.as_mut_ptr(),
                &mut mode_count,
                modes.as_mut_ptr(),
                topology,
            )
        };
        match result {
            OK => {
                paths.truncate(path_count as usize);
                modes.truncate(mode_count as usize);
                return Some((paths, modes));
            }
            TOO_SMALL => {}
            _ => return None,
        }
    }
}

fn ask<T>(kind: u32, target: &Target) -> Ask {
    Ask {
        kind,
        size: size_of::<T>() as u32,
        adapter: target.adapter,
        id: target.id,
    }
}

fn text(letters: &[u16]) -> String {
    let end = letters
        .iter()
        .position(|&c| c == 0)
        .unwrap_or(letters.len());
    String::from_utf16_lossy(&letters[..end]).trim().to_owned()
}

fn describe(target: &Target) -> Option<Screen> {
    let mut answer = TargetName {
        ask: ask::<TargetName>(TARGET_NAME, target),
        flags: 0,
        technology: 0,
        maker: 0,
        product: 0,
        connector: 0,
        name: [0; 64],
        path: [0; 128],
    };
    // SAFETY: `ask` heads a struct of the size it says.
    if unsafe { DisplayConfigGetDeviceInfo((&raw mut answer).cast()) } != OK {
        return None;
    }
    let id = text(&answer.path);
    let name = text(&answer.name);
    (!id.is_empty()).then(|| Screen {
        id,
        name: if name.is_empty() {
            "Screen".to_owned()
        } else {
            name
        },
    })
}

/// Every screen connected, on or off, each with one way to light it.
fn screens() -> Vec<(Screen, Path)> {
    let Some((paths, _)) = layout(ALL_PATHS) else {
        return Vec::new();
    };
    let mut found: Vec<(Screen, Path)> = Vec::new();
    for path in paths.iter().filter(|path| path.target.available != 0) {
        if found.iter().any(|(_, other)| same(other, path)) {
            continue;
        }
        if let Some(screen) = describe(&path.target) {
            found.push((screen, *path));
        }
    }
    found
}

pub fn connected() -> Vec<Screen> {
    screens().into_iter().map(|(screen, _)| screen).collect()
}

/// The layout in which one screen alone is on, at the desktop's corner.
struct Alone {
    path: Path,
    modes: Vec<Mode>,
}

impl Alone {
    /// As the user has it, if it shows a part of the desktop of its own: the
    /// size and refresh rate they gave it stay.
    fn as_set(path: &Path, paths: &[Path], modes: &[Mode]) -> Option<Self> {
        let shared = paths
            .iter()
            .filter(|other| {
                other.source.id == path.source.id && other.source.adapter == path.source.adapter
            })
            .count()
            > 1;
        if shared {
            return None;
        }
        let mut source = *modes.get(path.source.mode as usize)?;
        let target = *modes.get(path.target.mode as usize)?;
        if source.kind != MODE_SOURCE || target.kind != MODE_TARGET {
            return None;
        }
        // SAFETY: the kind says which of the two it holds.
        let mut desktop = unsafe { source.picture.desktop };
        (desktop.x, desktop.y) = (0, 0);
        source.picture.desktop = desktop;
        Some(Self::of(*path, source, target))
    }

    /// At the size and refresh rate it was made for. A screen that repeats
    /// another has the other's, and one that is off has none.
    fn as_made(path: &Path) -> Option<Self> {
        let mut made = PreferredMode {
            ask: ask::<PreferredMode>(PREFERRED_MODE, &path.target),
            ..Default::default()
        };
        // SAFETY: `ask` heads a struct of the size it says.
        if unsafe { DisplayConfigGetDeviceInfo((&raw mut made).cast()) } != OK {
            return None;
        }
        let source = Mode {
            kind: MODE_SOURCE,
            id: path.source.id,
            adapter: path.source.adapter,
            picture: Picture {
                desktop: Desktop {
                    width: made.width,
                    height: made.height,
                    pixels: PIXELS_32,
                    x: 0,
                    y: 0,
                },
            },
        };
        let target = Mode {
            kind: MODE_TARGET,
            id: path.target.id,
            adapter: path.target.adapter,
            picture: Picture {
                signal: made.signal,
            },
        };
        let mut path = *path;
        path.target.refresh = made.signal.vertical;
        path.target.scan_lines = made.signal.scan_lines;
        path.target.scaling = SCALING_PREFERRED;
        Some(Self::of(path, source, target))
    }

    /// However Windows thinks best.
    fn as_windows_likes(path: &Path) -> Self {
        let mut path = *path;
        path.source.mode = NO_MODE;
        path.target.mode = NO_MODE;
        path.flags = PATH_ACTIVE;
        Self {
            path,
            modes: Vec::new(),
        }
    }

    fn of(mut path: Path, source: Mode, target: Mode) -> Self {
        path.source.mode = 0;
        path.target.mode = 1;
        path.flags = PATH_ACTIVE;
        Self {
            path,
            modes: vec![source, target],
        }
    }

    /// Asks Windows for it (`APPLY`), or only whether it would do (`VALIDATE`).
    fn set(&self, how: u32) -> i32 {
        let modes = if self.modes.is_empty() {
            ptr::null()
        } else {
            self.modes.as_ptr()
        };
        // SAFETY: one path, and as many modes as are said; both outlive the call.
        unsafe {
            SetDisplayConfig(
                1,
                &self.path,
                self.modes.len() as u32,
                modes,
                how | USE_SUPPLIED | ALLOW_CHANGES,
            )
        }
    }
}

fn same(one: &Path, other: &Path) -> bool {
    one.target.id == other.target.id && one.target.adapter == other.target.adapter
}

/// The ways to have a screen on alone, the best first.
fn ways(screen: &Path) -> Vec<Alone> {
    let (paths, modes) = layout(REMEMBERED_PATHS).unwrap_or_default();
    paths
        .iter()
        .find(|path| same(path, screen))
        .and_then(|path| Alone::as_set(path, &paths, &modes))
        .into_iter()
        .chain(Alone::as_made(screen))
        .chain([Alone::as_windows_likes(screen)])
        .collect()
}

/// Turns every other screen off. False: they already were.
pub fn only(id: &str) -> Result<bool, String> {
    let failed = || "Windows could not switch to this screen".to_owned();
    let (_, screen) = screens()
        .into_iter()
        .find(|(screen, _)| screen.id == id)
        .ok_or_else(|| "This screen is not connected".to_owned())?;
    let (now, _) = layout(ACTIVE_PATHS).ok_or_else(failed)?;
    if now.len() == 1 && same(&now[0], &screen) {
        return Ok(false);
    }
    if ways(&screen).iter().any(|way| way.set(APPLY) == OK) {
        Ok(true)
    } else {
        Err(failed())
    }
}

/// The screens as the user last set them in Windows.
pub fn give_back() {
    // SAFETY: no paths or modes are passed for a remembered layout.
    unsafe { SetDisplayConfig(0, ptr::null(), 0, ptr::null(), APPLY | REMEMBERED) };
}

fn handle(window: &WebviewWindow) -> Option<Handle> {
    window.hwnd().ok().map(|window| window.0)
}

/// Has the window fill the screen it is on. Full-screen windows are not
/// resized by themselves when their screen changes its size.
pub fn fit(window: &WebviewWindow) {
    const NEAREST: u32 = 2;
    const NO_ORDER_NO_FOCUS: u32 = 0x4 | 0x10;
    let Some(window) = handle(window) else { return };
    let mut info = MonitorInfo {
        size: size_of::<MonitorInfo>() as u32,
        monitor: Rect::default(),
        work: Rect::default(),
        flags: 0,
    };
    let mut now = Rect::default();
    // SAFETY: the window is avalon's own; both structs are valid to write to.
    unsafe {
        if GetMonitorInfoW(MonitorFromWindow(window, NEAREST), &mut info) == 0
            || GetWindowRect(window, &mut now) == 0
            || now == info.monitor
        {
            return;
        }
        let Rect {
            left,
            top,
            right,
            bottom,
        } = info.monitor;
        SetWindowPos(
            window,
            ptr::null_mut(),
            left,
            top,
            right - left,
            bottom - top,
            NO_ORDER_NO_FOCUS,
        );
    }
}

type Changed = Box<dyn Fn() + Send + Sync>;

/// Calls `changed` whenever Windows says the screens have changed. To be
/// called on the window's own thread; it listens for as long as avalon runs.
pub fn on_change(window: &WebviewWindow, changed: impl Fn() + Send + Sync + 'static) {
    const ID: usize = 0xA7A1;
    let Some(window) = handle(window) else { return };
    let changed: Box<Changed> = Box::new(Box::new(changed));
    // SAFETY: the box is never freed, so the procedure can always read it.
    unsafe { SetWindowSubclass(window, listen, ID, Box::into_raw(changed) as usize) };
}

unsafe extern "system" fn listen(
    window: Handle,
    message: u32,
    wparam: usize,
    lparam: isize,
    _id: usize,
    changed: usize,
) -> isize {
    const DISPLAY_CHANGE: u32 = 0x7E;
    if message == DISPLAY_CHANGE {
        // SAFETY: it is the box `on_change` left behind for this window.
        unsafe { (*(changed as *const Changed))() };
    }
    // SAFETY: passed on exactly as it came.
    unsafe { DefSubclassProc(window, message, wparam, lparam) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn structs_are_as_windows_has_them() {
        assert_eq!(size_of::<Path>(), 72);
        assert_eq!(size_of::<Mode>(), 64);
        assert_eq!(size_of::<TargetName>(), 420);
        assert_eq!(size_of::<PreferredMode>(), 80);
    }

    /// Asks Windows whether it would do each layout; changes nothing.
    /// `cargo test -p avalon screens -- --ignored --nocapture`
    #[test]
    #[ignore = "needs real screens"]
    fn windows_would_light_each_screen_alone() {
        for (screen, path) in screens() {
            println!("{screen:?}");
            // As if it were off too: the way a TV is gone to.
            let mut off = path;
            off.source.mode = NO_MODE;
            off.target.mode = NO_MODE;
            let made = Alone::as_made(&off).expect("a preferred mode");
            // SAFETY: the second mode is a screen's signal.
            let signal = unsafe { made.modes[1].picture.signal };
            println!(
                "  made for {:?} at {}/{}",
                signal.active, signal.vertical.over, signal.vertical.under
            );
            assert_eq!(made.set(VALIDATE), OK);
            for way in ways(&path) {
                // SAFETY: the first mode, where there is one, is a desktop.
                let size = way
                    .modes
                    .first()
                    .map(|mode| unsafe { mode.picture.desktop });
                println!("  desktop {:?}", size.map(|size| (size.width, size.height)));
                assert_eq!(way.set(VALIDATE), OK);
            }
        }
        // SAFETY: as in `give_back`, but only asked.
        let back =
            unsafe { SetDisplayConfig(0, ptr::null(), 0, ptr::null(), VALIDATE | REMEMBERED) };
        assert_eq!(back, OK);
    }
}
