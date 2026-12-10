// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
use super::InstalledApp;
use std::path::{Path, PathBuf};

fn roots() -> Vec<PathBuf> {
    vec![PathBuf::from("/Applications"), crate::util::home().join("Applications")]
}

fn sorted(dir: &Path) -> Vec<String> {
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .map(|rd| rd.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect())
        .unwrap_or_default();
    v.sort();
    v
}

fn bundles(roots: &[PathBuf]) -> Vec<PathBuf> {
    let mut out = Vec::new();
    for r in roots.iter().filter(|r| r.is_dir()) {
        for n in sorted(r) {
            let p = r.join(&n);
            if n.ends_with(".app") {
                out.push(p);
            } else if std::fs::symlink_metadata(&p).is_ok_and(|m| m.is_dir()) && !n.starts_with('.') {
                // không theo link: /Applications/Applications trỏ lại chính /Applications sẽ làm trùng app
                out.extend(sorted(&p).into_iter().filter(|m| m.ends_with(".app")).map(|m| p.join(m)));
            }
        }
    }
    out
}

/// mdls trả giờ UTC
fn parse_date(s: &str) -> Option<f64> {
    let s = s.trim();
    let d = chrono::NaiveDateTime::parse_from_str(s.get(..19)?, "%Y-%m-%d %H:%M:%S").ok()?;
    Some(d.and_utc().timestamp() as f64)
}

fn last_used(paths: &[PathBuf]) -> Vec<Option<f64>> {
    let mut vals: Vec<String> = Vec::new();
    if !paths.is_empty() {
        if let Ok(o) = std::process::Command::new("mdls").args(["-raw", "-name", "kMDItemLastUsedDate"]).args(paths).output() {
            vals = String::from_utf8_lossy(&o.stdout).split('\0').map(str::to_string).collect();
        }
    }
    vals.resize(paths.len().max(vals.len()), String::new());
    vals[..paths.len()].iter().map(|v| parse_date(v)).collect()
}

pub fn mac_apps() -> Vec<InstalledApp> {
    apps_in(&roots())
}

fn apps_in(roots: &[PathBuf]) -> Vec<InstalledApp> {
    let paths = bundles(roots);
    let mut out = Vec::new();
    for (p, used) in paths.iter().zip(last_used(&paths)) {
        let info = plist::Value::from_file(p.join("Contents/Info.plist")).ok().and_then(|v| v.into_dictionary()).unwrap_or_default();
        let s = |k: &str| info.get(k).and_then(|v| v.as_string()).unwrap_or("").to_string();
        if s("CFBundleIdentifier").starts_with("com.apple.") {
            continue;
        }
        let Ok(md) = std::fs::metadata(p) else { continue };
        let name = [s("CFBundleDisplayName"), s("CFBundleName")].into_iter().find(|x| !x.is_empty());
        let name = name.unwrap_or_else(|| p.file_name().unwrap_or_default().to_string_lossy().strip_suffix(".app").unwrap_or_default().to_string());
        let t = md.created().or_else(|_| md.modified()).ok();
        let loc = p.to_string_lossy().into_owned();
        out.push(InstalledApp {
            name,
            size: crate::util::dir_size(p),
            location: loc.clone(),
            uninstall: loc,
            installed: t.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_secs_f64()),
            last_used: used,
            icon: String::new(),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selfcheck() {
        assert_eq!(parse_date("2026-10-10 12:34:56 +0000"), Some(1791635696.0));
        assert!(parse_date("(null)").is_none() && parse_date("").is_none());
        let tmp = std::env::temp_dir().join(format!("kleaner-mac-{}", std::process::id()));
        for (name, bid) in [("Foo.app", "com.foo"), ("Safari.app", "com.apple.Safari"), ("Group/Bar.app", "com.bar")] {
            let c = tmp.join(name).join("Contents");
            std::fs::create_dir_all(&c).unwrap();
            let mut d = plist::Dictionary::new();
            d.insert("CFBundleIdentifier".into(), bid.into());
            d.insert("CFBundleName".into(), name.rsplit('/').next().unwrap().trim_end_matches(".app").into());
            plist::Value::Dictionary(d).to_file_xml(c.join("Info.plist")).unwrap();
            std::fs::write(c.join("bin"), vec![b'x'; 1000]).unwrap();
        }
        let found = apps_in(&[tmp.clone()]);
        let _ = std::fs::remove_dir_all(&tmp);
        let mut names: Vec<&str> = found.iter().map(|a| a.name.as_str()).collect();
        names.sort();
        assert_eq!(names, ["Bar", "Foo"]);
        assert!(found.iter().all(|a| a.size >= 1000 && a.location.ends_with(".app")));
    }
}
