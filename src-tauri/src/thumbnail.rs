//! Small pictures of videos (and of pictures too large to show by the dozen),
//! as Windows itself makes them for its folders.

use std::{io, path::Path};

/// How large the longer side is, in pixels.
#[cfg(windows)]
const SIDE: i32 = 480;

/// Makes one of `file` and writes it to `to`, a PNG.
#[cfg(windows)]
pub fn make(file: &Path, to: &Path) -> io::Result<()> {
    use std::fs;

    use windows::{
        Win32::{
            Foundation::SIZE,
            Graphics::Gdi::{
                BI_RGB, BITMAP, BITMAPINFO, BITMAPINFOHEADER, CreateCompatibleDC, DIB_RGB_COLORS,
                DeleteDC, DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC,
            },
            System::Com::{COINIT_MULTITHREADED, CoInitializeEx, CoUninitialize},
            UI::Shell::{
                IShellItemImageFactory, SHCreateItemFromParsingName, SIIGBF_BIGGERSIZEOK,
                SIIGBF_THUMBNAILONLY,
            },
        },
        core::HSTRING,
    };

    struct Com(bool);
    impl Drop for Com {
        fn drop(&mut self) {
            if self.0 {
                // SAFETY: undoes the one call below, on the same thread.
                unsafe { CoUninitialize() };
            }
        }
    }

    // SAFETY: everything taken from the system is given back, and the buffer is
    // as large as the picture it is asked for.
    let (width, height, pixels) = unsafe {
        let _com = Com(CoInitializeEx(None, COINIT_MULTITHREADED).is_ok());
        let path = HSTRING::from(file.to_string_lossy().replace('/', "\\"));
        let item: IShellItemImageFactory = SHCreateItemFromParsingName(&path, None)?;
        let size = SIZE { cx: SIDE, cy: SIDE };
        let bitmap = item.GetImage(size, SIIGBF_THUMBNAILONLY | SIIGBF_BIGGERSIZEOK)?;
        let mut about = BITMAP::default();
        GetObjectW(
            bitmap.into(),
            size_of::<BITMAP>() as i32,
            Some((&raw mut about).cast()),
        );
        let (width, height) = (about.bmWidth, about.bmHeight.abs());
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                // The top row first.
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut pixels = vec![0_u8; (width * height * 4) as usize];
        let screen = GetDC(None);
        let memory = CreateCompatibleDC(Some(screen));
        let rows = GetDIBits(
            memory,
            bitmap,
            0,
            height as u32,
            Some(pixels.as_mut_ptr().cast()),
            &mut info,
            DIB_RGB_COLORS,
        );
        let _ = DeleteDC(memory);
        ReleaseDC(None, screen);
        let _ = DeleteObject(bitmap.into());
        if rows == 0 || width == 0 {
            return Err(io::Error::other("no picture"));
        }
        (width as u32, height as u32, pixels)
    };

    // Windows has blue first, and a fourth byte that says nothing.
    let mut rgb = Vec::with_capacity(pixels.len() / 4 * 3);
    for [blue, green, red, _] in pixels.as_chunks().0 {
        rgb.extend([red, green, blue]);
    }
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, width, height);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_compression(png::Compression::Fast);
    encoder
        .write_header()
        .and_then(|mut writer| writer.write_image_data(&rgb))
        .map_err(io::Error::other)?;
    let tmp = to.with_extension("tmp");
    fs::write(&tmp, bytes)?;
    fs::rename(tmp, to)
}

#[cfg(not(windows))]
pub fn make(_file: &Path, _to: &Path) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}
