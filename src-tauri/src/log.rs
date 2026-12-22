//! What went wrong, written down as it happens, so that it can be looked into
//! afterwards: a file for this run and one for the run before it (the one that
//! broke, if avalon had to be started again). Only what failed is written, and
//! when avalon and the games began and ended. `save_report` puts the two on
//! the desktop as one text; nothing is ever sent anywhere.

use std::{
    fs::{self, File},
    io::Write,
    path::{Path, PathBuf},
    sync::{Mutex, OnceLock, PoisonError},
    time::{SystemTime, UNIX_EPOCH},
};

use avalon_core::calendar;
use tauri::{AppHandle, Manager};

use crate::commands::{CommandError, CommandResult};

const NOW: &str = "now.log";
const BEFORE: &str = "before.log";
/// The last line of a run that ended as it should.
const CLOSED: &str = "avalon closed";
/// Something that fails over and over does not fill the disk.
const MOST_LINES: usize = 2000;
const LONGEST: usize = 2000;

struct Log {
    file: File,
    lines: usize,
    /// The last thing written, and how many times it has come again since.
    last: String,
    again: usize,
}

static LOG: OnceLock<Mutex<Log>> = OnceLock::new();

/// A new file for this run; the last one's is kept beside it. From here on
/// avalon's own failures (panics) are written down too.
pub fn begin(dir: &Path) {
    let _ = fs::create_dir_all(dir);
    let _ = fs::rename(dir.join(NOW), dir.join(BEFORE));
    let Ok(file) = File::create(dir.join(NOW)) else {
        return;
    };
    let log = Log {
        file,
        lines: 0,
        last: String::new(),
        again: 0,
    };
    if LOG.set(Mutex::new(log)).is_err() {
        return;
    }
    note("avalon", concat!("started, ", env!("CARGO_PKG_VERSION")));
    let before = fs::read_to_string(dir.join(BEFORE));
    if before.is_ok_and(|before| !before.trim_end().ends_with(CLOSED)) {
        note("avalon", "the last time it did not close by itself");
    }
    let usual = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic| {
        // Never waits: the panic may have come while something was being written.
        if let Some(mut log) = LOG.get().and_then(|log| log.try_lock().ok()) {
            log.write(&format!("panic: {panic}"));
        }
        usual(panic);
    }));
}

/// avalon is closing as it should.
pub fn end() {
    if let Some(log) = LOG.get() {
        log.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .write(CLOSED);
    }
}

/// Writes down that `what` happened in `place`.
pub fn note(place: &str, what: impl std::fmt::Display) {
    if let Some(log) = LOG.get() {
        log.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .write(&format!("{place}: {what}"));
    }
}

impl Log {
    fn write(&mut self, line: &str) {
        if line == self.last {
            self.again += 1;
            return;
        }
        if self.lines >= MOST_LINES && line != CLOSED {
            return;
        }
        let time = written(now());
        if self.again > 0 {
            let _ = writeln!(self.file, "{time}  ...and {} times more", self.again);
        }
        // Straight to the file: whatever comes next, this is there.
        let short: String = line.chars().take(LONGEST).collect();
        let _ = writeln!(self.file, "{time}  {}", short.replace('\n', "\n    "));
        self.lines += 1;
        self.last = line.to_owned();
        self.again = 0;
    }
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}

/// Unix seconds as a date and a time, UTC.
fn written(time: u64) -> String {
    let (year, month, date) = calendar((time / 86_400) as i64);
    let (hour, minute, second) = (time / 3600 % 24, time / 60 % 60, time % 60);
    format!("{year:04}-{month:02}-{date:02} {hour:02}:{minute:02}:{second:02}")
}

/// Something failed in the interface.
#[tauri::command]
pub fn note_failure(window: tauri::WebviewWindow, what: String) {
    note(&format!("interface ({})", window.label()), what);
}

/// Puts what was written down on the desktop as one text file, for the user to
/// send along. `when` is the time here, for its name; `about` is what the
/// interface knows of this computer and of avalon's settings. Returns the
/// file's name.
#[tauri::command(async)]
pub fn save_report(app: AppHandle, when: String, about: String) -> CommandResult<String> {
    let failed =
        |what: String| CommandError::from(format!("the report could not be saved: {what}"));
    let paths = app.path();
    let dir = paths.app_log_dir().map_err(|e| failed(e.to_string()))?;
    let read =
        |name: &str| fs::read_to_string(dir.join(name)).unwrap_or_else(|_| "nothing\n".into());

    let mut report = format!(
        "avalon {} on {} ({})\nweb engine {}\n{about}\n",
        env!("CARGO_PKG_VERSION"),
        system(),
        std::env::consts::ARCH,
        tauri::webview_version().unwrap_or_else(|_| "unknown".into()),
    );
    #[cfg(feature = "addons")]
    {
        report += &format!("addons: {}\n", crate::addons::names(&app));
    }
    report += &format!(
        "\nThis time (the times are UTC, now it is {}):\n{}\nThe time before:\n{}",
        written(now()),
        read(NOW),
        read(BEFORE)
    );
    // Whose computer it is does not have to be known.
    if let Ok(home) = paths.home_dir() {
        report = without_home(&report, &home.to_string_lossy());
    }

    let folder: PathBuf = paths
        .desktop_dir()
        .ok()
        .filter(|desktop| desktop.is_dir())
        .or_else(|| paths.home_dir().ok())
        .ok_or_else(|| failed("there is no folder for it".into()))?;
    let when: String = when
        .chars()
        .filter(|c| c.is_ascii_digit() || matches!(c, ' ' | '-'))
        .collect();
    let name = format!("avalon report {when}.txt");
    fs::write(folder.join(&name), report).map_err(|e| failed(e.to_string()))?;
    Ok(name)
}

/// The user's folder as `~`, however its path is written.
fn without_home(text: &str, home: &str) -> String {
    if home.len() < 4 {
        return text.to_owned();
    }
    text.replace(&home.replace('\\', "\\\\"), "~")
        .replace(home, "~")
        .replace(&home.replace('\\', "/"), "~")
}

#[cfg(windows)]
fn system() -> String {
    use windows::{
        Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW},
        core::{HSTRING, w},
    };
    let read = |name: &str| {
        let mut text = [0_u16; 128];
        let mut size = size_of_val(&text) as u32;
        // SAFETY: the buffer is as large as it is said to be.
        unsafe {
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                w!("SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion"),
                &HSTRING::from(name),
                RRF_RT_REG_SZ,
                None,
                Some(text.as_mut_ptr().cast()),
                Some(&mut size),
            )
        }
        .ok()
        .ok()?;
        let end = text.iter().position(|&unit| unit == 0)?;
        String::from_utf16(&text[..end]).ok()
    };
    format!(
        "Windows {}, build {}",
        read("DisplayVersion").unwrap_or_default(),
        read("CurrentBuild").unwrap_or_default()
    )
}

#[cfg(not(windows))]
fn system() -> String {
    let release = fs::read_to_string("/etc/os-release").unwrap_or_default();
    release
        .lines()
        .find_map(|line| line.strip_prefix("PRETTY_NAME="))
        .map_or_else(
            || std::env::consts::OS.to_owned(),
            |name| name.trim_matches('"').to_owned(),
        )
}

/// Has the web engine say when a part of it fails: the page would only go blank.
#[cfg(windows)]
pub fn watch(window: &tauri::WebviewWindow) {
    use webview2_com::ProcessFailedEventHandler;

    let watched = window.with_webview(|webview| {
        let handler = ProcessFailedEventHandler::create(Box::new(|_, args| {
            if let Some(args) = args {
                let mut kind = Default::default();
                // SAFETY: called on the thread the engine called on.
                unsafe { args.ProcessFailedKind(&mut kind) }?;
                note(
                    "web engine",
                    format!("a process failed: {}", process(kind.0)),
                );
            }
            Ok(())
        }));
        let mut token = 0;
        // SAFETY: this runs on the thread the window lives on.
        let _ = unsafe {
            webview
                .controller()
                .CoreWebView2()
                .and_then(|view| view.add_ProcessFailed(&handler, &mut token))
        };
    });
    if let Err(error) = watched {
        note("web engine", error);
    }
}

/// `COREWEBVIEW2_PROCESS_FAILED_KIND` in words.
#[cfg(windows)]
fn process(kind: i32) -> String {
    match kind {
        0 => "the browser itself".into(),
        1 => "a page's".into(),
        2 => "a page's does not answer".into(),
        6 => "the graphics card's".into(),
        other => format!("number {other}"),
    }
}

#[cfg(not(windows))]
pub fn watch(_window: &tauri::WebviewWindow) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times_are_written_as_dates() {
        assert_eq!(written(0), "1970-01-01 00:00:00");
        assert_eq!(written(1_797_981_863), "2026-12-22 23:24:23");
    }

    #[test]
    fn the_users_folder_is_left_out() {
        let text = r"C:\Users\ana\a.txt C:\\Users\\ana\\b.txt C:/Users/ana/c.txt D:\ana";
        assert_eq!(
            without_home(text, r"C:\Users\ana"),
            r"~\a.txt ~\\b.txt ~/c.txt D:\ana"
        );
    }
}
