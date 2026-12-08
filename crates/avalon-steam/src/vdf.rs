//! Thin helpers over `keyvalues-parser` for Valve's text KeyValues (VDF) files.

use std::{fs, path::Path};

use avalon_core::{Error, Result};
use keyvalues_parser::{Obj, Value};

/// Reads a VDF file and returns its top-level object.
///
/// The callback receives the parsed object because `keyvalues-parser` borrows
/// from the source text, which only lives inside this function.
pub fn with_file<T>(path: &Path, read: impl FnOnce(&Obj) -> Option<T>) -> Result<T> {
    let text = fs::read_to_string(path).map_err(|e| Error::io(path, e))?;
    let vdf = keyvalues_parser::parse(&text).map_err(|e| Error::parse(path, e))?;
    let obj = vdf
        .value
        .get_obj()
        .ok_or_else(|| Error::parse(path, "root is not an object"))?;
    read(obj).ok_or_else(|| Error::parse(path, "missing required fields"))
}

/// First string value stored under `key`.
pub fn str<'a>(obj: &'a Obj, key: &str) -> Option<&'a str> {
    obj.get(key)?.first().and_then(Value::get_str)
}
