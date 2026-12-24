//! What the sound comes out of.

mod shared;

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
    Box::new(|_want, _kind, feeder| shared::open(feeder))
}
