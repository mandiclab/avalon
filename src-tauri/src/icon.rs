//! avalon's icon on its window, for the taskbar and Alt+Tab.
//!
//! Tauri gives the window the largest picture there is, and Windows shrinks it:
//! the one with light and reflections, a blur when it is small. The program
//! itself carries one for each size, the small ones drawn flat, so the window
//! takes those.

use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, WPARAM},
        System::LibraryLoader::GetModuleHandleW,
        UI::WindowsAndMessaging::{
            GetSystemMetrics, ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_DEFAULTCOLOR, LoadImageW,
            SM_CXICON, SM_CXSMICON, SendMessageW, WM_SETICON,
        },
    },
    core::{PCWSTR, Result},
};

/// Where Tauri's build puts the icon in the program.
const OWN: PCWSTR = PCWSTR(32512 as *const u16);

/// Gives a window avalon's icon, in the two sizes Windows asks for.
pub fn wear(window: HWND) -> Result<()> {
    for (kind, size) in [(ICON_SMALL, SM_CXSMICON), (ICON_BIG, SM_CXICON)] {
        // SAFETY: the picture is the window's for as long as avalon runs, so nobody destroys it.
        unsafe {
            let size = GetSystemMetrics(size);
            let program = GetModuleHandleW(None)?;
            let icon = LoadImageW(
                Some(program.into()),
                OWN,
                IMAGE_ICON,
                size,
                size,
                LR_DEFAULTCOLOR,
            )?;
            SendMessageW(
                window,
                WM_SETICON,
                Some(WPARAM(kind as usize)),
                Some(LPARAM(icon.0 as isize)),
            );
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use windows::{
        Win32::UI::WindowsAndMessaging::{
            CreateWindowExW, DestroyWindow, WINDOW_EX_STYLE, WM_GETICON, WS_POPUP,
        },
        core::w,
    };

    use super::*;

    #[test]
    fn a_window_wears_both() {
        // SAFETY: a plain window of our own, never shown.
        unsafe {
            let plain = WINDOW_EX_STYLE(0);
            let window = CreateWindowExW(
                plain,
                w!("STATIC"),
                None,
                WS_POPUP,
                0,
                0,
                9,
                9,
                None,
                None,
                None,
                None,
            )
            .unwrap();
            wear(window).unwrap();
            let worn =
                |kind: u32| SendMessageW(window, WM_GETICON, Some(WPARAM(kind as usize)), None);
            assert_ne!(worn(ICON_SMALL).0, 0);
            assert_ne!(worn(ICON_BIG).0, 0);
            assert_ne!(worn(ICON_SMALL).0, worn(ICON_BIG).0);
            let _ = DestroyWindow(window);
        }
    }
}
