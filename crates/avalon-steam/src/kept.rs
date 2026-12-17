//! What was made of Steam's files, kept in memory: a file is read again only
//! once it has changed. The library is asked for often (every time avalon
//! comes back to the front), and hardly any of these files change in between.

use std::{
    collections::HashMap,
    fs::{self, Metadata},
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
    time::SystemTime,
};

/// Tells one state of a file from another.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Stamp {
    modified: SystemTime,
    size: u64,
}

/// What was made of each file.
pub struct Kept<T>(Mutex<HashMap<PathBuf, (Stamp, T)>>);

impl<T> Default for Kept<T> {
    fn default() -> Self {
        Self(Mutex::default())
    }
}

impl<T: Clone> Kept<T> {
    /// What `read` makes of the file at `path`, read only if it has changed
    /// since the last time. A file that could not be read (Steam may be just
    /// writing it) is never kept: the next time tries again.
    pub fn get(&self, path: &Path, read: impl FnOnce(&Path) -> Option<T>) -> Option<T> {
        self.stamped(path, fs::metadata(path).ok(), read)
    }

    /// The same for a file just listed, whose metadata came with the listing.
    pub fn listed(&self, file: &fs::DirEntry, read: impl FnOnce(&Path) -> Option<T>) -> Option<T> {
        self.stamped(&file.path(), file.metadata().ok(), read)
    }

    /// What was made of the file at `path` when it was last read, whatever became of it since.
    pub fn last(&self, path: &Path) -> Option<T> {
        let kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        kept.get(path).map(|(_, made)| made.clone())
    }

    fn stamped(
        &self,
        path: &Path,
        metadata: Option<Metadata>,
        read: impl FnOnce(&Path) -> Option<T>,
    ) -> Option<T> {
        // Taken before reading: a file that changes meanwhile is read again next time.
        let stamp = metadata.and_then(|metadata| {
            Some(Stamp {
                modified: metadata.modified().ok()?,
                size: metadata.len(),
            })
        });
        // Held while reading, so two who ask at once have it read once.
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some((then, made)) = kept.get(path)
            && Some(*then) == stamp
        {
            return Some(made.clone());
        }
        let made = read(path)?;
        if let Some(stamp) = stamp {
            kept.insert(path.to_path_buf(), (stamp, made.clone()));
        }
        Some(made)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_file_again_only_once_it_has_changed() {
        let path = std::env::temp_dir().join(format!("avalon-kept-{}", std::process::id()));
        let kept = Kept::default();
        let text = || kept.get(&path, |path| fs::read_to_string(path).ok());
        let unread = || kept.get(&path, |_| panic!("read again"));

        assert_eq!(text(), None);
        fs::write(&path, "one").unwrap();
        assert_eq!(text().as_deref(), Some("one"));
        assert_eq!(unread().as_deref(), Some("one"));
        fs::write(&path, "three").unwrap();
        assert_eq!(text().as_deref(), Some("three"));

        fs::remove_file(&path).unwrap();
        assert_eq!(text(), None);
    }
}
