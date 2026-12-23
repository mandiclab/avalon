//! Linux, through X's own means of trying programs out (XTest), looked up when
//! it is needed: every desktop has it, and a game and its launcher are windows
//! of X also where the desktop is Wayland's. The cursor stays the system's.

use std::{
    ffi::{c_char, c_int, c_uint, c_ulong, c_void},
    ptr, thread,
    time::Duration,
};

use libloading::Library;

use super::Key;

type Display = *mut c_void;

/// What a wheel's notches are on X: buttons.
const UP: c_uint = 4;
const DOWN: c_uint = 5;
const LEFT: c_uint = 6;
const RIGHT: c_uint = 7;
/// Programs hear of a new letter on the keyboard a little later.
const LETTER: Duration = Duration::from_millis(8);

pub struct System {
    x: Library,
    test: Library,
    display: Display,
    /// A key that writes nothing, lent to each letter in turn.
    spare: Option<c_uint>,
}

/// Calls a function of a library, if it has it; the type is written where it is called.
macro_rules! call {
    ($library:expr, $name:literal, fn($($kind:ty),*) -> $gives:ty, $($value:expr),* $(,)?) => {
        // SAFETY: the types are those of Xlib's and XTest's headers, and the
        // display is open for as long as `System` lives.
        unsafe {
            $library
                .get::<unsafe extern "C" fn($($kind),*) -> $gives>(concat!($name, "\0").as_bytes())
                .ok()
                .map(|function| function($($value),*))
        }
    };
}

impl System {
    pub fn new() -> Option<Self> {
        // SAFETY: the system's own libraries.
        let (x, test) = unsafe {
            (
                Library::new("libX11.so.6").ok()?,
                Library::new("libXtst.so.6").ok()?,
            )
        };
        let display = call!(x, "XOpenDisplay", fn(*const c_char) -> Display, ptr::null())?;
        if display.is_null() {
            return None;
        }
        let mut system = Self {
            x,
            test,
            display,
            spare: None,
        };
        system.spare = system.unused_key();
        Some(system)
    }

    fn sent(&self) {
        call!(self.x, "XFlush", fn(Display) -> c_int, self.display);
    }

    pub fn height(&self, _window: usize) -> f32 {
        call!(self.x, "XDefaultScreen", fn(Display) -> c_int, self.display)
            .and_then(|screen| {
                call!(
                    self.x,
                    "XDisplayHeight",
                    fn(Display, c_int) -> c_int,
                    self.display,
                    screen
                )
            })
            .map_or(1080.0, |height| height as f32)
    }

    pub fn move_by(&self, x: i32, y: i32) {
        call!(
            self.test,
            "XTestFakeRelativeMotionEvent",
            fn(Display, c_int, c_int, c_ulong) -> c_int,
            self.display,
            x,
            y,
            0
        );
        self.sent();
    }

    pub fn keep_on_screen(&self, _window: usize) {}

    fn button(&self, button: c_uint, down: bool) {
        call!(
            self.test,
            "XTestFakeButtonEvent",
            fn(Display, c_uint, c_int, c_ulong) -> c_int,
            self.display,
            button,
            c_int::from(down),
            0
        );
    }

    pub fn click(&self, right: bool, down: bool) {
        self.button(if right { 3 } else { 1 }, down);
        self.sent();
    }

    /// Whole notches only; gives back what is left over.
    pub fn scroll(&self, by: [f32; 2]) -> [f32; 2] {
        for (by, less, more) in [(by[0], LEFT, RIGHT), (by[1], UP, DOWN)] {
            for _ in 0..by.abs() as u32 {
                let button = if by < 0.0 { less } else { more };
                self.button(button, true);
                self.button(button, false);
            }
        }
        self.sent();
        by.map(f32::fract)
    }

    pub fn key(&self, key: Key, down: bool) {
        let symbol: c_ulong = match key {
            Key::Enter => 0xff0d,
            Key::Escape => 0xff1b,
            Key::Erase => 0xff08,
            Key::Left => 0xff51,
            Key::Up => 0xff52,
            Key::Right => 0xff53,
            Key::Down => 0xff54,
        };
        let code = call!(
            self.x,
            "XKeysymToKeycode",
            fn(Display, c_ulong) -> u8,
            self.display,
            symbol
        );
        if let Some(code) = code.filter(|code| *code != 0) {
            self.stroke(c_uint::from(code), down);
        }
    }

    fn stroke(&self, code: c_uint, down: bool) {
        call!(
            self.test,
            "XTestFakeKeyEvent",
            fn(Display, c_uint, c_int, c_ulong) -> c_int,
            self.display,
            code,
            c_int::from(down),
            0
        );
        self.sent();
    }

    /// Each letter is put on the spare key, which is then pressed.
    pub fn write(&self, text: &str) {
        let Some(spare) = self.spare else { return };
        for letter in text.chars() {
            self.put_on(spare, symbol(letter));
            thread::sleep(LETTER);
            self.stroke(spare, true);
            self.stroke(spare, false);
            thread::sleep(LETTER);
        }
        self.put_on(spare, 0);
    }

    fn put_on(&self, code: c_uint, symbol: c_ulong) {
        // The same with shift held.
        let mut symbols = [symbol, symbol];
        call!(
            self.x,
            "XChangeKeyboardMapping",
            fn(Display, c_int, c_int, *mut c_ulong, c_int) -> c_int,
            self.display,
            code as c_int,
            2,
            symbols.as_mut_ptr(),
            1
        );
        call!(
            self.x,
            "XSync",
            fn(Display, c_int) -> c_int,
            self.display,
            0
        );
    }

    fn unused_key(&self) -> Option<c_uint> {
        let (mut first, mut last, mut each) = (0, 0, 0);
        call!(
            self.x,
            "XDisplayKeycodes",
            fn(Display, *mut c_int, *mut c_int) -> c_int,
            self.display,
            &mut first,
            &mut last
        )?;
        let count = last - first + 1;
        let from = u8::try_from(first).ok()?;
        let list = call!(
            self.x,
            "XGetKeyboardMapping",
            fn(Display, u8, c_int, *mut c_int) -> *mut c_ulong,
            self.display,
            from,
            count,
            &mut each
        )?;
        if list.is_null() || each <= 0 || count <= 0 {
            return None;
        }
        // SAFETY: X gives `each` symbols for each of the `count` keys.
        let symbols = unsafe { std::slice::from_raw_parts(list, (count * each) as usize) };
        let unused = symbols
            .chunks(each as usize)
            .rposition(|key| key.iter().all(|symbol| *symbol == 0))
            .map(|place| (first as usize + place) as c_uint);
        call!(self.x, "XFree", fn(*mut c_ulong) -> c_int, list);
        unused
    }

    pub fn dress(&mut self, _on: bool) {}
}

impl Drop for System {
    fn drop(&mut self) {
        call!(self.x, "XCloseDisplay", fn(Display) -> c_int, self.display);
    }
}

/// X's number of a letter: its own for the oldest ones, Unicode's with a mark for the rest.
fn symbol(letter: char) -> c_ulong {
    let code = letter as c_ulong;
    if matches!(code, 0x20..=0x7e | 0xa0..=0xff) {
        code
    } else {
        0x0100_0000 | code
    }
}

pub fn undress() {}
