// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
use super::{old_versions, paths, updaters};
use crate::util::{IS_MAC, IS_WIN};
use std::collections::HashSet;
use std::io;

#[derive(Clone, Default)]
pub struct Item {
    pub path: String,
    pub size: u64,
    pub is_dir: bool,
    pub name: String,
    pub keep: String,
    pub sub: String,
}

impl Item {
    pub fn new(path: String, size: u64, is_dir: bool, name: String) -> Self {
        Item { path, size, is_dir, name, ..Default::default() }
    }

    pub fn display(&self) -> &str {
        if self.name.is_empty() { base_name(&self.path) } else { &self.name }
    }
}

pub type Found = io::Result<(Vec<Item>, Vec<String>)>;

pub enum Kind {
    Dirs(fn() -> Vec<String>),
    /// (thư mục, khoá, nhãn)
    Subs(fn() -> Vec<(String, String, String)>),
    Custom(fn() -> Found),
    Recycle,
    Docker,
    Dups,
}

pub struct Rule {
    pub id: &'static str,
    pub name: &'static str,
    pub group: &'static str,
    pub def: bool,
    pub kind: Kind,
    pub patterns: &'static [&'static str],
    pub min_age_h: u64,
}

/// Tách "Tên (chú thích)"
pub fn split_note(s: &str) -> (String, String) {
    match s.strip_suffix(')').and_then(|x| x.rsplit_once(" (")) {
        Some((a, b)) => {
            let mut c = b.chars();
            (a.into(), c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default())
        }
        None => (s.into(), String::new()),
    }
}

pub fn base_name(p: &str) -> &str {
    let seps: &[char] = if IS_WIN { &['/', '\\'] } else { &['/'] };
    match p.rsplit(seps).next() {
        Some(b) if !b.is_empty() => b,
        _ => p,
    }
}

/// macOS xoá được file đang mở, phải tự bỏ qua
pub fn open_files() -> HashSet<String> {
    #[cfg(target_os = "macos")]
    {
        let uid = std::process::Command::new("id").arg("-u").output().map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string());
        let Ok(uid) = uid else { return HashSet::new() };
        let out = std::process::Command::new("lsof").args(["-nP", "-Fn", "-u", &uid]).output();
        let Ok(out) = out else { return HashSet::new() };
        String::from_utf8_lossy(&out.stdout).lines().filter(|l| l.starts_with("n/")).map(|l| l[1..].to_string()).collect()
    }
    #[cfg(not(target_os = "macos"))]
    HashSet::new()
}

pub fn is_open(path: &str, opened: &HashSet<String>) -> bool {
    !opened.is_empty()
        && std::fs::canonicalize(path).is_ok_and(|p| opened.contains(p.to_string_lossy().as_ref()))
}

/// (ổ, số hiệu file) như (st_dev, st_ino): nhận ra hard link
#[cfg(windows)]
pub fn file_key(p: &std::path::Path) -> Option<(u64, u64)> {
    use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
    use windows_sys::Win32::Storage::FileSystem::*;
    let f = std::fs::OpenOptions::new()
        .access_mode(FILE_READ_ATTRIBUTES)
        .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
        .custom_flags(FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT)
        .open(p)
        .ok()?;
    let mut i = BY_HANDLE_FILE_INFORMATION::default();
    if unsafe { GetFileInformationByHandle(f.as_raw_handle() as _, &mut i) } == 0 {
        return None;
    }
    Some((i.dwVolumeSerialNumber as u64, ((i.nFileIndexHigh as u64) << 32) | i.nFileIndexLow as u64))
}

#[cfg(unix)]
pub fn file_key(p: &std::path::Path) -> Option<(u64, u64)> {
    use std::os::unix::fs::MetadataExt;
    std::fs::symlink_metadata(p).ok().map(|m| (m.dev(), m.ino()))
}

fn trash() -> Vec<String> {
    vec![crate::util::home().join(".Trash").to_string_lossy().into_owned()]
}

pub fn rules() -> Vec<Rule> {
    let sys = if IS_MAC { "Hệ thống macOS" } else { "Hệ thống Windows" };
    let r = |id, name, group, def, kind| Rule { id, name, group, def, kind, patterns: &[], min_age_h: 0 };
    let age = if IS_MAC { 24 } else { 0 };
    vec![
        r("duplicates", "File trùng trong Downloads, Desktop (giữ bản trong thư mục khác)", "File trùng", true, Kind::Dups),
        r("app_old_versions", "Phiên bản phần mềm cũ (CapCut, Chrome, Zalo, Discord, Figma...)", "Bản cập nhật & Bộ cài cũ", true,
            Kind::Custom(old_versions::scan)),
        r("app_updaters", "Bộ cài cập nhật bỏ quên (Updaters, installer.exe, .nupkg, ShipIt)", "Bản cập nhật & Bộ cài cũ", true,
            Kind::Custom(updaters::scan)),
        r("ide_vsix_cache", "Bộ cài Extension cũ (.vsix & CachedData)", "Bản cập nhật & Bộ cài cũ", true, Kind::Dirs(paths::ide_vsix)),
        r("browser_cache", "Cache trình duyệt (giữ lịch sử, cookie, đăng nhập)", "Trình duyệt", true, Kind::Subs(paths::browser)),
        Rule { min_age_h: 30 * 24, ..r("capcut_junk", "Cache video CapCut quá 30 ngày (dự án cũ; giữ hiệu ứng, bộ lọc)", "Media", true, Kind::Dirs(paths::capcut)) },
        r("adobe_media_cache", "Cache Adobe (Premiere, After Effects, Photoshop tạo lại khi cần)", "Media", false, Kind::Dirs(paths::adobe)),
        r("figma_cache", "Cache Figma (giữ file, đăng nhập)", "Media", true, Kind::Dirs(paths::figma)),
        r("zalo_cache", "Cache Zalo & gói cập nhật đã cài", "Zalo", false, Kind::Dirs(paths::zalo_cache)),
        r("zalo_media", "Ảnh, video đã xem trong chat Zalo (mở lại sẽ tải lại, tin quá cũ có thể mất)", "Zalo", false,
            Kind::Dirs(paths::zalo_media)),
        Rule {
            min_age_h: age,
            ..r("user_temp", if IS_WIN { "Tệp tạm người dùng (%TEMP%)" } else { "Tệp tạm người dùng (System Temp)" }, sys, true,
                Kind::Dirs(paths::user_temp))
        },
        r("recycle_bin", "Thùng rác (Recycle Bin / Trash)", sys, false, if IS_WIN { Kind::Recycle } else { Kind::Dirs(trash) }),
        Rule {
            min_age_h: age,
            ..r("windows_temp", if IS_WIN { "Tệp tạm hệ thống (Windows\\Temp)" } else { "Nhật ký ứng dụng (~/Library/Logs)" }, sys, true,
                Kind::Dirs(paths::windows_temp))
        },
        r("crash_dumps", "Báo cáo lỗi & Crash Dumps", sys, true, Kind::Dirs(paths::crash_dumps)),
        Rule {
            patterns: if IS_WIN { &["*.log", "*.bak", "*.cab", "*.esd"] } else { &[] },
            ..r("delivery_opt", if IS_WIN { "Gói cập nhật Windows cũ & Logs" } else { "Xcode DerivedData & Build Cache" }, sys, IS_WIN,
                Kind::Dirs(paths::delivery_opt))
        },
        r("npm_pip_cache", "Bộ đệm tải về NPM / PIP / NuGet (cài mới sẽ tải lại)", "Lập trình & AI", false, Kind::Dirs(paths::npm_pip)),
        r("docker_cache", "Dữ liệu rác Docker (build cache, container đã tắt, volume không tên)", "Lập trình & AI", false, Kind::Docker),
        r("huggingface_cache", "Model AI tải về (HuggingFace Hub)", "Lập trình & AI", false, Kind::Custom(paths::hf_models)),
    ]
}

impl Rule {
    pub fn labeled(&self) -> Vec<(String, String, String)> {
        match self.kind {
            Kind::Dirs(f) => f().into_iter().map(|b| (b, String::new(), String::new())).collect(),
            Kind::Subs(f) => f(),
            _ => Vec::new(),
        }
    }

    pub fn bases(&self) -> Vec<String> {
        self.labeled().into_iter().map(|b| b.0).collect()
    }

    /// fnmatch kiểu "*.log", không phân biệt hoa thường
    pub fn matches(&self, name: &str) -> bool {
        let n = name.to_lowercase();
        self.patterns.is_empty() || self.patterns.iter().any(|p| n.ends_with(&p.trim_start_matches('*').to_lowercase()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn notes() {
        assert_eq!(split_note("Cache trình duyệt (giữ lịch sử)"), ("Cache trình duyệt".into(), "Giữ lịch sử".into()));
        assert_eq!(split_note("Tệp tạm (%TEMP%)"), ("Tệp tạm".into(), "%TEMP%".into()));
        assert_eq!(split_note("Papierkorb"), ("Papierkorb".into(), String::new()));
    }
}
