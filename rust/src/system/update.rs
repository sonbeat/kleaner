// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
use crate::util::{self, tr};
use crate::{AppWindow, NoteLine, SystemState};
use serde_json::Value;
use slint::ComponentHandle;
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::Command;

pub const VERSION: &str = "3.0.4";
const REPO: &str = "sonbeat/kleaner";
const ASSET: &str = if cfg!(windows) { "-Setup.exe" } else { ".dmg" };
#[cfg(windows)]
const INSTALL_ARGS: &str = "/SILENT /SUPPRESSMSGBOXES /NORESTART /SP-";

#[derive(Clone, Default, Debug, PartialEq)]
pub struct Release {
    pub version: String,
    name: String,
    url: String,
    size: u64,
    digest: String,
    pub notes: String,
    pub page: String,
}

thread_local! {
    static FOUND: RefCell<Option<Release>> = const { RefCell::new(None) };
    static PENDING: RefCell<Option<PathBuf>> = const { RefCell::new(None) };
}

fn ver(s: &str) -> Vec<u64> {
    s.trim_start_matches('v')
        .split('.')
        .filter(|x| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit()))
        .filter_map(|x| x.parse().ok())
        .collect()
}

fn curl() -> Command {
    let mut c = Command::new("curl");
    c.args(["-fsSL", "-A", "Kleaner"]);
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000);
    c
}

fn parse(r: &Value, current: &str) -> Option<Release> {
    let tag = r["tag_name"].as_str().unwrap_or("");
    let a = r["assets"].as_array()?.iter().find(|a| a["name"].as_str().is_some_and(|n| n.ends_with(ASSET)))?;
    if ver(tag) <= ver(current) {
        return None;
    }
    let s = |v: &Value| v.as_str().filter(|s| !s.is_empty()).map(String::from);
    Some(Release {
        version: tag.trim_start_matches('v').into(),
        name: s(&a["name"])?,
        url: s(&a["browser_download_url"])?,
        size: a["size"].as_u64()?,
        digest: s(&a["digest"]).unwrap_or_default(),
        notes: r["body"].as_str().unwrap_or("").trim().into(),
        page: s(&r["html_url"]).unwrap_or_else(|| format!("https://github.com/{REPO}/releases/latest")),
    })
}

/// Bản mới hơn current; Err khi không kiểm tra được
pub fn latest(current: &str) -> Result<Option<Release>, String> {
    let url = format!("https://api.github.com/repos/{REPO}/releases/latest");
    let out = curl().args(["-m", "20", &url]).output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).into());
    }
    let r: Value = serde_json::from_slice(&out.stdout).map_err(|e| e.to_string())?;
    Ok(parse(&r, current))
}

fn sha256(p: &Path) -> std::io::Result<String> {
    use sha2::{Digest, Sha256};
    use std::io::Read;
    let (mut f, mut h, mut buf) = (std::fs::File::open(p)?, Sha256::new(), vec![0u8; 1 << 20]);
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

pub fn download(u: &Release, progress: impl Fn(f64)) -> Result<PathBuf, String> {
    let name = Path::new(&u.name).file_name().unwrap_or_default();
    let dest = std::env::temp_dir().join(name);
    let mut p = curl().args(["--speed-limit", "1024", "--speed-time", "30", "-o"]).arg(&dest).arg(&u.url).spawn().map_err(|e| e.to_string())?;
    let size = |d: &Path| std::fs::metadata(d).map(|m| m.len()).unwrap_or(0);
    let ok = loop {
        if let Some(s) = p.try_wait().map_err(|e| e.to_string())? {
            break s.success();
        }
        std::thread::sleep(std::time::Duration::from_millis(300));
        progress((size(&dest) as f64 / u.size.max(1) as f64).min(1.0));
    };
    if !ok || size(&dest) != u.size {
        return Err(tr("Tải bản mới bị lỗi, thử lại sau."));
    }
    if let Some(hex) = u.digest.strip_prefix("sha256:")
        && sha256(&dest).ok().as_deref() != Some(hex)
    {
        return Err(tr("File tải về không khớp mã kiểm tra."));
    }
    Ok(dest)
}

/// Ghi chú bản phát hành (markdown đơn giản) → dòng chữ, "- " thành gạch đầu dòng
pub fn notes(text: &str) -> Vec<(bool, String)> {
    text.lines()
        .map(|l| {
            let l = l.replace("**", "").replace("__", "").replace('`', "");
            let l = if l.starts_with('#') { l.trim_start_matches('#').trim_start().to_string() } else { l };
            l.trim_end().to_string()
        })
        .filter(|l| !l.trim().is_empty())
        .map(|l| match l.trim_start().strip_prefix(['-', '*', '•']) {
            Some(r) if r.starts_with(char::is_whitespace) => (true, r.trim_start().to_string()),
            _ => (false, l.trim_start().to_string()),
        })
        .collect()
}

fn show(ui: &AppWindow, u: &Release) {
    let s = ui.global::<SystemState>();
    s.set_update_version(u.version.as_str().into());
    s.set_page(u.page.as_str().into());
    s.set_notes(util::model(notes(&u.notes).into_iter().map(|(bullet, text)| NoteLine { bullet, text: text.into() }).collect()));
}

/// Chạy từ gói MSIX (Microsoft Store): Store tự cập nhật
#[cfg(windows)]
fn packaged() -> bool {
    use windows_sys::Win32::Storage::Packaging::Appx::GetCurrentPackageFullName;
    let mut n = 0u32;
    unsafe { GetCurrentPackageFullName(&mut n, std::ptr::null_mut()) != 15700 }
}

#[cfg(not(windows))]
fn packaged() -> bool {
    false
}

/// auto = lúc mở app: bản đã bấm "Để sau" thì không tự hiện modal
pub fn check(ui: &AppWindow, auto: bool) {
    if ui.global::<SystemState>().get_store() {
        return;
    }
    if !auto {
        ui.global::<SystemState>().set_check("busy".into());
    }
    let weak = ui.as_weak();
    util::bg(
        || latest(VERSION),
        move |r| {
            let Some(ui) = weak.upgrade() else { return };
            let s = ui.global::<SystemState>();
            let found = r.as_ref().ok().cloned().flatten();
            if let Some(u) = &found {
                show(&ui, u);
                let seen = util::prefs().get("update_seen").and_then(Value::as_str) == Some(u.version.as_str());
                if !(auto && seen) && !s.get_donate_open() {
                    s.set_update_open(true);
                }
            } else {
                s.set_update_version("".into());
            }
            if !auto {
                s.set_check(match (&r, &found) {
                    (Err(_), _) => "error",
                    (_, None) => "latest",
                    _ => "",
                }.into());
            }
            FOUND.with(|f| *f.borrow_mut() = found);
        },
    );
}

pub fn init(ui: &AppWindow) {
    let s = ui.global::<SystemState>();
    s.set_version(VERSION.into());
    s.set_store(packaged());
    let weak = ui.as_weak();
    s.on_check_update(move || check(&weak.unwrap(), false));
    let weak = ui.as_weak();
    s.on_later(move || {
        let ui = weak.unwrap();
        let s = ui.global::<SystemState>();
        util::set_pref("update_seen", s.get_update_version().as_str().into());
        s.set_update_open(false);
    });
    let weak = ui.as_weak();
    s.on_install(move || install(&weak.unwrap()));
}

fn install(ui: &AppWindow) {
    let Some(u) = FOUND.with(|f| f.borrow().clone()) else { return };
    let s = ui.global::<SystemState>();
    s.set_error("".into());
    s.set_ratio(0.0);
    s.set_downloading(true);
    let (weak, tick) = (ui.as_weak(), ui.as_weak());
    util::bg(
        move || {
            download(&u, |r| {
                let _ = tick.upgrade_in_event_loop(move |ui| ui.global::<SystemState>().set_ratio(r as f32));
            })
        },
        move |r| {
            let Some(ui) = weak.upgrade() else { return };
            match r {
                Ok(path) => {
                    PENDING.with(|p| *p.borrow_mut() = Some(path));
                    let _ = ui.hide();
                }
                Err(e) => {
                    let s = ui.global::<SystemState>();
                    s.set_error(e.into());
                    s.set_downloading(false);
                }
            }
        },
    );
}

/// Sau khi app đóng hẳn: chạy bộ cài đã tải
pub fn run_pending() {
    let Some(path) = PENDING.with(|p| p.borrow_mut().take()) else { return };
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::Shell::ShellExecuteW;
        use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
        let w = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
        let (verb, file, args) = (w("open"), w(&path.to_string_lossy()), w(INSTALL_ARGS));
        unsafe { ShellExecuteW(std::ptr::null_mut(), verb.as_ptr(), file.as_ptr(), args.as_ptr(), std::ptr::null(), SW_SHOWNORMAL) };
    }
    #[cfg(not(windows))]
    let _ = Command::new("open").arg(path).spawn();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert!(ver("v2.10.0") > ver("2.9.9") && ver("2.9.9") > ver("2.0"));
        assert_eq!(ver("v2.1.0"), vec![2, 1, 0]);
        assert_eq!(ver("2.1-beta.3"), vec![2, 3]);
    }

    #[test]
    fn release() {
        let j = |tag: &str| {
            serde_json::json!({"tag_name": tag, "body": " **Mới**\n", "assets": [
                {"name": "Kleaner-Portable.exe", "browser_download_url": "u0", "size": 1},
                {"name": format!("Kleaner{ASSET}"), "browser_download_url": "u1", "size": 5, "digest": null},
            ]})
        };
        assert_eq!(parse(&j("v2.3.0"), "2.3.0"), None);
        let r = parse(&j("v2.4.0"), "2.3.0").unwrap();
        assert_eq!((r.version.as_str(), r.url.as_str(), r.size, r.digest.as_str()), ("2.4.0", "u1", 5, ""));
        assert_eq!(r.page, "https://github.com/sonbeat/kleaner/releases/latest");
        assert_eq!(r.notes, "**Mới**");
    }

    #[test]
    fn note_lines() {
        let n = notes("## Có gì **mới**\r\n\n- Sửa `lỗi`\n  * Nhanh hơn\n-không phải gạch\n   ");
        assert_eq!(
            n,
            vec![
                (false, "Có gì mới".into()),
                (true, "Sửa lỗi".into()),
                (true, "Nhanh hơn".into()),
                (false, "-không phải gạch".into())
            ]
        );
    }
}
