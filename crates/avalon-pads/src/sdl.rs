//! What is asked of SDL. Nothing outside this file is unsafe.

use std::{
    ffi::{CStr, c_char, c_int},
    ptr,
};

use sdl3_sys::everything::*;

use crate::{
    Battery, Button, Family, Model, Row, State, Strength,
    touch::{Fingers, Touch},
};

/// Below this a stick is taken as resting: it never lies quite still. The
/// interface's own dead zone is larger.
const STILL: f32 = 0.08;
/// A trigger pulled this far counts as a button, as browsers have it.
const PULLED: i8 = 30;

/// Every button SDL tells of that avalon knows.
const BUTTONS: [(SDL_GamepadButton, Button); 16] = [
    (SDL_GAMEPAD_BUTTON_SOUTH, Button::A),
    (SDL_GAMEPAD_BUTTON_EAST, Button::B),
    (SDL_GAMEPAD_BUTTON_WEST, Button::X),
    (SDL_GAMEPAD_BUTTON_NORTH, Button::Y),
    (SDL_GAMEPAD_BUTTON_LEFT_SHOULDER, Button::LeftBumper),
    (SDL_GAMEPAD_BUTTON_RIGHT_SHOULDER, Button::RightBumper),
    (SDL_GAMEPAD_BUTTON_BACK, Button::View),
    (SDL_GAMEPAD_BUTTON_START, Button::Menu),
    (SDL_GAMEPAD_BUTTON_LEFT_STICK, Button::LeftStick),
    (SDL_GAMEPAD_BUTTON_RIGHT_STICK, Button::RightStick),
    (SDL_GAMEPAD_BUTTON_DPAD_UP, Button::Up),
    (SDL_GAMEPAD_BUTTON_DPAD_DOWN, Button::Down),
    (SDL_GAMEPAD_BUTTON_DPAD_LEFT, Button::Left),
    (SDL_GAMEPAD_BUTTON_DPAD_RIGHT, Button::Right),
    (SDL_GAMEPAD_BUTTON_GUIDE, Button::Main),
    (SDL_GAMEPAD_BUTTON_TOUCHPAD, Button::Touchpad),
];

fn hint(name: *const c_char, value: &CStr) {
    // SAFETY: both are strings that end; SDL copies the value.
    unsafe { SDL_SetHint(name, value.as_ptr()) };
}

pub fn start() -> Result<(), String> {
    // Read also while a game has the screen: its menu is called up with them.
    hint(SDL_HINT_JOYSTICK_ALLOW_BACKGROUND_EVENTS, c"1");
    // New ones are listened for on a thread of SDL's own: avalon has no loop of its for that here.
    hint(SDL_HINT_JOYSTICK_THREAD, c"1");
    // A PlayStation controller over Bluetooth is left as it is: see `Pad`.
    allow_full(false);
    // Its small white lights are avalon's to light (`row`): SDL would have them say "player 1".
    hint(SDL_HINT_JOYSTICK_HIDAPI_PS5_PLAYER_LED, c"0");
    // A Mac's own way of reading them belongs to a program's main thread.
    hint(SDL_HINT_JOYSTICK_MFI, c"0");
    // The rest is avalon's own business: how the computer keeps time, and how it is asked to quit.
    hint(SDL_HINT_TIMER_RESOLUTION, c"0");
    hint(SDL_HINT_NO_SIGNAL_HANDLERS, c"1");
    // SAFETY: called once, before anything else of SDL's.
    unsafe {
        SDL_SetMainReady();
        if !SDL_InitSubSystem(SDL_INIT_GAMEPAD) {
            return Err(text(SDL_GetError()).unwrap_or_default());
        }
        // They are asked how they stand; nobody would take events out of the queue.
        SDL_SetGamepadEventsEnabled(false);
        SDL_SetJoystickEventsEnabled(false);
    }
    Ok(())
}

pub fn stop() {
    // SAFETY: every controller has been closed by now.
    unsafe { SDL_QuitSubSystem(SDL_INIT_GAMEPAD) };
}

pub fn allow_full(full: bool) {
    hint(
        SDL_HINT_JOYSTICK_ENHANCED_REPORTS,
        if full { c"1" } else { c"auto" },
    );
}

/// Reads everything; returns the controllers there are now.
pub fn update() -> Vec<SDL_JoystickID> {
    // SAFETY: SDL is started; the list is SDL's to be freed, and as long as it says.
    unsafe {
        SDL_UpdateGamepads();
        // Comings and goings are still queued: seen from the list, they are let go.
        SDL_FlushEvents(0, u32::from(u16::MAX));
        let mut count: c_int = 0;
        let list = SDL_GetGamepads(&mut count);
        if list.is_null() {
            return Vec::new();
        }
        let all = std::slice::from_raw_parts(list, count.max(0) as usize).to_vec();
        SDL_free(list.cast());
        all
    }
}

fn text(from: *const c_char) -> Option<String> {
    if from.is_null() {
        return None;
    }
    // SAFETY: SDL's strings end, and live at least until its next call.
    let text = unsafe { CStr::from_ptr(from) }.to_string_lossy();
    Some(text.into_owned()).filter(|text| !text.is_empty())
}

/// An open controller; closed when dropped.
pub struct Handle {
    pad: *mut SDL_Gamepad,
    instance: SDL_JoystickID,
}

impl Handle {
    pub fn open(instance: SDL_JoystickID) -> Option<Self> {
        // SAFETY: one that is gone by now is not opened.
        let pad = unsafe { SDL_OpenGamepad(instance) };
        (!pad.is_null()).then_some(Self { pad, instance })
    }

    pub fn instance(&self) -> SDL_JoystickID {
        self.instance
    }

    // SAFETY, here and below: `pad` is open for as long as `self` is.
    pub fn connected(&self) -> bool {
        unsafe { SDL_GamepadConnected(self.pad) }
    }

    pub fn name(&self) -> String {
        text(unsafe { SDL_GetGamepadName(self.pad) }).unwrap_or_else(|| "Controller".to_owned())
    }

    /// What it is known by when it comes back: its own number, or else where it is connected.
    pub fn identity(&self) -> String {
        unsafe {
            text(SDL_GetGamepadSerial(self.pad))
                .or_else(|| text(SDL_GetGamepadPath(self.pad)))
                .unwrap_or_else(|| self.name())
        }
    }

    /// What it is known by for good: its own number, the same on a cable and
    /// without. One that has none is known by its name: where it is connected changes.
    pub fn lasting(&self) -> String {
        text(unsafe { SDL_GetGamepadSerial(self.pad) }).unwrap_or_else(|| self.name())
    }

    pub fn family(&self) -> Family {
        match unsafe { SDL_GetRealGamepadType(self.pad) } {
            SDL_GAMEPAD_TYPE_PS3 | SDL_GAMEPAD_TYPE_PS4 | SDL_GAMEPAD_TYPE_PS5 => {
                Family::PlayStation
            }
            SDL_GAMEPAD_TYPE_STEAM => Family::Steam,
            _ => Family::Xbox,
        }
    }

    /// Which one it is, where that is known.
    pub fn model(&self) -> Option<Model> {
        /// Microsoft's before the Series ones; SDL has one word for both.
        const ONES: [u16; 10] = [
            0x02d1, 0x02dd, 0x02e0, 0x02e3, 0x02ea, 0x02fd, 0x0b00, 0x0b05, 0x0b20, 0x0b22,
        ];
        Some(match unsafe { SDL_GetRealGamepadType(self.pad) } {
            SDL_GAMEPAD_TYPE_PS3 => Model::Ps3,
            SDL_GAMEPAD_TYPE_PS4 => Model::Ps4,
            SDL_GAMEPAD_TYPE_PS5 => Model::Ps5,
            SDL_GAMEPAD_TYPE_XBOX360 => Model::Xbox360,
            SDL_GAMEPAD_TYPE_XBOXONE => {
                let (vendor, product) = unsafe {
                    (
                        SDL_GetGamepadVendor(self.pad),
                        SDL_GetGamepadProduct(self.pad),
                    )
                };
                if vendor == 0x045e && ONES.contains(&product) {
                    Model::XboxOne
                } else {
                    Model::XboxSeries
                }
            }
            _ => return None,
        })
    }

    /// One that starts out simple over Bluetooth.
    pub fn sony(&self) -> bool {
        matches!(
            unsafe { SDL_GetRealGamepadType(self.pad) },
            SDL_GAMEPAD_TYPE_PS4 | SDL_GAMEPAD_TYPE_PS5
        )
    }

    pub fn wireless(&self) -> bool {
        unsafe { SDL_GetGamepadConnectionState(self.pad) == SDL_JOYSTICK_CONNECTION_WIRELESS }
    }

    pub fn battery(&self) -> Option<Battery> {
        let mut percent: c_int = -1;
        let state = unsafe { SDL_GetGamepadPowerInfo(self.pad, &mut percent) };
        let known = state != SDL_POWERSTATE_NO_BATTERY && (0..=100).contains(&percent);
        known.then_some(Battery {
            percent: percent as u8,
            charging: matches!(state, SDL_POWERSTATE_CHARGING | SDL_POWERSTATE_CHARGED),
        })
    }

    /// All but the touchpad, which is told by what fingers did on it since before.
    pub fn state(&self) -> State {
        let axis = |axis| f32::from(unsafe { SDL_GetGamepadAxis(self.pad, axis) }) / 32767.0;
        let stick = |across, down| {
            let (x, y) = (axis(across), axis(down));
            if x.hypot(y) < STILL {
                [0, 0]
            } else {
                [x, y].map(|way| (way.clamp(-1.0, 1.0) * 100.0).round() as i8)
            }
        };
        let trigger = |which| (axis(which).clamp(0.0, 1.0) * 100.0).round() as i8;
        let triggers = [
            trigger(SDL_GAMEPAD_AXIS_LEFT_TRIGGER),
            trigger(SDL_GAMEPAD_AXIS_RIGHT_TRIGGER),
        ];

        let mut buttons = 0;
        let mut hold = |button: Button, held: bool| buttons |= u32::from(held) << button as u32;
        for (theirs, ours) in BUTTONS {
            hold(ours, unsafe { SDL_GetGamepadButton(self.pad, theirs) });
        }
        hold(Button::LeftTrigger, triggers[0] > PULLED);
        hold(Button::RightTrigger, triggers[1] > PULLED);

        let [left_x, left_y] = stick(SDL_GAMEPAD_AXIS_LEFTX, SDL_GAMEPAD_AXIS_LEFTY);
        let [right_x, right_y] = stick(SDL_GAMEPAD_AXIS_RIGHTX, SDL_GAMEPAD_AXIS_RIGHTY);
        State {
            buttons,
            sticks: [left_x, left_y, right_x, right_y],
            triggers,
            touch: Touch::default(),
        }
    }

    /// The fingers on the touchpad.
    pub fn fingers(&self) -> Fingers {
        // The Steam Controller has two: the right one is for pointing.
        let touchpad = c_int::from(self.family() == Family::Steam);
        [0, 1].map(|finger| {
            let (mut down, mut x, mut y) = (false, 0.0, 0.0);
            let told = unsafe {
                SDL_GetNumGamepadTouchpadFingers(self.pad, touchpad) > finger
                    && SDL_GetGamepadTouchpadFinger(
                        self.pad,
                        touchpad,
                        finger,
                        &mut down,
                        &mut x,
                        &mut y,
                        ptr::null_mut(),
                    )
            };
            (told && down).then(|| [x, y].map(|way| way.clamp(0.0, 1.0)))
        })
    }

    pub fn rumble(&self, strong: f32, weak: f32, milliseconds: u32) {
        let force = |part: f32| (part.clamp(0.0, 1.0) * f32::from(u16::MAX)) as u16;
        unsafe { SDL_RumbleGamepad(self.pad, force(strong), force(weak), milliseconds) };
    }

    /// `anew`: whatever it was given before. The same colour twice within five
    /// seconds SDL keeps to itself, so one that is next to it goes first.
    pub fn light(&self, [red, green, blue]: [u8; 3], anew: bool) {
        unsafe {
            if anew {
                SDL_SetGamepadLED(self.pad, red, green, blue ^ 1);
            }
            SDL_SetGamepadLED(self.pad, red, green, blue);
        }
    }

    /// The white lights of a DualSense. SDL has no word for them, so they are
    /// told as the controller itself is, touching nothing else it does.
    pub fn row(&self, row: Row) {
        /// What it is told in one go (SDL's `DS5EffectsState_t`), and where in it these are.
        const TOLD: usize = 47;
        const HEEDS: usize = 1;
        const HEEDS_TOO: usize = 38;
        const STRENGTH: usize = 42;
        const LIGHTS: usize = 43;
        /// Lit at once, not faded in.
        const AT_ONCE: u8 = 0x20;
        if unsafe { SDL_GetRealGamepadType(self.pad) } != SDL_GAMEPAD_TYPE_PS5 {
            return;
        }
        let mut told = [0u8; TOLD];
        told[HEEDS] = 0x10;
        told[HEEDS_TOO] = 0x01;
        told[STRENGTH] = match row.strength {
            Strength::High => 0,
            Strength::Medium => 1,
            Strength::Low => 2,
        };
        told[LIGHTS] = row.lights | AT_ONCE;
        // SAFETY: as long as it says, and copied.
        unsafe { SDL_SendGamepadEffect(self.pad, told.as_ptr().cast(), TOLD as c_int) };
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: it is open, and nobody has it after this.
        unsafe { SDL_CloseGamepad(self.pad) };
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    #[test]
    fn every_button_has_its_own_bit() {
        let bits: u32 = BUTTONS.iter().map(|(_, ours)| 1 << *ours as u32).sum();
        assert_eq!(bits.count_ones() as usize, BUTTONS.len());
    }

    static LIGHTS: Mutex<Vec<[u8; 3]>> = Mutex::new(Vec::new());

    unsafe extern "C" fn lit(_: *mut std::ffi::c_void, red: u8, green: u8, blue: u8) -> bool {
        LIGHTS.lock().unwrap().push([red, green, blue]);
        true
    }

    static ROWS: Mutex<Vec<[u8; 4]>> = Mutex::new(Vec::new());

    unsafe extern "C" fn told(
        _: *mut std::ffi::c_void,
        told: *const std::ffi::c_void,
        size: c_int,
    ) -> bool {
        assert_eq!(size, 47);
        // SAFETY: as long as it says.
        let told = unsafe { std::slice::from_raw_parts(told.cast::<u8>(), 47) };
        ROWS.lock()
            .unwrap()
            .push([told[1], told[38], told[42], told[43]]);
        true
    }

    /// Through all of SDL, with a controller that is not there.
    #[test]
    fn a_controller_comes_is_held_and_goes() {
        let mut pads = crate::Pads::start().expect("SDL starts");
        // SAFETY: all of it is asked for on this thread, and the text outlives the call.
        let attach = |vendor, product| unsafe {
            let mut desc: SDL_VirtualJoystickDesc = std::mem::zeroed();
            desc.version = size_of::<SDL_VirtualJoystickDesc>() as u32;
            desc.r#type = SDL_JOYSTICK_TYPE_GAMEPAD.0 as u16;
            desc.naxes = 6;
            desc.nbuttons = 15;
            desc.vendor_id = vendor;
            desc.product_id = product;
            desc.name = c"made up".as_ptr();
            desc.SetLED = Some(lit);
            desc.SendEffect = Some(told);
            let instance = SDL_AttachVirtualJoystick(&desc);
            assert_ne!(instance.0, 0);
            (instance, SDL_OpenJoystick(instance))
        };
        let (instance, stick) = attach(0x054c, 0x0ce6);
        let read = |pads: &mut crate::Pads| {
            let changed = pads.read();
            let ours = pads.all().iter().find(|pad| {
                pad.from
                    .handle()
                    .is_some_and(|handle| handle.instance() == instance)
            });
            (changed, ours.map(|pad| (pad.id, pad.family, pad.state)))
        };

        let (changed, ours) = read(&mut pads);
        let (_, family, state) = ours.expect("it came");
        assert!(changed);
        assert_eq!(family, Family::PlayStation);
        assert!(!state.holds(Button::Main));

        // SAFETY: it is open until it is closed below.
        unsafe {
            SDL_SetJoystickVirtualButton(stick, SDL_GAMEPAD_BUTTON_GUIDE.0, true);
            SDL_SetJoystickVirtualAxis(stick, 0, 32767);
        }
        read(&mut pads);
        let (changed, ours) = read(&mut pads);
        let (_, _, state) = ours.expect("it is still there");
        assert!(!changed);
        assert_eq!(state.buttons, 1 << Button::Main as u32);
        assert_eq!(state.sticks, [100, 0, 0, 0]);

        // SAFETY: as above.
        unsafe {
            SDL_CloseJoystick(stick);
            SDL_DetachVirtualJoystick(instance);
        }
        let (changed, ours) = read(&mut pads);
        assert!(changed && ours.is_none());

        // One put away does nothing here, until it is the only one and pressed.
        let (hidden, stick) = attach(0x045e, 0x02ea);
        pads.read();
        let ours = |pads: &crate::Pads| {
            (pads.all().iter())
                .find(|pad| pad.from.handle().is_some_and(|h| h.instance() == hidden))
                .map(|pad| (pad.key.clone(), pad.model))
        };
        let (key, model) = ours(&pads).expect("it came");
        assert_eq!(model, Some(Model::XboxOne));
        pads.hide([key.clone()].into());
        assert!(pads.read() && ours(&pads).is_none());
        assert!(!pads.read() && ours(&pads).is_none());
        if pads.all().is_empty() {
            unsafe { SDL_SetJoystickVirtualButton(stick, SDL_GAMEPAD_BUTTON_SOUTH.0, true) };
            pads.read();
            pads.read();
            assert!(ours(&pads).is_some());
        }
        pads.hide([].into());
        pads.read();
        assert_eq!(ours(&pads), Some((key, model)));
        // SAFETY: as above.
        unsafe {
            SDL_CloseJoystick(stick);
            SDL_DetachVirtualJoystick(hidden);
        }
        pads.read();

        // Steam's own, the new one.
        attach(0x28de, 0x1302);
        pads.read();
        assert!(pads.all().iter().any(|pad| pad.family == Family::Steam));

        // The light, sent once: everyone's own when two play, but the common one
        // while the other only lies there, as after a new one is paired with it.
        let press = |pads: &mut crate::Pads, stick| {
            for down in [true, false] {
                // SAFETY: it is open until the test ends.
                unsafe { SDL_SetJoystickVirtualButton(stick, SDL_GAMEPAD_BUTTON_SOUTH.0, down) };
                pads.read();
                pads.read();
            }
        };
        let lights = |pads: &mut crate::Pads| {
            LIGHTS.lock().unwrap().clear();
            for _ in 0..3 {
                pads.light(|_, player, _| {
                    let colour = player.map_or([7, 7, 7], |player| [player as u8, 9, 9]);
                    (colour, Row::default())
                });
                pads.read();
            }
            let mut lit = std::mem::take(&mut *LIGHTS.lock().unwrap());
            // Not those that only go before.
            lit.retain(|[_, _, blue]| blue % 2 == 1);
            lit
        };
        let (_, old) = attach(0x054c, 0x0ce6);
        pads.read();
        press(&mut pads, old);
        assert_eq!(lights(&mut pads), [[7, 7, 7]; 2]);
        let (_, new) = attach(0x054c, 0x0ce6);
        pads.read();
        press(&mut pads, new);
        assert_eq!(lights(&mut pads), [[7, 7, 7]]);
        press(&mut pads, old);
        assert_eq!(lights(&mut pads), [[0, 9, 9], [1, 9, 9]]);
        assert_eq!(pads.players().len(), 2);
        // Alike and without a number of their own, they are kept apart all the same.
        let keys: std::collections::HashSet<_> = pads.all().iter().map(|pad| &pad.key).collect();
        assert_eq!(keys.len(), pads.all().len());
        // Put down, it leaves the other one alone again.
        for pad in &mut pads.pads {
            pad.used = pad.used.and_then(|used| used.checked_sub(crate::PUT_DOWN));
        }
        press(&mut pads, new);
        assert_eq!(lights(&mut pads), [[7, 7, 7]; 2]);
        pads.forget_lights();
        assert_eq!(lights(&mut pads).len(), 3);
        // Once more when it has surely connected.
        for pad in &mut pads.pads {
            pad.came = pad.came.checked_sub(crate::CONNECTED).unwrap();
        }
        assert_eq!(lights(&mut pads).len(), 3);
        assert_eq!(lights(&mut pads).len(), 0);

        // The white row, sent once to each of the two that have it.
        ROWS.lock().unwrap().clear();
        for _ in 0..3 {
            let row = Row {
                lights: Row::player(1),
                strength: Strength::High,
            };
            pads.light(|_, _, _| ([7, 7, 7], row));
            pads.read();
        }
        assert_eq!(*ROWS.lock().unwrap(), [[0x10, 0x01, 0, 0b10_1010]; 2]);
    }
}
