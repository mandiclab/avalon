//! What the sound comes out of.

#[cfg(windows)]
mod direct_windows;
#[cfg(windows)]
use direct_windows as direct;
mod shared;
#[cfg_attr(not(windows), allow(dead_code))]
mod whole;

use std::any::Any;

use serde::{Deserialize, Serialize};

pub use crate::link::{Feeder, SIDES};

/// How the user wants it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize)]
pub struct Want {
    /// Straight to the output, past the system's mixer: nothing else is heard meanwhile.
    pub direct: bool,
    /// Every song as loud as the others.
    pub level: bool,
}

/// The song it is opened for.
#[derive(Clone, Copy, Debug)]
pub struct Kind {
    pub rate: u32,
    pub bits: Option<u32>,
}

/// What came of it.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct About {
    pub name: String,
    pub direct: bool,
    /// Samples a second it is given.
    pub rate: u32,
    /// Bits in a sample it is given; none: the system's mixer decides.
    pub bits: Option<u32>,
    /// Bluetooth packs every song again.
    pub bluetooth: bool,
    /// It was to be direct, but this is why it is not.
    pub refused: Option<Refused>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Refused {
    /// Another program has it to itself.
    Busy,
    /// It cannot play at the song's rate.
    Rate,
    /// It is not allowed, or this computer cannot do it.
    Not,
}

/// It plays until it is dropped.
pub struct Output {
    pub about: About,
    _held: Box<dyn Any>,
}

impl Output {
    pub fn new(about: About, held: impl Any) -> Self {
        Self {
            about,
            _held: Box::new(held),
        }
    }
}

/// Opens one: it says at which rate it plays, and is given what fills it.
pub type Open =
    Box<dyn FnMut(Want, Kind, &mut dyn FnMut(u32) -> Feeder) -> Result<Output, String> + Send>;

/// Those of this computer.
pub fn of_this_computer() -> Open {
    Box::new(|want, kind, feeder| {
        let refused = if want.direct {
            match direct::open(kind, || feeder(kind.rate)) {
                Ok((bits, held)) => {
                    let about = About {
                        direct: true,
                        rate: kind.rate,
                        bits: Some(bits),
                        ..shared::about()
                    };
                    return Ok(Output::new(about, held));
                }
                Err(cause) => Some(cause),
            }
        } else {
            None
        };
        let mut output = shared::open(feeder)?;
        output.about.refused = refused;
        Ok(output)
    })
}

#[cfg(not(windows))]
mod direct {
    use super::{Feeder, Kind, Refused};

    pub fn open(_kind: Kind, _feeder: impl FnOnce() -> Feeder) -> Result<(u32, ()), Refused> {
        Err(Refused::Not)
    }
}
