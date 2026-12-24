//! Where a page is drawn. It is given no window of its own but a place in the
//! frame's picture: only a page held so takes what is scrolled as the system
//! gives it, one movement from its beginning to its end. Through DevTools every
//! step was a scroll by itself, let go of at once: shelves that snap pulled back
//! against each, and at the end of a page it sprang to and fro.

use windows::{
    Win32::{
        Foundation::HWND,
        Graphics::DirectComposition::{
            DCompositionCreateDevice2, IDCompositionDevice, IDCompositionTarget,
            IDCompositionVisual,
        },
    },
    core::{IUnknown, Result},
};

/// The frame's picture, with the one page that is on top in it.
pub struct Stage {
    device: IDCompositionDevice,
    /// Held: the picture goes with it.
    _target: IDCompositionTarget,
    root: IDCompositionVisual,
}

impl Stage {
    pub fn new(frame: HWND) -> Result<Self> {
        // SAFETY: the frame is there, and this is the thread it lives on.
        unsafe {
            let device: IDCompositionDevice = DCompositionCreateDevice2(None::<&IUnknown>)?;
            let target = device.CreateTargetForHwnd(frame, true)?;
            let root = device.CreateVisual()?;
            target.SetRoot(&root)?;
            device.Commit()?;
            Ok(Self {
                device,
                _target: target,
                root,
            })
        }
    }

    /// A spot for one more page; nothing of it is seen yet.
    pub fn spot(&self) -> Result<IDCompositionVisual> {
        // SAFETY: the device is there for as long as this is.
        unsafe { self.device.CreateVisual() }
    }

    /// This page alone is seen, `top` down the frame.
    pub fn show(&self, spot: &IDCompositionVisual, top: i32) -> Result<()> {
        // SAFETY: the spot was made by this very device.
        unsafe {
            self.root.RemoveAllVisuals()?;
            spot.SetOffsetY2(top as f32)?;
            self.root.AddVisual(spot, true, None)?;
            self.device.Commit()
        }
    }
}
