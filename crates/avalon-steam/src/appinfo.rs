//! Reader for the Steam client's binary app database: `appcache/appinfo.vdf`,
//! or, since the client of December 2026, the files in `appcache/appinfo/`,
//! each with some of the apps.
//!
//! It holds metadata (name, type, ...) for every app the client knows about,
//! which is how owned games that are not installed get their names. The one file:
//!
//! ```text
//! header   magic u32, universe u32, [v29: string table offset i64]
//! entry    app_id u32 (0 ends the list), size u32, then `size` bytes:
//!          state u32, last_updated u32, pics_token u64, sha1 [20],
//!          change_number u32, binary_sha1 [20], binary KeyValues
//! v29      KeyValues keys are u32 indices into a string table at the end
//! v28      KeyValues keys are inline NUL-terminated strings
//! ```
//!
//! One of the many (v2a), whose KeyValues keys are indices into its string table:
//!
//! ```text
//! header   magic u32, universe u32, number of this file u32, of files u32,
//!          apps u32, index size u32, strings u32, strings size u32,
//!          data size u32, checksum u64
//! index    for each app [80]: app_id u32, offset u32 and size u32 in the data, ...
//! strings  NUL-terminated
//! data     for each app: binary_sha1 [20], binary KeyValues
//! ```

use std::{collections::HashMap, fs, path::Path, sync::Arc};

use crate::{alone, kept::Kept};

const MAGIC_V28: u32 = 0x0756_4428;
const MAGIC_V29: u32 = 0x0756_4429;
const MAGIC_V2A: u32 = 0x0756_442A;

/// Bytes between an entry's size field and its KeyValues data.
const ENTRY_HEADER_LEN: usize = 4 + 4 + 8 + 20 + 4 + 20;

/// v2a: an app in the index, and the bytes before its KeyValues data.
const INDEX_ENTRY_LEN: usize = 80;
const SHA1_LEN: usize = 20;

/// Apps by their id.
pub type Apps = HashMap<u32, AppInfo>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppInfo {
    pub name: String,
    /// Steam's app type, lowercased: `game`, `dlc`, `tool`, `application`, `music`, ...
    pub kind: String,
    /// It is played alone, or with others in the same room (alone.rs).
    pub alone: bool,
}

impl AppInfo {
    pub fn is_game(&self) -> bool {
        self.kind == "game"
    }
}

/// Name and type of every app in the database under `appcache` that has both;
/// none when it cannot be read.
pub fn read(appcache: &Path, kept: &Kept<Arc<Apps>>) -> Arc<Apps> {
    let parsed = |path: &Path| Some(Arc::new(parse(&fs::read(path).ok()?)?));
    let mut apps = Apps::new();
    for file in fs::read_dir(appcache.join("appinfo"))
        .into_iter()
        .flatten()
        .flatten()
    {
        // One Steam is just writing is still what it was the last time.
        let some = kept
            .listed(&file, parsed)
            .or_else(|| kept.last(&file.path()));
        apps.extend(
            some.iter()
                .flat_map(|some| some.iter())
                .map(|(id, info)| (*id, info.clone())),
        );
    }
    if !apps.is_empty() {
        return Arc::new(apps);
    }
    let whole = appcache.join("appinfo.vdf");
    kept.get(&whole, parsed)
        .or_else(|| kept.last(&whole))
        .unwrap_or_default()
}

fn parse(bytes: &[u8]) -> Option<Apps> {
    let mut reader = Reader::new(bytes);
    let keys = match reader.u32()? {
        MAGIC_V2A => return parse_part(reader),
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

/// The rest of a v2a file, after its magic.
fn parse_part(mut reader: Reader) -> Option<Apps> {
    reader.take(4 * 3)?; // universe, number of this file, of files
    let count = reader.u32()? as usize;
    let index_len = reader.u32()? as usize;
    reader.u32()?; // number of strings
    let strings_len = reader.u32()? as usize;
    let data_len = reader.u32()? as usize;
    reader.take(8)?; // checksum
    if index_len != count.checked_mul(INDEX_ENTRY_LEN)? {
        return None;
    }
    let index = reader.take(index_len)?;
    let mut strings = Reader::new(reader.take(strings_len)?);
    let mut table = Vec::new();
    while !strings.bytes.is_empty() {
        table.push(strings.cstr()?);
    }
    let keys = Keys::Table(table);
    let data = reader.take(data_len)?;

    let mut apps = Apps::new();
    for entry in index.chunks_exact(INDEX_ENTRY_LEN) {
        let mut entry = Reader::new(entry);
        let app_id = entry.u32()?;
        let offset = entry.u32()? as usize;
        let size = entry.u32()? as usize;
        let of_it = data.get(offset..offset.checked_add(size)?)?;
        if let Some(info) = app_info(&mut Reader::new(of_it.get(SHA1_LEN..)?), &keys) {
            apps.insert(app_id, info);
        }
    }
    Some(apps)
}

/// Pulls the name, the type and how it is played out of one entry's `appinfo.common`.
fn app_info<'a>(data: &mut Reader<'a>, keys: &Keys<'a>) -> Option<AppInfo> {
    let root = read_object(data, keys)?;
    let common = root.object("appinfo")?.object("common")?;
    Some(AppInfo {
        name: common.string("name")?.to_owned(),
        kind: common.string("type")?.to_lowercase(),
        alone: alone::by_categories(&categories(common)),
    })
}

/// What its store page lists: `category_2`, `category_22`...
fn categories(common: &Object) -> Vec<u32> {
    common
        .object("category")
        .into_iter()
        .flat_map(|list| &list.entries)
        .filter(|(_, value)| matches!(value, Value::Set))
        .filter_map(|(key, _)| key.strip_prefix("category_")?.parse().ok())
        .collect()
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

/// A KeyValues object, keeping only what Avalon reads: strings, nested
/// objects, and which numbers are not zero.
#[derive(Default)]
struct Object<'a> {
    entries: Vec<(&'a str, Value<'a>)>,
}

enum Value<'a> {
    Object(Object<'a>),
    String(&'a str),
    /// A number other than zero.
    Set,
}

impl<'a> Object<'a> {
    fn get(&self, key: &str) -> Option<&Value<'a>> {
        self.entries.iter().find(|(k, _)| *k == key).map(|(_, v)| v)
    }

    fn object(&self, key: &str) -> Option<&Object<'a>> {
        match self.get(key)? {
            Value::Object(object) => Some(object),
            _ => None,
        }
    }

    fn string(&self, key: &str) -> Option<&'a str> {
        match self.get(key)? {
            Value::String(string) => Some(string),
            _ => None,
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
            TYPE_INT32 => {
                if data.u32()? != 0 {
                    object.entries.push((key, Value::Set));
                }
            }
            TYPE_FLOAT32 | TYPE_POINTER | TYPE_COLOR => _ = data.take(4)?,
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
        let table = [
            "appinfo",
            "common",
            "name",
            "type",
            "appid",
            "category",
            "category_2",
            "category_36",
        ];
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
            // Played alone; the zero says it is not played online.
            kv.push(TYPE_OBJECT);
            kv.extend(key("category"));
            for (k, v) in [("category_2", 1u32), ("category_36", 0)] {
                kv.push(TYPE_INT32);
                kv.extend(key(k));
                kv.extend(v.to_le_bytes());
            }
            kv.extend([TYPE_END, TYPE_END, TYPE_END, TYPE_END]);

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
                kind: "game".into(),
                alone: true,
            }
        );
        assert!(apps[&10].is_game());
        assert!(!apps[&228980].is_game());
    }

    /// Builds a v2a file holding the given (app id, name, type) entries.
    fn v2a(apps: &[(u32, &str, &str)]) -> Vec<u8> {
        let strings = b"appinfo\0common\0name\0type\0";
        let (mut index, mut data) = (Vec::new(), Vec::new());
        for &(app_id, name, kind) in apps {
            let offset = data.len();
            data.extend([7; SHA1_LEN]);
            for key in [0u32, 1] {
                data.push(TYPE_OBJECT);
                data.extend(key.to_le_bytes());
            }
            for (key, value) in [(2u32, name), (3, kind)] {
                data.push(TYPE_STRING);
                data.extend(key.to_le_bytes());
                data.extend(value.as_bytes());
                data.push(0);
            }
            data.extend([TYPE_END; 3]);
            for number in [app_id as usize, offset, data.len() - offset] {
                index.extend((number as u32).to_le_bytes());
            }
            index.extend([0; INDEX_ENTRY_LEN - 12]);
        }
        let sizes = [apps.len(), index.len(), 4, strings.len(), data.len(), 0, 0];
        let mut file = Vec::new();
        for number in [MAGIC_V2A, 1, 0, 256]
            .into_iter()
            .chain(sizes.map(|size| size as u32))
        {
            file.extend(number.to_le_bytes());
        }
        [&file[..], &index, strings, &data].concat()
    }

    #[test]
    fn reads_a_database_in_many_files() {
        let root = std::env::temp_dir().join(format!("avalon-appinfo-{}", std::process::id()));
        let dir = root.join("appinfo");
        fs::create_dir_all(&dir).unwrap();
        fs::write(root.join("appinfo.vdf"), v29(&[(1, "Left over", "Game")])).unwrap();
        let kept = Kept::default();
        assert_eq!(read(&root, &kept)[&1].name, "Left over");

        fs::write(
            dir.join("appinfo_00.vdf"),
            v2a(&[(10, "Counter-Strike", "Game"), (5, "Redist", "Tool")]),
        )
        .unwrap();
        fs::write(
            dir.join("appinfo_01.vdf"),
            v2a(&[(70, "Half-Life", "Game")]),
        )
        .unwrap();
        fs::write(dir.join("appinfo_02.vdf"), v2a(&[])).unwrap();
        let apps = read(&root, &kept);
        assert_eq!(apps.len(), 3);
        assert_eq!(apps[&10].name, "Counter-Strike");
        assert!(apps[&70].is_game() && !apps[&5].is_game());

        // Half written, it is what it was.
        fs::write(
            dir.join("appinfo_01.vdf"),
            &v2a(&[(70, "Half-Life", "Game")])[..60],
        )
        .unwrap();
        assert_eq!(read(&root, &kept), apps);
        fs::remove_dir_all(&root).unwrap();
    }

    #[test]
    fn rejects_unknown_formats() {
        assert!(parse(&[0; 16]).is_none());
    }
}
