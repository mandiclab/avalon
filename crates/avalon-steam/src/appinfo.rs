//! Reader for `appcache/appinfo.vdf`, the Steam client's binary app database.
//!
//! It holds metadata (name, type, ...) for every app the client knows about,
//! which is how owned games that are not installed get their names. Only the
//! two current formats are supported:
//!
//! ```text
//! header   magic u32, universe u32, [v29: string table offset i64]
//! entry    app_id u32 (0 ends the list), size u32, then `size` bytes:
//!          state u32, last_updated u32, pics_token u64, sha1 [20],
//!          change_number u32, binary_sha1 [20], binary KeyValues
//! v29      KeyValues keys are u32 indices into a string table at the end
//! v28      KeyValues keys are inline NUL-terminated strings
//! ```

use std::{collections::HashMap, fs, path::Path};

use avalon_core::{Error, Result};

const MAGIC_V28: u32 = 0x0756_4428;
const MAGIC_V29: u32 = 0x0756_4429;

/// Bytes between an entry's size field and its KeyValues data.
const ENTRY_HEADER_LEN: usize = 4 + 4 + 8 + 20 + 4 + 20;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppInfo {
    pub name: String,
    /// Steam's app type, lowercased: `game`, `dlc`, `tool`, `application`, `music`, ...
    pub kind: String,
}

impl AppInfo {
    pub fn is_game(&self) -> bool {
        self.kind == "game"
    }
}

/// Name and type of every app in the database that has both.
pub fn read(path: &Path) -> Result<HashMap<u32, AppInfo>> {
    let bytes = fs::read(path).map_err(|e| Error::io(path, e))?;
    parse(&bytes).ok_or_else(|| Error::parse(path, "unsupported or corrupt appinfo.vdf"))
}

fn parse(bytes: &[u8]) -> Option<HashMap<u32, AppInfo>> {
    let mut reader = Reader::new(bytes);
    let keys = match reader.u32()? {
        MAGIC_V29 => {
            reader.u32()?; // universe
            let table_offset = usize::try_from(reader.i64()?).ok()?;
            Keys::Table(string_table(bytes.get(table_offset..)?)?)
        }
        MAGIC_V28 => {
            reader.u32()?; // universe
            Keys::Inline
        }
        _ => return None,
    };

    let mut apps = HashMap::new();
    loop {
        let app_id = reader.u32()?;
        if app_id == 0 {
            break;
        }
        let size = reader.u32()? as usize;
        let entry = reader.take(size)?;
        let mut data = Reader::new(entry.get(ENTRY_HEADER_LEN..)?);
        if let Some(info) = app_info(&mut data, &keys) {
            apps.insert(app_id, info);
        }
    }
    Some(apps)
}

/// Pulls `appinfo.common.name` and `appinfo.common.type` out of one entry.
fn app_info<'a>(data: &mut Reader<'a>, keys: &Keys<'a>) -> Option<AppInfo> {
    let root = read_object(data, keys)?;
    let common = root.object("appinfo")?.object("common")?;
    Some(AppInfo {
        name: common.string("name")?.to_owned(),
        kind: common.string("type")?.to_lowercase(),
    })
}

enum Keys<'a> {
    Table(Vec<&'a str>),
    Inline,
}

fn string_table(bytes: &[u8]) -> Option<Vec<&str>> {
    let mut reader = Reader::new(bytes);
    let count = reader.u32()?;
    (0..count).map(|_| reader.cstr()).collect()
}

// Binary KeyValues value types.
const TYPE_OBJECT: u8 = 0x00;
const TYPE_STRING: u8 = 0x01;
const TYPE_INT32: u8 = 0x02;
const TYPE_FLOAT32: u8 = 0x03;
const TYPE_POINTER: u8 = 0x04;
const TYPE_COLOR: u8 = 0x06;
const TYPE_UINT64: u8 = 0x07;
const TYPE_END: u8 = 0x08;
const TYPE_INT64: u8 = 0x0A;

/// A KeyValues object, keeping only what Avalon reads: strings and nested objects.
#[derive(Default)]
struct Object<'a> {
    entries: Vec<(&'a str, Value<'a>)>,
}

enum Value<'a> {
    Object(Object<'a>),
    String(&'a str),
}

impl<'a> Object<'a> {
    fn get(&self, key: &str) -> Option<&Value<'a>> {
        self.entries.iter().find(|(k, _)| *k == key).map(|(_, v)| v)
    }

    fn object(&self, key: &str) -> Option<&Object<'a>> {
        match self.get(key)? {
            Value::Object(object) => Some(object),
            Value::String(_) => None,
        }
    }

    fn string(&self, key: &str) -> Option<&'a str> {
        match self.get(key)? {
            Value::String(string) => Some(string),
            Value::Object(_) => None,
        }
    }
}

fn read_object<'a>(data: &mut Reader<'a>, keys: &Keys<'a>) -> Option<Object<'a>> {
    let mut object = Object::default();
    loop {
        let kind = data.u8()?;
        if kind == TYPE_END {
            return Some(object);
        }
        let key = match keys {
            Keys::Table(table) => *table.get(data.u32()? as usize)?,
            Keys::Inline => data.cstr()?,
        };
        match kind {
            TYPE_OBJECT => object
                .entries
                .push((key, Value::Object(read_object(data, keys)?))),
            TYPE_STRING => object.entries.push((key, Value::String(data.cstr()?))),
            TYPE_INT32 | TYPE_FLOAT32 | TYPE_POINTER | TYPE_COLOR => _ = data.take(4)?,
            TYPE_UINT64 | TYPE_INT64 => _ = data.take(8)?,
            _ => return None,
        }
    }
}

/// Little-endian cursor; every read returns `None` past the end.
struct Reader<'a> {
    bytes: &'a [u8],
}

impl<'a> Reader<'a> {
    fn new(bytes: &'a [u8]) -> Self {
        Self { bytes }
    }

    fn take(&mut self, len: usize) -> Option<&'a [u8]> {
        let (head, rest) = self.bytes.split_at_checked(len)?;
        self.bytes = rest;
        Some(head)
    }

    fn u8(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }

    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }

    fn i64(&mut self) -> Option<i64> {
        Some(i64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }

    /// NUL-terminated UTF-8 string.
    fn cstr(&mut self) -> Option<&'a str> {
        let end = self.bytes.iter().position(|&b| b == 0)?;
        let text = std::str::from_utf8(self.take(end)?).ok()?;
        self.take(1)?;
        Some(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Builds a v29 file holding the given (app id, name, type) entries.
    fn v29(apps: &[(u32, &str, &str)]) -> Vec<u8> {
        let table = ["appinfo", "common", "name", "type", "appid"];
        let key =
            |name: &str| (table.iter().position(|k| *k == name).unwrap() as u32).to_le_bytes();

        let mut body = Vec::new();
        for &(app_id, name, kind) in apps {
            let mut kv = Vec::new();
            kv.push(TYPE_OBJECT);
            kv.extend(key("appinfo"));
            kv.push(TYPE_INT32);
            kv.extend(key("appid"));
            kv.extend(app_id.to_le_bytes());
            kv.push(TYPE_OBJECT);
            kv.extend(key("common"));
            for (k, v) in [("name", name), ("type", kind)] {
                kv.push(TYPE_STRING);
                kv.extend(key(k));
                kv.extend(v.as_bytes());
                kv.push(0);
            }
            kv.extend([TYPE_END, TYPE_END, TYPE_END]);

            body.extend(app_id.to_le_bytes());
            body.extend(((ENTRY_HEADER_LEN + kv.len()) as u32).to_le_bytes());
            body.extend([0; ENTRY_HEADER_LEN]);
            body.extend(kv);
        }
        body.extend(0u32.to_le_bytes());

        let header_len = 16;
        let mut file = Vec::new();
        file.extend(MAGIC_V29.to_le_bytes());
        file.extend(1u32.to_le_bytes());
        file.extend(((header_len + body.len()) as i64).to_le_bytes());
        file.extend(body);
        file.extend((table.len() as u32).to_le_bytes());
        for k in table {
            file.extend(k.as_bytes());
            file.push(0);
        }
        file
    }

    #[test]
    fn reads_names_and_types() {
        let apps = parse(&v29(&[
            (10, "Counter-Strike", "Game"),
            (228980, "Redist", "Tool"),
        ]))
        .unwrap();
        assert_eq!(
            apps[&10],
            AppInfo {
                name: "Counter-Strike".into(),
                kind: "game".into()
            }
        );
        assert!(apps[&10].is_game());
        assert!(!apps[&228980].is_game());
    }

    #[test]
    fn rejects_unknown_formats() {
        assert!(parse(&[0; 16]).is_none());
    }
}
