//! Windows' own mouse and keyboard. While a controller has the mouse, the
//! arrow is avalon's cursor: the white pearl of its browser, larger over what
//! can be pressed, a bar over writing. It is given back as soon as the mouse
//! is; were avalon to crash meanwhile, when it is started again (or Windows is).

use std::{mem::size_of, thread, time::Duration};

use windows::Win32::{
    Foundation::{HWND, POINT},
    Graphics::Gdi::{
        BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateBitmap, CreateDIBSection, DIB_RGB_COLORS,
        DeleteObject, GetMonitorInfoW, HBITMAP, HMONITOR, MONITOR_DEFAULTTONEAREST,
        MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint, MonitorFromWindow,
    },
    UI::{
        Input::KeyboardAndMouse::{
            INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBD_EVENT_FLAGS, KEYBDINPUT,
            KEYEVENTF_EXTENDEDKEY, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE, MAPVK_VK_TO_VSC,
            MOUSE_EVENT_FLAGS, MOUSEEVENTF_HWHEEL, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP,
            MOUSEEVENTF_MOVE, MOUSEEVENTF_RIGHTDOWN, MOUSEEVENTF_RIGHTUP, MOUSEEVENTF_WHEEL,
            MOUSEINPUT, MapVirtualKeyW, SendInput, VIRTUAL_KEY, VK_BACK, VK_DOWN, VK_ESCAPE,
            VK_LEFT, VK_MENU, VK_RETURN, VK_RIGHT, VK_UP,
        },
        WindowsAndMessaging::{
            CreateIconIndirect, GetCursorPos, HCURSOR, ICONINFO, OCR_APPSTARTING, OCR_HAND,
            OCR_IBEAM, OCR_NORMAL, SPI_SETCURSORS, SYSTEM_CURSOR_ID,
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS, SetCursorPos, SetSystemCursor,
            SystemParametersInfoW,
        },
    },
};

use super::Key;

/// A notch of a wheel, as Windows counts them; programs take parts of one too.
const NOTCH: f32 = 120.0;

pub struct System {
    dressed: bool,
}

impl System {
    pub fn new() -> Option<Self> {
        Some(Self { dressed: false })
    }

    /// The height of the window's screen, in its own pixels.
    pub fn height(&self, window: usize) -> f32 {
        let screen = screen(window).rcMonitor;
        (screen.bottom - screen.top) as f32
    }

    pub fn move_by(&self, x: i32, y: i32) {
        mouse(MOUSEEVENTF_MOVE, x, y, 0);
    }

    /// Never off to another screen, where it would be lost from the couch.
    pub fn keep_on_screen(&self, window: usize) {
        if window == 0 {
            return;
        }
        let screen = screen(window).rcMonitor;
        let mut at = POINT::default();
        // SAFETY: a valid place for the answer.
        unsafe {
            if GetCursorPos(&mut at).is_err() {
                return;
            }
            let x = at.x.clamp(screen.left, screen.right - 1);
            let y = at.y.clamp(screen.top, screen.bottom - 1);
            if (x, y) != (at.x, at.y) {
                let _ = SetCursorPos(x, y);
            }
        }
    }

    pub fn click(&self, right: bool, down: bool) {
        let what = match (right, down) {
            (false, true) => MOUSEEVENTF_LEFTDOWN,
            (false, false) => MOUSEEVENTF_LEFTUP,
            (true, true) => MOUSEEVENTF_RIGHTDOWN,
            (true, false) => MOUSEEVENTF_RIGHTUP,
        };
        mouse(what, 0, 0, 0);
    }

    /// Scrolls by so many notches, right and down; gives back what is left over.
    pub fn scroll(&self, by: [f32; 2]) -> [f32; 2] {
        let whole = by.map(|by| (by * NOTCH).trunc());
        if whole[0] != 0.0 {
            mouse(MOUSEEVENTF_HWHEEL, 0, 0, whole[0] as i32);
        }
        if whole[1] != 0.0 {
            mouse(MOUSEEVENTF_WHEEL, 0, 0, -whole[1] as i32);
        }
        [by[0] - whole[0] / NOTCH, by[1] - whole[1] / NOTCH]
    }

    pub fn key(&self, key: Key, down: bool) {
        let (key, extended) = match key {
            Key::Enter => (VK_RETURN, false),
            Key::Escape => (VK_ESCAPE, false),
            Key::Erase => (VK_BACK, false),
            Key::Left => (VK_LEFT, true),
            Key::Right => (VK_RIGHT, true),
            Key::Up => (VK_UP, true),
            Key::Down => (VK_DOWN, true),
        };
        let mut flags = KEYBD_EVENT_FLAGS(0);
        if extended {
            flags |= KEYEVENTF_EXTENDEDKEY;
        }
        if !down {
            flags |= KEYEVENTF_KEYUP;
        }
        // Games read where a key is, not what it is.
        // SAFETY: a plain query.
        let place = unsafe { MapVirtualKeyW(u32::from(key.0), MAPVK_VK_TO_VSC) } as u16;
        send(&[keyboard(key, place, flags)]);
    }

    /// Any letter there is, whatever the keyboard's language.
    pub fn write(&self, text: &str) {
        let strokes: Vec<INPUT> = text
            .encode_utf16()
            .flat_map(|unit| {
                [KEYEVENTF_UNICODE, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP]
                    .map(|flags| keyboard(VIRTUAL_KEY(0), unit, flags))
            })
            .collect();
        send(&strokes);
    }

    /// avalon's cursor in place of the system's, or the system's own again.
    pub fn dress(&mut self, on: bool) {
        if self.dressed == on {
            return;
        }
        self.dressed = on;
        if on {
            let height = self.height(0);
            for (which, shape) in [
                (OCR_NORMAL, Shape::Pearl(0.0125)),
                (OCR_APPSTARTING, Shape::Pearl(0.0125)),
                (OCR_HAND, Shape::Pearl(0.019)),
                (OCR_IBEAM, Shape::Bar),
            ] {
                put(which, shape, height);
            }
        } else {
            undress();
        }
    }
}

/// Windows reads its cursors anew, as the user has them.
pub fn undress() {
    // SAFETY: asks for nothing but that.
    unsafe {
        let _ = SystemParametersInfoW(
            SPI_SETCURSORS,
            0,
            None,
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        );
    }
}

/// Alt+Enter: in and out of full screen, in most games.
pub fn alt_enter() {
    // SAFETY: a plain query.
    let place = |key: VIRTUAL_KEY| unsafe { MapVirtualKeyW(u32::from(key.0), MAPVK_VK_TO_VSC) };
    let stroke = |key, flags| send(&[keyboard(key, place(key) as u16, flags)]);
    let (down, up) = (KEYBD_EVENT_FLAGS(0), KEYEVENTF_KEYUP);
    // Held for a moment: a game that asks once a frame has to see it.
    for (key, flags) in [(VK_MENU, down), (VK_RETURN, down), (VK_RETURN, up), (VK_MENU, up)] {
        stroke(key, flags);
        thread::sleep(Duration::from_millis(50));
    }
}

fn mouse(what: MOUSE_EVENT_FLAGS, x: i32, y: i32, wheel: i32) {
    send(&[INPUT {
        r#type: INPUT_MOUSE,
        Anonymous: INPUT_0 {
            mi: MOUSEINPUT {
                dx: x,
                dy: y,
                mouseData: wheel as u32,
                dwFlags: what,
                ..Default::default()
            },
        },
    }]);
}

fn keyboard(key: VIRTUAL_KEY, scan: u16, flags: KEYBD_EVENT_FLAGS) -> INPUT {
    INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 {
            ki: KEYBDINPUT {
                wVk: key,
                wScan: scan,
                dwFlags: flags,
                ..Default::default()
            },
        },
    }
}

fn send(inputs: &[INPUT]) {
    // SAFETY: the inputs outlive the call and their size is told.
    unsafe { SendInput(inputs, size_of::<INPUT>() as i32) };
}

/// The screen the window is on; with none, the main one.
fn screen(window: usize) -> MONITORINFO {
    let mut info = MONITORINFO {
        cbSize: size_of::<MONITORINFO>() as u32,
        ..Default::default()
    };
    // SAFETY: `info` says its own size and outlives the call; a stale window
    // only makes it the nearest screen.
    unsafe {
        let monitor: HMONITOR = if window == 0 {
            MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY)
        } else {
            MonitorFromWindow(HWND(window as *mut _), MONITOR_DEFAULTTONEAREST)
        };
        let _ = GetMonitorInfoW(monitor, &mut info);
    }
    info
}

/// The shapes of ui/src/lib/browser/Cursor.svelte.
#[derive(Clone, Copy)]
enum Shape {
    /// Its radius, in screen heights.
    Pearl(f32),
    Bar,
}

fn put(which: SYSTEM_CURSOR_ID, shape: Shape, height: f32) {
    let (side, pixels) = drawn(shape, height);
    if let Some(cursor) = cursor(side, &pixels) {
        // SAFETY: Windows takes the cursor over, and keeps it.
        unsafe {
            let _ = SetSystemCursor(cursor, which);
        }
    }
}

/// A square picture of it, in blue, green, red and how solid each point is.
fn drawn(shape: Shape, height: f32) -> (i32, Vec<u8>) {
    let vh = height / 100.0;
    // How far a point is from its edge (inside: below 0), its middle being 0, 0.
    let (reach, away): (f32, Box<dyn Fn(f32, f32) -> f32>) = match shape {
        Shape::Pearl(radius) => {
            let radius = radius * height;
            (radius, Box::new(move |x, y| x.hypot(y) - radius))
        }
        Shape::Bar => {
            let (wide, tall) = ((0.2 * vh).max(1.0), 1.4 * vh);
            (
                tall + wide,
                Box::new(move |x: f32, y: f32| x.hypot((y.abs() - tall).max(0.0)) - wide),
            )
        }
    };
    let rim = (0.14 * vh).max(1.0);
    let (lower, soft) = (0.35 * vh, 1.1 * vh);
    let side = ((reach + rim + lower + soft).ceil() as i32) * 2 + 1;
    let middle = (side / 2) as f32;
    // A point half over an edge is half as solid.
    let inside = |away: f32| (0.5 - away).clamp(0.0, 1.0);
    let mut pixels = Vec::with_capacity((side * side * 4) as usize);
    for row in 0..side {
        for column in 0..side {
            let (x, y) = (column as f32 - middle, row as f32 - middle);
            let edge = away(x, y);
            let shadow = 0.4 * (1.0 - away(x, y - lower) / soft).clamp(0.0, 1.0).powi(2);
            let dark = shadow.max(0.45 * inside(edge - rim));
            let white = inside(edge);
            let solid = white + dark * (1.0 - white);
            // Lit from the upper left, as the browser's.
            let lit = ((x + 0.24 * reach).hypot(y + 0.4 * reach) / (1.6 * reach) - 0.35).max(0.0);
            let shade = |darker: f32| {
                let light = 255.0 - darker * lit.min(1.0);
                if solid == 0.0 {
                    0.0
                } else {
                    light * white / solid
                }
            };
            pixels.extend(
                [shade(16.0), shade(27.0), shade(32.0), solid * 255.0].map(|part| part as u8),
            );
        }
    }
    (side, pixels)
}

fn cursor(side: i32, pixels: &[u8]) -> Option<HCURSOR> {
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: side,
            // From the top down.
            biHeight: -side,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };
    let mut bits = std::ptr::null_mut();
    // SAFETY: the picture is as large as `pixels` says it is, and both bitmaps
    // are let go of after the cursor has copied them.
    unsafe {
        let colour: HBITMAP =
            CreateDIBSection(None, &info, DIB_RGB_COLORS, &mut bits, None, 0).ok()?;
        std::ptr::copy_nonoverlapping(pixels.as_ptr(), bits.cast(), pixels.len());
        let mask = CreateBitmap(side, side, 1, 1, None);
        let cursor = CreateIconIndirect(&ICONINFO {
            fIcon: false.into(),
            xHotspot: (side / 2) as u32,
            yHotspot: (side / 2) as u32,
            hbmMask: mask,
            hbmColor: colour,
        });
        let _ = DeleteObject(colour.into());
        let _ = DeleteObject(mask.into());
        Some(HCURSOR(cursor.ok()?.0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Changes the cursor of this computer for a moment, so only by hand:
    /// Windows keeps the size it was drawn in, and gives its own back.
    #[test]
    #[ignore]
    fn windows_wears_it() {
        use windows::Win32::{
            Graphics::Gdi::{BITMAP, GetObjectW},
            UI::WindowsAndMessaging::{GetIconInfo, HICON, IDC_ARROW, LoadCursorW},
        };
        let wide = || unsafe {
            let mut info = ICONINFO::default();
            GetIconInfo(HICON(LoadCursorW(None, IDC_ARROW).unwrap().0), &mut info).unwrap();
            let mut picture = BITMAP::default();
            GetObjectW(
                info.hbmMask.into(),
                size_of::<BITMAP>() as i32,
                Some((&raw mut picture).cast()),
            );
            picture.bmWidth
        };
        let before = wide();
        let mut system = System::new().unwrap();
        system.dress(true);
        let worn = wide();
        system.dress(false);
        let after = wide();
        println!(
            "{before} {worn} {after}, drawn {}",
            drawn(Shape::Pearl(0.0125), system.height(0)).0
        );
        assert_eq!(before, after);
        assert_eq!(worn, drawn(Shape::Pearl(0.0125), system.height(0)).0);
    }

    #[test]
    fn the_cursor_is_white_in_its_middle_and_nothing_at_its_corners() {
        for shape in [Shape::Pearl(0.0125), Shape::Pearl(0.019), Shape::Bar] {
            for height in [768.0, 1080.0, 2160.0] {
                let (side, pixels) = drawn(shape, height);
                assert_eq!(pixels.len(), (side * side * 4) as usize);
                let at = |x: i32, y: i32| &pixels[((y * side + x) * 4) as usize..][..4];
                assert_eq!(at(0, 0)[3], 0);
                assert!(at(side / 2, side / 2).iter().all(|part| *part > 220));
                assert!(cursor(side, &pixels).is_some());
            }
        }
    }
}
