// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
use super::rules::{HOME, nabs, rule_for};
use super::scan::{SEP, basename, dirname, under};
use crate::util::{tr, trf};
use regex::Regex;
use std::path::Path;
use std::sync::LazyLock;

const BROWSER: &str = "Hồ sơ trình duyệt: mất mật khẩu, dấu trang, lịch sử";
const ME: [&str; 6] = ["desktop", "documents", "pictures", "music", "videos", "movies"];

struct Dirs {
    home: String,
    users: String,
    app: Vec<String>,
    special: Vec<(String, &'static str)>,
}

static D: LazyLock<Dirs> = LazyLock::new(|| {
    let e = |k: &str| std::env::var(k).unwrap_or_default();
    let j = |b: &str, rel: &[&str]| rel.iter().fold(Path::new(b).to_path_buf(), |p, r| p.join(r)).to_string_lossy().into_owned();
    let home = nabs(&HOME);
    let (la, ad) = (e("LOCALAPPDATA"), e("APPDATA"));
    let app = [ad.clone(), la.clone(), j(&home, &["AppData", "LocalLow"]), j(&home, &["Library"])];
    let special = [
        (&la, &["Google", "Chrome", "User Data"][..], BROWSER),
        (&la, &["CocCoc", "Browser", "User Data"], BROWSER),
        (&la, &["BraveSoftware", "Brave-Browser", "User Data"], BROWSER),
        (&ad, &["Mozilla", "Firefox"], BROWSER),
        (&home, &["Library", "Application Support", "Google", "Chrome"], BROWSER),
        (&la, &["Docker"], "Dữ liệu Docker: mất toàn bộ image, container, volume"),
    ];
    Dirs {
        users: dirname(&home),
        app: app.iter().filter(|p| !p.is_empty()).map(|p| nabs(p)).collect(),
        special: special.iter().filter(|x| !x.0.is_empty()).map(|(b, rel, t)| (nabs(&j(b, rel)), *t)).collect(),
        home,
    }
});

static SYNC: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(onedrive|dropbox|google drive|icloud ?drive)").unwrap());

/// Cảnh báo trước khi xoá tay: thư mục quan trọng nhưng vẫn cho xoá
pub fn risk(path: &str) -> String {
    let r = rule_for(path);
    if r.is_some_and(|r| r.deletable) {
        return String::new();
    }
    let n = nabs(path);
    let d = &*D;
    if let Some((_, t)) = d.special.iter().find(|(k, _)| n == *k || under(&n, k) || under(k, &n)) {
        return tr(t);
    }
    if let Some(r) = r {
        return trf("Kleaner không khuyên xoá: {text}", &[("text", &tr(r.text))]);
    }
    if basename(&n) == ".git" || Path::new(path).join(".git").is_dir() {
        return tr("Kho mã nguồn (.git): mất code và lịch sử chưa đẩy lên");
    }
    if under(&n, &d.home) {
        let top = n[d.home.len() + 1..].split(SEP).next().unwrap_or("").to_lowercase();
        if SYNC.is_match(&top) {
            return tr("Thư mục đồng bộ đám mây: xoá ở đây là xoá luôn trên mây");
        }
        if ME.contains(&top.as_str()) {
            return tr("Dữ liệu cá nhân (tài liệu, ảnh, video…)");
        }
    } else if under(&n, &d.users) {
        return tr("Dữ liệu của tài khoản khác trên máy");
    }
    if d.app.iter().any(|k| under(&n, k)) {
        return tr("Dữ liệu ứng dụng (cài đặt, tài khoản): app có thể mất dữ liệu hoặc lỗi");
    }
    String::new()
}

/// Ổ của path: "C:" (Windows), "" nơi khác
pub fn drive_of(p: &str) -> String {
    if cfg!(windows) && p.as_bytes().get(1) == Some(&b':') { p[..2].to_string() } else { String::new() }
}

/// Dung lượng tối đa Thùng rác của ổ chứa path (byte); 0 = tắt Thùng rác; -1 = không rõ
pub fn bin_max(path: &str) -> i64 {
    #[cfg(windows)]
    unsafe {
        use super::scan::wide;
        use windows_sys::Win32::Storage::FileSystem::GetVolumeNameForVolumeMountPointW;
        use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
        let mut buf = [0u16; 64];
        if GetVolumeNameForVolumeMountPointW(wide(&format!("{}\\", drive_of(path))).as_ptr(), buf.as_mut_ptr(), 64) == 0 {
            return -1;
        }
        let v = String::from_utf16_lossy(&buf[..buf.iter().position(|&c| c == 0).unwrap_or(0)]);
        let (Some(a), Some(b)) = (v.find('{'), v.find('}')) else { return -1 };
        let key = wide(&format!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\BitBucket\\Volume\\{}", &v[a..=b]));
        let get = |name: &str| {
            let (mut d, mut sz) = (0u32, 4u32);
            let r = RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), wide(name).as_ptr(), RRF_RT_REG_DWORD, std::ptr::null_mut(), (&mut d as *mut u32).cast(), &mut sz);
            (r == 0).then_some(d)
        };
        match (get("NukeOnDelete"), get("MaxCapacity")) {
            (Some(n), _) if n != 0 => 0,
            (Some(_), Some(m)) => m as i64 * 1024 * 1024,
            _ => -1,
        }
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        -1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn warns() {
        let j = |b: &str, r: &str| Path::new(b).join(r).to_string_lossy().into_owned();
        let h = HOME.as_str();
        assert!(risk(&j(h, "Documents/x")).contains("cá nhân") && risk(&j(h, "OneDrive - KICK/a")).contains("mây"));
        assert!(risk(&j(&dirname(h), "someone/Desktop")).contains("khác") && risk(&j(h, "Downloads/a.zip")).is_empty());
        if let Ok(la) = std::env::var("LOCALAPPDATA") {
            assert!(risk(&j(&la, "Docker/wsl")).contains("Docker"));
            assert!(risk(&j(&la, "Google")).contains("trình duyệt"));
            assert!(risk(&j(&std::env::var("APPDATA").unwrap(), "Zalo")).contains("ứng dụng"));
        }
        let _ = bin_max(h);
    }
}
