//! Windows stops a program for as long as whoever asked keeps hold of it, and
//! has it go on by itself when that one is gone, crashed or not. Before
//! Windows 11 it had to be told both times.

use std::{ffi::c_void, ptr};

use avalon_core::GameId;
use windows::Win32::{
    Foundation::{CloseHandle, HANDLE},
    System::Threading::{
        OpenProcess, PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_INFORMATION,
        PROCESS_SUSPEND_RESUME,
    },
};

type Hold = unsafe extern "system" fn(*mut HANDLE, u32, *const c_void, HANDLE, u64) -> i32;
type Change = unsafe extern "system" fn(HANDLE, HANDLE, u32, *const c_void, usize, u64) -> i32;
type Whole = unsafe extern "system" fn(HANDLE) -> i32;

pub struct Stopped {
    process: HANDLE,
    /// Windows 11's own hold on it.
    hold: Option<HANDLE>,
}

// SAFETY: the handles are this program's, good on every thread.
unsafe impl Send for Stopped {}

pub fn stop(_id: &GameId, process: u32) -> Result<Stopped, String> {
    if process == 0 {
        return Err("its window was not found".to_owned());
    }
    // SAFETY: the handle is closed again when the game goes on.
    let process = unsafe {
        OpenProcess(
            PROCESS_SUSPEND_RESUME | PROCESS_SET_INFORMATION | PROCESS_QUERY_LIMITED_INFORMATION,
            false,
            process,
        )
    }
    .map_err(|error| error.message())?;
    let mut stopped = Stopped {
        process,
        hold: None,
    };
    if stopped.hold() || told(process, b"NtSuspendProcess\0") {
        Ok(stopped)
    } else {
        // Nothing was stopped: only the handle is let go of.
        stopped.close();
        std::mem::forget(stopped);
        Err("Windows does not allow it".to_owned())
    }
}

impl Stopped {
    /// Windows 11's way; false where there is none.
    fn hold(&mut self) -> bool {
        const ALL_ACCESS: u32 = 0x001f_0001;
        const SUSPEND: u32 = 0;
        // SAFETY: the types are those of ntdll's functions of these names, and
        // `hold` is a place for the handle.
        unsafe {
            let Some(ntdll) = ntdll() else { return false };
            let (Ok(begin), Ok(change)) = (
                ntdll.get::<Hold>(b"NtCreateProcessStateChange\0"),
                ntdll.get::<Change>(b"NtChangeProcessState\0"),
            ) else {
                return false;
            };
            let mut hold = HANDLE::default();
            if begin(&mut hold, ALL_ACCESS, ptr::null(), self.process, 0) < 0 {
                return false;
            }
            if change(hold, self.process, SUSPEND, ptr::null(), 0, 0) < 0 {
                let _ = CloseHandle(hold);
                return false;
            }
            self.hold = Some(hold);
            true
        }
    }

    fn close(&self) {
        // SAFETY: closed once, by whoever lets go of it.
        unsafe {
            let _ = CloseHandle(self.process);
        }
    }
}

impl Drop for Stopped {
    fn drop(&mut self) {
        match self.hold {
            // SAFETY: closed once; with it the program goes on.
            Some(hold) => unsafe {
                let _ = CloseHandle(hold);
            },
            None => {
                told(self.process, b"NtResumeProcess\0");
            }
        }
        self.close();
    }
}

/// Tells a whole program to stop or to go on; false when it was not done.
fn told(process: HANDLE, what: &[u8]) -> bool {
    // SAFETY: the type is that of both of ntdll's functions this is called for.
    unsafe {
        ntdll()
            .and_then(|ntdll| Some(ntdll.get::<Whole>(what).ok()?(process) >= 0))
            .unwrap_or(false)
    }
}

fn ntdll() -> Option<libloading::Library> {
    // SAFETY: it is in every program already; nothing of its is run by this.
    unsafe { libloading::Library::new("ntdll.dll") }.ok()
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        process::{Command, Stdio},
        thread,
        time::Duration,
    };

    use super::*;

    /// A program that writes all the time stands still, and goes on.
    #[test]
    fn a_program_stops_and_goes_on() {
        let file = std::env::temp_dir().join(format!("avalon-pause-{}", std::process::id()));
        let mut program = Command::new("powershell")
            .args(["-NoProfile", "-Command"])
            .arg(format!(
                "for($i=0;$i -lt 400;$i++){{Add-Content '{}' $i;Start-Sleep -Milliseconds 20}}",
                file.display()
            ))
            .stdout(Stdio::null())
            .spawn()
            .unwrap();
        let written = || fs::metadata(&file).map_or(0, |file| file.len());
        let wait = |milliseconds| thread::sleep(Duration::from_millis(milliseconds));
        while written() == 0 {
            wait(50);
        }
        let stopped = stop(&GameId::new("steam", "1"), program.id()).unwrap();
        println!("held by Windows: {}", stopped.hold.is_some());
        wait(100);
        let then = written();
        wait(500);
        assert_eq!(written(), then);
        drop(stopped);
        wait(500);
        assert!(written() > then);
        program.kill().unwrap();
        program.wait().unwrap();
        fs::remove_file(&file).unwrap();
    }
}
