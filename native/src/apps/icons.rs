// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
#![cfg_attr(not(windows), allow(dead_code))]
use slint::{Image, Rgba8Pixel, SharedPixelBuffer};

/// Gửi được qua luồng
pub enum Raw {
    Rgba(u32, Vec<u8>),
    #[allow(dead_code)]
    File(std::path::PathBuf),
}

pub fn image(raw: Raw) -> Image {
    match raw {
        Raw::Rgba(s, px) => Image::from_rgba8(SharedPixelBuffer::<Rgba8Pixel>::clone_from_slice(&px, s, s)),
        Raw::File(p) => Image::load_from_path(&p).unwrap_or_default(),
    }
}

/// -> (đường dẫn, chỉ số)
pub fn split(spec: &str) -> (String, i32) {
    use regex::Regex;
    use std::sync::LazyLock;
    static IDX: LazyLock<Regex> = LazyLock::new(|| Regex::new(r",\s*(-?\d+)\s*$").unwrap());
    let s = spec.trim();
    let (s, idx) = match IDX.captures(s) {
        Some(c) => (&s[..c.get(0).unwrap().start()], c[1].parse().unwrap_or(0)),
        None => (s, 0),
    };
    let s = match s.strip_prefix('"') {
        Some(r) => r.split('"').next().unwrap_or(r),
        None => match s.to_ascii_lowercase().find(".exe") {
            Some(i) if i > 0 => &s[..i + 4],
            _ => s,
        },
    };
    (expand_vars(s.trim()), idx)
}

/// %VAR% -> biến môi trường
pub fn expand_vars(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(i) = rest.find('%') {
        out.push_str(&rest[..i]);
        let after = &rest[i + 1..];
        let Some(j) = after.find('%') else {
            out.push_str(&rest[i..]);
            return out;
        };
        let name = &after[..j];
        match std::env::var(name) {
            Ok(v) if !name.is_empty() => out.push_str(&v),
            _ => out.push_str(&format!("%{name}%")),
        }
        rest = &after[j + 1..];
    }
    out + rest
}

/// Thiếu thì lấy exe lớn nhất
#[cfg(windows)]
pub fn get(spec: &str, folder: &str, _i: usize) -> Option<Raw> {
    win(spec).or_else(|| if folder.is_empty() { None } else { win(&largest_exe(folder)) })
}

#[cfg(windows)]
fn largest_exe(folder: &str) -> String {
    let Ok(rd) = std::fs::read_dir(folder) else { return String::new() };
    rd.flatten()
        .filter(|e| {
            let n = e.file_name().to_string_lossy().to_lowercase();
            n.ends_with(".exe") && !n.starts_with("unins")
        })
        .max_by_key(|e| std::fs::metadata(e.path()).map(|m| m.len()).unwrap_or(0))
        .map(|e| e.path().to_string_lossy().into_owned())
        .unwrap_or_default()
}

#[cfg(windows)]
fn win(spec: &str) -> Option<Raw> {
    use windows_sys::Win32::Graphics::Gdi::*;
    use windows_sys::Win32::UI::HiDpi::GetDpiForSystem;
    use windows_sys::Win32::UI::WindowsAndMessaging::{DI_NORMAL, DestroyIcon, DrawIconEx, PrivateExtractIconsW};
    let (path, idx) = split(spec);
    if !std::path::Path::new(&path).is_file() {
        return None;
    }
    let s = ((32 * unsafe { GetDpiForSystem() }) as f64 / 96.0).round().max(32.0) as i32;
    let (mut hicon, mut id) = (std::ptr::null_mut(), 0u32);
    let w = super::win::wide(&path);
    if unsafe { PrivateExtractIconsW(w.as_ptr(), idx, s, s, &mut hicon, &mut id, 1, 0) } != 1 || hicon.is_null() {
        return None;
    }
    let n = (s * s * 4) as usize;
    let draw = |fill: u8| -> Option<Vec<u8>> {
        unsafe {
            let dc = CreateCompatibleDC(std::ptr::null_mut());
            let mut bi: BITMAPINFO = std::mem::zeroed();
            bi.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
            bi.bmiHeader.biWidth = s;
            bi.bmiHeader.biHeight = -s;
            bi.bmiHeader.biPlanes = 1;
            bi.bmiHeader.biBitCount = 32;
            let mut bits = std::ptr::null_mut();
            let bm = CreateDIBSection(dc, &bi, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
            if bm.is_null() || bits.is_null() {
                DeleteDC(dc);
                return None;
            }
            let old = SelectObject(dc, bm);
            std::ptr::write_bytes(bits as *mut u8, fill, n);
            DrawIconEx(dc, 0, 0, hicon, s, s, 0, std::ptr::null_mut(), DI_NORMAL);
            GdiFlush();
            let data = std::slice::from_raw_parts(bits as *const u8, n).to_vec();
            SelectObject(dc, old);
            DeleteObject(bm);
            DeleteDC(dc);
            Some(data)
        }
    };
    // Nền đen+trắng ra alpha
    let (black, white) = (draw(0), draw(255));
    unsafe { DestroyIcon(hicon) };
    Some(Raw::Rgba(s as u32, unblend(&black?, &white?)))
}

/// BGRA đen/trắng -> RGBA
pub fn unblend(black: &[u8], white: &[u8]) -> Vec<u8> {
    let mut out = vec![0u8; black.len()];
    for i in (0..black.len()).step_by(4) {
        let a = (255 - (white[i + 1] as i32 - black[i + 1] as i32)).clamp(0, 255);
        if a > 0 {
            let c = |v: u8| (v as i32 * 255 / a).min(255) as u8;
            out[i..i + 4].copy_from_slice(&[c(black[i + 2]), c(black[i + 1]), c(black[i]), a as u8]);
        }
    }
    out
}

#[cfg(target_os = "macos")]
pub fn get(spec: &str, _folder: &str, i: usize) -> Option<Raw> {
    use std::path::Path;
    let app = Path::new(spec);
    let info = plist::Value::from_file(app.join("Contents/Info.plist")).ok()?.into_dictionary()?;
    let name = info.get("CFBundleIconFile")?.as_string()?;
    let file = if name.ends_with(".icns") { name.to_string() } else { format!("{name}.icns") };
    let dir = std::env::temp_dir().join("kleaner-icons");
    let _ = std::fs::create_dir_all(&dir);
    let out = dir.join(format!("{i}.png"));
    let _ = std::fs::remove_file(&out);
    std::process::Command::new("sips")
        .args(["-s", "format", "png", "-Z", "64"])
        .arg(app.join("Contents/Resources").join(file))
        .arg("--out")
        .arg(&out)
        .output()
        .ok()?;
    out.is_file().then_some(Raw::File(out))
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn get(_spec: &str, _folder: &str, _i: usize) -> Option<Raw> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spec() {
        assert_eq!(split(r#""C:\a b\x.exe",-101"#), (r"C:\a b\x.exe".to_string(), -101));
        assert_eq!(split(r"C:\u.exe /x"), (r"C:\u.exe".to_string(), 0));
        assert_eq!(expand_vars("%NO_SUCH_VAR_X%\\a"), "%NO_SUCH_VAR_X%\\a");
        assert_eq!(unblend(&[0, 0, 0, 0], &[255, 255, 255, 0]), vec![0, 0, 0, 0]);
        assert_eq!(unblend(&[10, 20, 30, 0], &[10, 20, 30, 0]), vec![30, 20, 10, 255]);
    }

    #[cfg(windows)]
    #[test]
    fn notepad() {
        let Some(Raw::Rgba(s, px)) = get(r"%SystemRoot%\System32\notepad.exe", "", 0) else { panic!("không lấy được icon") };
        assert!(s >= 32 && px.len() == (s * s * 4) as usize && px.iter().skip(3).step_by(4).any(|a| *a > 0));
    }
}
