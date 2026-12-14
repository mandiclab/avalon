//! Steam's binary KeyValues, as in `appcache/stats/*.bin`: a tree of named
//! values, each entry a type byte, a NUL-terminated name and its value.

use std::collections::BTreeMap;

/// One value of the tree.
#[derive(Debug, PartialEq)]
pub enum Value {
    Tree(Tree),
    Text(String),
    Int(i64),
    Float(f32),
}

pub type Tree = BTreeMap<String, Value>;

impl Value {
    pub fn tree(&self) -> Option<&Tree> {
        match self {
            Value::Tree(tree) => Some(tree),
            _ => None,
        }
    }

    pub fn text(&self) -> Option<&str> {
        match self {
            Value::Text(text) => Some(text),
            _ => None,
        }
    }

    /// A number, also when it was stored as text ("1").
    pub fn int(&self) -> Option<i64> {
        match self {
            Value::Int(int) => Some(*int),
            Value::Text(text) => text.trim().parse().ok(),
            Value::Float(float) => Some(*float as i64),
            Value::Tree(_) => None,
        }
    }
}

/// The whole tree in `bytes`, or none if it is not well formed.
pub fn parse(bytes: &[u8]) -> Option<Tree> {
    let mut reader = Reader { bytes, at: 0 };
    reader.tree(0)
}

/// Deeper than this, a file is taken as broken rather than recursed into.
const MAX_DEPTH: usize = 64;

struct Reader<'a> {
    bytes: &'a [u8],
    at: usize,
}

impl Reader<'_> {
    fn tree(&mut self, depth: usize) -> Option<Tree> {
        if depth > MAX_DEPTH {
            return None;
        }
        let mut tree = Tree::new();
        loop {
            let Some(&kind) = self.bytes.get(self.at) else {
                // The end of the file closes the outermost tree.
                return (depth == 0).then_some(tree);
            };
            self.at += 1;
            let value = match kind {
                0x08 | 0x0B => return Some(tree),
                0x00 => {
                    let name = self.text()?;
                    (name, Value::Tree(self.tree(depth + 1)?))
                }
                0x01 => (self.text()?, Value::Text(self.text()?)),
                0x02 | 0x04 | 0x06 => (
                    self.text()?,
                    Value::Int(i32::from_le_bytes(self.take()?) as i64),
                ),
                0x03 => (self.text()?, Value::Float(f32::from_le_bytes(self.take()?))),
                0x07 | 0x0A => (self.text()?, Value::Int(i64::from_le_bytes(self.take()?))),
                _ => return None,
            };
            tree.insert(value.0, value.1);
        }
    }

    fn text(&mut self) -> Option<String> {
        let rest = self.bytes.get(self.at..)?;
        let end = rest.iter().position(|&byte| byte == 0)?;
        self.at += end + 1;
        Some(String::from_utf8_lossy(&rest[..end]).into_owned())
    }

    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let bytes = self.bytes.get(self.at..self.at + N)?.try_into().ok()?;
        self.at += N;
        Some(bytes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_nested_values() {
        let mut bytes = Vec::new();
        bytes.extend(b"\x00root\x00");
        bytes.extend(b"\x01name\x00ACH00\x00");
        bytes.extend(b"\x02data\x00");
        bytes.extend(5i32.to_le_bytes());
        bytes.extend(b"\x08\x08");
        let tree = parse(&bytes).unwrap();
        let root = tree["root"].tree().unwrap();
        assert_eq!(root["name"].text(), Some("ACH00"));
        assert_eq!(root["data"].int(), Some(5));
    }

    #[test]
    fn refuses_cut_off_files() {
        assert!(parse(b"\x00root\x00\x02data\x00\x01").is_none());
    }
}
