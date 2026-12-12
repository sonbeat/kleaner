// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
use super::paths::{env, env_or, exists, h, list, s};
use super::rules::{Found, Item};
use super::safety::{join, norm};
use crate::util::{IS_MAC, IS_WIN, dir_size, trf};
use regex::Regex;
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::LazyLock;
use std::time::UNIX_EPOCH;

static VER_DIR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)^(app-|Zalo-)?\d+\.\d+(\.\d+)*").unwrap());
static PLAYWRIGHT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^([a-zA-Z_]+)-(\d+)$").unwrap());
static NUM: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\d+").unwrap());

/// Thư mục chung: chỉ app-x.y, Zalo-x.y
fn is_ver(name: &str, generic: bool) -> bool {
    VER_DIR.captures(name).is_some_and(|c| c.get(1).is_some() || !generic)
}

fn ver_tuple(name: &str) -> Vec<u64> {
    NUM.find_iter(name).map(|m| m.as_str().parse().unwrap_or(u64::MAX)).collect()
}

fn old(app: &str, path: String, old: &str, new: &str) -> Item {
    let size = dir_size(Path::new(&path));
    Item::new(path, size, true, trf("{app} — Bản cũ {old} (Giữ {new})", &[("app", &app), ("old", &old), ("new", &new)]))
}

fn containers() -> Vec<(String, String, bool)> {
    let mut c: Vec<(String, String, bool)> = Vec::new();
    let mut add = |label: &str, p: String| c.push((label.to_string(), p, false));
    if IS_WIN {
        let local = env("LOCALAPPDATA");
        let prog = env_or("ProgramFiles", "C:\\Program Files");
        let prog86 = env_or("ProgramFiles(x86)", "C:\\Program Files (x86)");
        add("CapCut", join(&local, &["CapCut", "Apps"]));
        add("Google Chrome (User)", join(&local, &["Google", "Chrome", "Application"]));
        add("Google Chrome", join(&prog, &["Google", "Chrome", "Application"]));
        add("Google Chrome (x86)", join(&prog86, &["Google", "Chrome", "Application"]));
        add("Microsoft Edge", join(&prog86, &["Microsoft", "Edge", "Application"]));
        add("Microsoft Edge (x64)", join(&prog, &["Microsoft", "Edge", "Application"]));
        add("Google Updater", join(&prog86, &["Google", "GoogleUpdater"]));
        add("Edge Updater", join(&prog86, &["Microsoft", "EdgeUpdate"]));
        add("Opera", join(&local, &["Programs", "Opera"]));
        add("Opera GX", join(&local, &["Programs", "Opera GX"]));
        add("Playwright Go", join(&local, &["ms-playwright-go"]));
        for root in [local.clone(), join(&local, &["Programs"])] {
            for (name, p) in list(&root, true) {
                c.push((name, p, true));
            }
        }
    } else if IS_MAC {
        let home = h();
        let sup = join(&home, &["Library", "Application Support"]);
        add("CapCut", join(&home, &["Movies", "CapCut", "User Data", "Apps"]));
        add("CapCut", join(&sup, &["CapCut", "Apps"]));
        add("Google Updater", join(&sup, &["Google", "GoogleUpdater"]));
        add("Google Software Update", join(&home, &["Library", "Google", "GoogleSoftwareUpdate", "TicketStore"]));
        add("GoogleChrome Versions", "/Applications/Google Chrome.app/Contents/Frameworks/Google Chrome Framework.framework/Versions".into());
        add("MicrosoftEdge Versions", "/Applications/Microsoft Edge.app/Contents/Frameworks/Microsoft Edge Framework.framework/Versions".into());
    }
    c
}

/// Luôn giữ bản MỚI NHẤT, chỉ xoá các bản cũ hơn
pub fn scan() -> Found {
    let (mut items, mut allowed) = (Vec::new(), Vec::new());
    let mut seen = HashSet::new();
    for (app, container, generic) in containers() {
        if !exists(&container) || !seen.insert(norm(&container)) {
            continue;
        }
        let Ok(rd) = std::fs::read_dir(&container) else { continue };
        let mut vers = Vec::new();
        for e in rd.flatten() {
            let Ok(ft) = e.file_type() else { continue };
            let (name, p) = (e.file_name().to_string_lossy().into_owned(), s(&e.path()));
            if ft.is_dir() && is_ver(&name, generic) {
                let vt = ver_tuple(&name);
                if !vt.is_empty() {
                    let m = e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok());
                    vers.push((vt, m.map_or(0.0, |d| d.as_secs_f64()), p, name));
                }
            } else if ft.is_file() && matches!(name.to_lowercase().as_str(), "old_chrome.exe" | "old_msedge.exe") {
                let size = e.metadata().map(|m| m.len()).unwrap_or(0);
                items.push(Item::new(p.clone(), size, false, trf("{app} — Tệp bản cũ {name}", &[("app", &app), ("name", &name)])));
                allowed.push(p);
            }
        }
        if vers.len() > 1 {
            vers.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
            let newest = vers.pop().unwrap().3;
            for (_, _, p, name) in vers {
                allowed.push(p.clone());
                items.push(old(&app, p, &name, &newest));
            }
        }
    }
    let pw = if IS_WIN { join(&env("LOCALAPPDATA"), &["ms-playwright"]) } else { join(&h(), &["Library", "Caches", "ms-playwright"]) };
    let mut groups: HashMap<String, Vec<(u64, String, String)>> = HashMap::new();
    for (name, p) in list(&pw, true) {
        if let Some(m) = PLAYWRIGHT.captures(&name) {
            let rev = m[2].parse().unwrap_or(u64::MAX);
            groups.entry(m[1].to_string()).or_default().push((rev, p, name));
        }
    }
    for (_, mut revs) in groups {
        if revs.len() > 1 {
            revs.sort_by_key(|r| r.0);
            let newest = revs.pop().unwrap().2;
            for (_, p, name) in revs {
                allowed.push(p.clone());
                items.push(old("Playwright", p, &name, &newest));
            }
        }
    }
    Ok((items, allowed))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions() {
        assert!(VER_DIR.is_match("app-1.2.3"));
        assert!(VER_DIR.is_match("ZALO-24.1.1"));
        assert!(VER_DIR.is_match("120.0.6099.71"));
        assert!(!VER_DIR.is_match("SetupMetrics"));
        assert!(!VER_DIR.is_match("v1.2"));
        assert!(ver_tuple("app-1.10.0") > ver_tuple("app-1.9.9"));
        assert!(is_ver("app-1.2", true) && is_ver("Zalo-24.1", true) && is_ver("120.0.1", false));
        assert!(!is_ver("4.16", true) && !is_ver("120.0.1", true));
        assert!(ver_tuple("1.2") < ver_tuple("1.2.0"));
        assert!(PLAYWRIGHT.is_match("chromium-1091") && !PLAYWRIGHT.is_match("chromium_headless_shell-1091x"));
    }
}
