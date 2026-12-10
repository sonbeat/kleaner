// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
use super::InstalledApp;
use regex::Regex;
use std::collections::HashMap;
use std::sync::LazyLock;
use windows_sys::Win32::System::Registry::*;

static NOISE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)redistributable|runtime|sdk|driver|\.net|update|hotfix|visual c\+\+|webview|vc_redist|directx|framework|bootstrapper|targeting pack|host").unwrap()
});
static VER: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)[\s\-_]*\(?v?\d+(\.\d+)+[\w\.\-]*\)?|\s*\((x64|x86|64-bit|32-bit)\)").unwrap());

fn norm_name(s: &str) -> String {
    VER.replace_all(s, "").trim().to_lowercase()
}

/// 20240115 -> giờ máy
fn install_date(s: &str) -> Option<f64> {
    use chrono::{Local, NaiveDate};
    let s = s.trim();
    if s.len() != 8 || !s.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let d = NaiveDate::from_ymd_opt(s[..4].parse().ok()?, s[4..6].parse().ok()?, s[6..].parse().ok()?)?;
    Some(d.and_hms_opt(0, 0, 0)?.and_local_timezone(Local).earliest()?.timestamp() as f64)
}

pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

enum Val {
    Str(String),
    Num(u64),
    Bin(Vec<u8>),
}

impl Val {
    fn text(&self) -> String {
        match self {
            Val::Str(s) => s.clone(),
            Val::Num(n) => n.to_string(),
            Val::Bin(_) => String::new(),
        }
    }
    fn truthy(&self) -> bool {
        match self {
            Val::Str(s) => !s.is_empty(),
            Val::Num(n) => *n != 0,
            Val::Bin(b) => !b.is_empty(),
        }
    }
}

struct Key(HKEY);

impl Drop for Key {
    fn drop(&mut self) {
        unsafe { RegCloseKey(self.0) };
    }
}

impl Key {
    fn open(parent: HKEY, path: &str) -> Option<Key> {
        let mut h = std::ptr::null_mut();
        (unsafe { RegOpenKeyExW(parent, wide(path).as_ptr(), 0, KEY_READ, &mut h) } == 0).then_some(Key(h))
    }

    /// [khoá, giá trị, độ dài]
    fn info(&self) -> [u32; 4] {
        use std::ptr::{null, null_mut as n};
        let [mut a, mut b, mut c, mut d] = [0u32; 4];
        let r = unsafe { RegQueryInfoKeyW(self.0, n(), n(), null(), &mut a, n(), n(), &mut b, &mut c, &mut d, n(), n()) };
        if r == 0 { [a, b, c, d] } else { [0; 4] }
    }

    fn subkeys(&self) -> Vec<String> {
        use std::ptr::{null, null_mut as n};
        (0..self.info()[0])
            .filter_map(|i| {
                let mut buf = [0u16; 256];
                let mut len = 256u32;
                let r = unsafe { RegEnumKeyExW(self.0, i, buf.as_mut_ptr(), &mut len, null(), n(), n(), n()) };
                (r == 0).then(|| String::from_utf16_lossy(&buf[..len as usize]))
            })
            .collect()
    }

    fn values(&self) -> Vec<(String, Val)> {
        let [_, count, name_max, data_max] = self.info();
        let mut out = Vec::new();
        for i in 0..count {
            let mut name = vec![0u16; name_max as usize + 1];
            let mut data = vec![0u8; data_max as usize + 2];
            let (mut nl, mut dl, mut ty) = (name.len() as u32, data.len() as u32, 0u32);
            let r = unsafe {
                RegEnumValueW(self.0, i, name.as_mut_ptr(), &mut nl, std::ptr::null(), &mut ty, data.as_mut_ptr(), &mut dl)
            };
            if r != 0 {
                continue;
            }
            let d = &data[..dl as usize];
            let v = match ty {
                REG_SZ | REG_EXPAND_SZ => {
                    let w: Vec<u16> = d.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).take_while(|c| *c != 0).collect();
                    Val::Str(String::from_utf16_lossy(&w))
                }
                REG_DWORD if d.len() >= 4 => Val::Num(u32::from_le_bytes(d[..4].try_into().unwrap()) as u64),
                REG_QWORD if d.len() >= 8 => Val::Num(u64::from_le_bytes(d[..8].try_into().unwrap())),
                _ => Val::Bin(d.to_vec()),
            };
            out.push((String::from_utf16_lossy(&name[..nl as usize]), v));
        }
        out
    }
}

fn rot13(s: &str) -> String {
    s.chars()
        .map(|c| match c {
            'a'..='z' => (((c as u8 - b'a' + 13) % 26) + b'a') as char,
            'A'..='Z' => (((c as u8 - b'A' + 13) % 26) + b'A') as char,
            _ => c,
        })
        .collect()
}

pub fn basename(p: &str) -> &str {
    p.rsplit(['\\', '/']).next().unwrap_or(p)
}

/// Lịch sử mở app (Explorer)
fn user_assist() -> Vec<(String, f64)> {
    let env = |k: &str| std::env::var(k).unwrap_or_default();
    let pf = std::env::var("ProgramW6432").unwrap_or_else(|_| env("ProgramFiles"));
    let known = [
        ("{6D809377-6AF0-444B-8957-A3773F02200E}", pf),
        ("{7C5A40EF-A0FB-4BFC-874A-C0F2E0B9FA8E}", env("ProgramFiles(x86)")),
        ("{F38BF404-1D43-42F2-9305-67DE0B28FC23}", env("WINDIR")),
        ("{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}", format!("{}\\System32", env("WINDIR"))),
    ];
    let base = r"Software\Microsoft\Windows\CurrentVersion\Explorer\UserAssist";
    let Some(root) = Key::open(HKEY_CURRENT_USER, base) else { return vec![] };
    let mut out = Vec::new();
    for sub in root.subkeys() {
        let Some(k) = Key::open(root.0, &format!(r"{sub}\Count")) else { continue };
        for (name, v) in k.values() {
            let Val::Bin(data) = v else { continue };
            if data.len() < 68 {
                continue;
            }
            let ft = u64::from_le_bytes(data[60..68].try_into().unwrap());
            if ft == 0 {
                continue;
            }
            let mut path = rot13(&name);
            for (guid, real) in &known {
                if !real.is_empty() && path.starts_with(guid) {
                    path = format!("{real}{}", &path[guid.len()..]);
                }
            }
            out.push((path.to_lowercase(), ft as f64 / 1e7 - 11644473600.0));
        }
    }
    out
}

pub fn installed_apps() -> Vec<InstalledApp> {
    let keys = [
        (HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"),
        (HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall"),
        (HKEY_CURRENT_USER, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"),
    ];
    let ua = user_assist();
    let mut apps: Vec<InstalledApp> = Vec::new();
    let mut seen: HashMap<String, usize> = HashMap::new();
    for (hive, path) in keys {
        let Some(root) = Key::open(hive, path) else { continue };
        for sub in root.subkeys() {
            let Some(k) = Key::open(root.0, &sub) else { continue };
            let v: HashMap<String, Val> = k.values().into_iter().collect();
            let text = |n: &str| v.get(n).map(Val::text).unwrap_or_default();
            let truthy = |n: &str| v.get(n).is_some_and(Val::truthy);
            let name = text("DisplayName");
            if name.is_empty()
                || !truthy("UninstallString")
                || matches!(v.get("SystemComponent"), Some(Val::Num(1)))
                || truthy("ParentKeyName")
                || NOISE.is_match(&name)
            {
                continue;
            }
            let un = text("UninstallString");
            let loc = text("InstallLocation").trim_matches(['"', ' ']).trim_end_matches('\\').to_lowercase();
            let icon = text("DisplayIcon").split(',').next().unwrap_or("").trim_matches(['"', ' ']).to_lowercase();
            let exe = if icon.ends_with(".exe") { basename(&icon).to_string() } else { String::new() };
            let nm = norm_name(&name);
            let mut last: Option<f64> = None;
            for (p, t) in &ua {
                let hit = (loc.chars().count() > 3 && p.starts_with(&format!("{loc}\\")))
                    || (!exe.is_empty() && p.ends_with(&format!("\\{exe}")));
                let lnk = basename(p).strip_suffix(".lnk").is_some_and(|b| norm_name(b) == nm);
                if hit || lnk {
                    last = Some(last.unwrap_or(0.0).max(*t));
                }
            }
            let size = match v.get("EstimatedSize") {
                Some(Val::Num(n)) => *n,
                Some(Val::Str(s)) => s.trim().parse().unwrap_or(0),
                _ => 0,
            } * 1024;
            let app = InstalledApp {
                icon: if truthy("DisplayIcon") { text("DisplayIcon") } else { un.clone() },
                installed: install_date(&text("InstallDate")),
                name: name.clone(),
                size,
                location: loc,
                uninstall: un,
                last_used: last,
            };
            match seen.get(&name) {
                Some(&i) if size > apps[i].size => apps[i] = app,
                Some(_) => {}
                None => {
                    seen.insert(name, apps.len());
                    apps.push(app);
                }
            }
        }
    }
    apps
}

/// -> (exe, tham số)
pub fn split_cmd(cmd: &str) -> (&str, &str) {
    if let Some(rest) = cmd.strip_prefix('"') {
        return rest.split_once('"').unwrap_or((rest, ""));
    }
    match cmd.to_ascii_lowercase().find(".exe") {
        Some(i) if i > 0 => cmd.split_at(i + 4),
        _ => (cmd, ""),
    }
}

/// Mở trình gỡ của app
pub fn uninstall(cmd: &str) -> std::io::Result<()> {
    use windows_sys::Win32::UI::Shell::ShellExecuteW;
    let (exe, args) = split_cmd(cmd.trim());
    let (v, f, p) = (wide("open"), wide(exe), wide(args.trim()));
    let r = unsafe { ShellExecuteW(std::ptr::null_mut(), v.as_ptr(), f.as_ptr(), p.as_ptr(), std::ptr::null(), 1) };
    if r as isize > 32 { Ok(()) } else { Err(std::io::Error::last_os_error()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parsing() {
        assert_eq!(rot13("{Hfre}"), "{User}");
        assert_eq!(basename(r"c:\a\b.lnk"), "b.lnk");
        assert_eq!(split_cmd(r#""C:\a b\u.exe" /S"#), (r"C:\a b\u.exe", " /S"));
        assert_eq!(split_cmd(r"MsiExec.exe /X{1}"), ("MsiExec.exe", " /X{1}"));
        assert_eq!(split_cmd("foo"), ("foo", ""));
        assert!(NOISE.is_match("Microsoft Visual C++ 2015 Redistributable") && !NOISE.is_match("Zalo"));
        assert_eq!(norm_name("Zalo 24.10.1 (x64)"), "zalo");
        assert_eq!(norm_name("Mozilla Firefox (x64 en-US)"), "mozilla firefox (x64 en-us)");
        assert_eq!(norm_name("Python 3.12.1 (64-bit)"), "python");
        assert!(install_date("20240115").is_some() && install_date("2024-01-15").is_none());
    }

    #[test]
    fn registry() {
        assert!(!installed_apps().is_empty(), "không đọc được danh sách app");
    }
}
