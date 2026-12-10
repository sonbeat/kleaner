// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
use crate::util::{IS_MAC, IS_WIN, home};
use std::path::{Component, PathBuf};
use std::sync::LazyLock;

const SEP: char = if IS_WIN { '\\' } else { '/' };

const FORBIDDEN_FILENAMES: [&str; 9] = [
    "pagefile.sys", "hiberfil.sys", "swapfile.sys", "bootmgr", "ntldr", "ntuser.dat", "ntuser.dat.log", "usrclass.dat",
    "desktop.ini",
];

/// Như os.path.normcase(os.path.abspath(p))
pub fn norm(p: &str) -> String {
    let abs = std::path::absolute(p).unwrap_or_else(|_| PathBuf::from(p));
    let mut out = PathBuf::new();
    for c in abs.components() {
        match c {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            c => out.push(c.as_os_str()),
        }
    }
    let s = out.to_string_lossy().into_owned();
    if IS_WIN { s.replace('/', "\\").to_lowercase() } else { s }
}

fn env_or(k: &str, d: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| d.to_string())
}

pub fn join(base: &str, parts: &[&str]) -> String {
    let mut p = PathBuf::from(base);
    parts.iter().for_each(|x| p.push(x));
    p.to_string_lossy().into_owned()
}

static FORBIDDEN: LazyLock<Vec<String>> = LazyLock::new(|| {
    let mut raw: Vec<String> = Vec::new();
    if IS_WIN {
        let windir = env_or("WINDIR", "C:\\Windows");
        for d in ["System32", "SysWOW64", "WinSxS", "Boot", "servicing"] {
            raw.push(join(&windir, &[d]));
        }
        let local = std::env::var("LOCALAPPDATA").unwrap_or_default();
        if !local.is_empty() {
            raw.push(join(&local, &["Packages"]));
            raw.push(join(&local, &["Application Data"]));
            raw.push(join(&local, &["Microsoft", "WindowsApps"]));
        }
    } else if IS_MAC {
        for d in ["/System", "/Library", "/Applications", "/bin", "/sbin", "/usr", "/private/etc", "/private/var/db"] {
            raw.push(d.into());
        }
    }
    let h = home();
    if !h.as_os_str().is_empty() {
        for d in ["Desktop", "Documents", "Downloads", "Pictures", "Music", "Videos", "Movies", "OneDrive", "iCloud Drive"] {
            raw.push(h.join(d).to_string_lossy().into_owned());
        }
    }
    raw.iter().map(|p| norm(p)).collect()
});

static ROOT_DIRS: LazyLock<Vec<String>> = LazyLock::new(|| {
    let h = home().to_string_lossy().into_owned();
    let mut v = vec![
        norm(&env_or("WINDIR", "C:\\Windows")),
        norm(&env_or("ProgramFiles", "C:\\Program Files")),
        norm(&env_or("ProgramFiles(x86)", "C:\\Program Files (x86)")),
        norm("/"),
        norm("/Users"),
        norm("/Applications"),
        norm("/System"),
        norm("/Library"),
    ];
    if !h.is_empty() {
        v.push(norm(&h));
        v.push(norm(&join(&h, &["Library"])));
    }
    v
});

fn split_drive(s: &str) -> (&str, &str) {
    if IS_WIN {
        if s.as_bytes().get(1) == Some(&b':') {
            return s.split_at(2);
        }
        if let Some(rest) = s.strip_prefix("\\\\") {
            let mut ends = rest.match_indices('\\').map(|(i, _)| i + 2);
            if let (Some(_), end) = (ends.next(), ends.next()) {
                return s.split_at(end.unwrap_or(s.len()));
            }
        }
    }
    ("", s)
}

/// Chỉ cho xoá trong whitelist, không đụng thư mục gốc, blacklist hay file hệ thống
pub fn is_safe_target(path: &str, allowed_bases: &[String]) -> bool {
    if path.is_empty() {
        return false;
    }
    let t = norm(path);
    let (_, rest) = split_drive(&t);
    if rest.trim_matches(['\\', '/']).is_empty() || ROOT_DIRS.contains(&t) {
        return false;
    }
    let name = t.rsplit(SEP).next().unwrap_or("").to_lowercase();
    if FORBIDDEN_FILENAMES.contains(&name.as_str()) {
        return false;
    }
    let under = |b: &str| t == b || (t.starts_with(b) && t[b.len()..].starts_with(SEP));
    if FORBIDDEN.iter().any(|f| under(f)) {
        return false;
    }
    allowed_bases.iter().map(|b| norm(b)).any(|b| !ROOT_DIRS.contains(&b) && under(&b))
}

pub fn assert_safe_to_delete(path: &str, allowed_bases: &[String]) -> Result<(), String> {
    if is_safe_target(path, allowed_bases) {
        Ok(())
    } else {
        Err(format!("CẢNH BÁO AN TOÀN: Thao tác bị chặn trên đường dẫn không an toàn: '{path}'"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn safety() {
        let h = home().to_string_lossy().into_owned();
        let tmp = std::env::temp_dir().to_string_lossy().trim_end_matches(['\\', '/']).to_string();
        let file = join(&tmp, &["a", "b.log"]);
        assert!(is_safe_target(&file, &[tmp.clone()]));
        assert!(is_safe_target(&tmp, &[tmp.clone()]));
        assert!(!is_safe_target(&file, &[join(&tmp, &["x"])]));
        assert!(!is_safe_target(&join(&tmp, &["a", "..", "..", "evil"]), &[tmp.clone()]));
        assert!(!is_safe_target(&join(&tmp, &["desktop.ini"]), &[tmp.clone()]));
        assert!(!is_safe_target(&h, &[h.clone()]));
        assert!(!is_safe_target(&join(&h, &["x"]), &[h.clone()]));
        let docs = join(&h, &["Documents", "a.txt"]);
        assert!(!is_safe_target(&docs, &[join(&h, &["Documents"])]));
        assert!(!is_safe_target("", &[tmp.clone()]));
        assert!(assert_safe_to_delete(&docs, &[h]).is_err());
        if IS_WIN {
            assert!(!is_safe_target("C:\\", &["C:\\".into()]));
            assert!(!is_safe_target("C:\\Windows\\System32\\x.dll", &["C:\\Windows".into()]));
            assert_eq!(norm("C:/A/./b/../C"), "c:\\a\\c");
            assert!(is_safe_target(&file.to_uppercase(), &[tmp]));
        } else {
            assert!(!is_safe_target("/", &["/".into()]));
            assert!(!is_safe_target("/usr/lib/x", &["/usr/lib".into()]));
        }
    }
}
