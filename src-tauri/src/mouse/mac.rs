//! A Mac, through its own events. It asks the user once whether avalon may do
//! that (Settings, Privacy, Accessibility). The cursor stays the system's.

use std::{ffi::c_void, ptr};

use super::Key;

type Event = *mut c_void;

#[repr(C)]
#[derive(Clone, Copy)]
struct Point {
    x: f64,
    y: f64,
}

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn CGRequestPostEventAccess() -> bool;
    fn CGMainDisplayID() -> u32;
    fn CGDisplayPixelsHigh(display: u32) -> usize;
    fn CGEventCreate(source: *const c_void) -> Event;
    fn CGEventGetLocation(event: Event) -> Point;
    fn CGEventCreateMouseEvent(source: *const c_void, kind: u32, at: Point, button: u32) -> Event;
    fn CGEventCreateScrollWheelEvent2(
        source: *const c_void,
        units: u32,
        wheels: u32,
        down: i32,
        across: i32,
        third: i32,
    ) -> Event;
    fn CGEventCreateKeyboardEvent(source: *const c_void, key: u16, down: bool) -> Event;
    fn CGEventKeyboardSetUnicodeString(event: Event, length: usize, text: *const u16);
    fn CGEventPost(tap: u32, event: Event);
    fn CFRelease(what: *const c_void);
}

const LEFT_DOWN: u32 = 1;
const LEFT_UP: u32 = 2;
const RIGHT_DOWN: u32 = 3;
const RIGHT_UP: u32 = 4;
const MOVED: u32 = 5;
const LEFT_DRAGGED: u32 = 6;
/// Points a notch of a wheel scrolls.
const NOTCH: f32 = 40.0;

pub struct System {
    dragging: std::cell::Cell<bool>,
}

impl System {
    pub fn new() -> Option<Self> {
        // SAFETY: asks the user, and gives whether they have allowed it.
        unsafe { CGRequestPostEventAccess() };
        Some(Self {
            dragging: std::cell::Cell::new(false),
        })
    }

    pub fn height(&self, _window: usize) -> f32 {
        // SAFETY: plain queries.
        unsafe { CGDisplayPixelsHigh(CGMainDisplayID()) as f32 }
    }

    pub fn move_by(&self, x: i32, y: i32) {
        let at = place();
        let to = Point {
            x: at.x + f64::from(x),
            y: at.y + f64::from(y),
        };
        let kind = if self.dragging.get() {
            LEFT_DRAGGED
        } else {
            MOVED
        };
        // SAFETY: an event of this kind takes a place and a button.
        post(unsafe { CGEventCreateMouseEvent(ptr::null(), kind, to, 0) });
    }

    pub fn keep_on_screen(&self, _window: usize) {}

    pub fn click(&self, right: bool, down: bool) {
        let kind = match (right, down) {
            (false, true) => LEFT_DOWN,
            (false, false) => LEFT_UP,
            (true, true) => RIGHT_DOWN,
            (true, false) => RIGHT_UP,
        };
        if !right {
            self.dragging.set(down);
        }
        // SAFETY: as above.
        post(unsafe { CGEventCreateMouseEvent(ptr::null(), kind, place(), u32::from(right)) });
    }

    /// Scrolls by so many notches, right and down; gives back what is left over.
    pub fn scroll(&self, by: [f32; 2]) -> [f32; 2] {
        let whole = by.map(|by| (by * NOTCH).trunc());
        if whole != [0.0; 2] {
            // SAFETY: two wheels, in points (0).
            post(unsafe {
                CGEventCreateScrollWheelEvent2(
                    ptr::null(),
                    0,
                    2,
                    -whole[1] as i32,
                    -whole[0] as i32,
                    0,
                )
            });
        }
        [by[0] - whole[0] / NOTCH, by[1] - whole[1] / NOTCH]
    }

    pub fn key(&self, key: Key, down: bool) {
        let code = match key {
            Key::Enter => 0x24,
            Key::Erase => 0x33,
            Key::Escape => 0x35,
            Key::Left => 0x7b,
            Key::Right => 0x7c,
            Key::Down => 0x7d,
            Key::Up => 0x7e,
        };
        // SAFETY: a key by its place.
        post(unsafe { CGEventCreateKeyboardEvent(ptr::null(), code, down) });
    }

    pub fn write(&self, text: &str) {
        for letter in text.chars() {
            let mut units = [0; 2];
            let units = letter.encode_utf16(&mut units);
            for down in [true, false] {
                // SAFETY: the text outlives the call, which copies it.
                unsafe {
                    let event = CGEventCreateKeyboardEvent(ptr::null(), 0, down);
                    if !event.is_null() {
                        CGEventKeyboardSetUnicodeString(event, units.len(), units.as_ptr());
                    }
                    post(event);
                }
            }
        }
    }

    pub fn dress(&mut self, _on: bool) {}
}

fn place() -> Point {
    // SAFETY: an empty event says where the mouse is; let go of after.
    unsafe {
        let event = CGEventCreate(ptr::null());
        if event.is_null() {
            return Point { x: 0.0, y: 0.0 };
        }
        let at = CGEventGetLocation(event);
        CFRelease(event);
        at
    }
}

fn post(event: Event) {
    if !event.is_null() {
        // SAFETY: made by the caller, sent once and let go of.
        unsafe {
            CGEventPost(0, event);
            CFRelease(event);
        }
    }
}

pub fn undress() {}
