// SPDX-License-Identifier: LGPL-2.1-or-later
//! Owned Windows print dialog and one-page raster output.
use windows::{core::w, Win32::{Foundation::{GlobalFree, HWND}, Graphics::Gdi::{
    BITMAPINFO, BI_RGB, DIB_RGB_COLORS, DeleteDC, GetDeviceCaps, HORZRES, SRCCOPY,
    StretchDIBits, VERTRES,
}, Storage::Xps::{AbortDoc, DOCINFOW, EndDoc, EndPage, StartDocW, StartPage},
    UI::Controls::Dialogs::{CommDlgExtendedError, PD_NOPAGENUMS, PD_NOSELECTION,
        PD_RETURNDC, PD_USEDEVMODECOPIESANDCOLLATE, PRINTDLGW, PrintDlgW}}};

/// Displays the OS dialog and prints RGBA pixels. `Ok(false)` means the user canceled.
pub fn print_rgba(owner: usize, size: [u32; 2], mut pixels: Vec<u8>) -> std::result::Result<bool, String> {
    let [width, height] = size;
    if width == 0 || height == 0 || width > i32::MAX as u32 || height > i32::MAX as u32
        || (width as usize).checked_mul(height as usize).and_then(|n| n.checked_mul(4)) != Some(pixels.len()) {
        return Err("Invalid print image dimensions".into());
    }
    // The GPU render uses premultiplied alpha; composite on paper white and convert RGBA to BGRA.
    for pixel in pixels.chunks_exact_mut(4) {
        let white = 255u8.saturating_sub(pixel[3]);
        for channel in &mut pixel[..3] { *channel = channel.saturating_add(white); }
        pixel.swap(0, 2);
    }
    let mut dialog = PRINTDLGW {
        lStructSize: std::mem::size_of::<PRINTDLGW>() as u32,
        hwndOwner: HWND(owner as *mut _),
        Flags: PD_RETURNDC | PD_NOSELECTION | PD_NOPAGENUMS | PD_USEDEVMODECOPIESANDCOLLATE,
        nCopies: 1,
        ..Default::default()
    };
    // SAFETY: dialog and its owner remain alive on the UI thread; Windows owns the returned
    // DC and global handles until the explicit cleanup below. The bitmap buffer outlives GDI.
    unsafe {
        let accepted = PrintDlgW(&mut dialog).as_bool();
        let error = if accepted { None } else { let code = CommDlgExtendedError().0; (code != 0).then(|| format!("Print dialog error {code}")) };
        let result = if accepted {
            let dc = dialog.hDC;
            let page_w = GetDeviceCaps(Some(dc), HORZRES);
            let page_h = GetDeviceCaps(Some(dc), VERTRES);
            if page_w <= 0 || page_h <= 0 { Err("Printer has no printable area".into()) }
            else {
                let scale = (page_w as f64 / width as f64).min(page_h as f64 / height as f64);
                let out_w = (width as f64 * scale).round() as i32;
                let out_h = (height as f64 * scale).round() as i32;
                let mut info = BITMAPINFO::default();
                info.bmiHeader.biSize = std::mem::size_of_val(&info.bmiHeader) as u32;
                info.bmiHeader.biWidth = width as i32;
                info.bmiHeader.biHeight = -(height as i32);
                info.bmiHeader.biPlanes = 1;
                info.bmiHeader.biBitCount = 32;
                info.bmiHeader.biCompression = BI_RGB.0;
                let doc = DOCINFOW { cbSize: std::mem::size_of::<DOCINFOW>() as i32, lpszDocName: w!("OM9 Gem Map"), ..Default::default() };
                if StartDocW(dc, &doc) <= 0 { Err("Could not start print job".into()) }
                else if StartPage(dc) <= 0 { let _ = AbortDoc(dc); Err("Could not start print page".into()) }
                else {
                    let drawn = StretchDIBits(dc, (page_w-out_w)/2, (page_h-out_h)/2, out_w, out_h,
                        0, 0, width as i32, height as i32, Some(pixels.as_ptr().cast()), &info, DIB_RGB_COLORS, SRCCOPY);
                    if drawn <= 0 || EndPage(dc) <= 0 { let _ = AbortDoc(dc); Err("Could not print image".into()) }
                    else if EndDoc(dc) <= 0 { Err("Could not finish print job".into()) }
                    else { Ok(true) }
                }
            }
        } else if let Some(error) = error { Err(error) } else { Ok(false) };
        if !dialog.hDC.is_invalid() { let _ = DeleteDC(dialog.hDC); }
        if !dialog.hDevMode.is_invalid() { let _ = GlobalFree(Some(dialog.hDevMode)); }
        if !dialog.hDevNames.is_invalid() { let _ = GlobalFree(Some(dialog.hDevNames)); }
        result
    }
}
