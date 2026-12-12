// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
use super::paths::{env, env_or, h, is_dir, s};
use super::rules::{Found, Item};
use super::safety::join;
use crate::util::{IS_MAC, IS_WIN, dir_size, trf};
use std::fs::{DirEntry, read_dir};

fn entries(p: &str) -> Vec<DirEntry> {
    read_dir(p).map(|rd| rd.flatten().collect()).unwrap_or_default()
}

fn name(e: &DirEntry) -> String {
    e.file_name().to_string_lossy().into_owned()
}

fn is_dir_e(e: &DirEntry) -> bool {
    e.file_type().is_ok_and(|t| t.is_dir())
}

fn size_e(e: &DirEntry) -> u64 {
    if is_dir_e(e) { dir_size(&e.path()) } else { e.metadata().map(|m| m.len()).unwrap_or(0) }
}

#[cfg(windows)]
fn reparse(e: &DirEntry) -> bool {
    use std::os::windows::fs::MetadataExt;
    e.metadata().map(|m| m.file_attributes() & 0x400 != 0).unwrap_or(true)
}

#[cfg(not(windows))]
fn reparse(_: &DirEntry) -> bool {
    false
}

/// Mỗi mục con (size > 0) của thư mục cập nhật thành một mục "{label} — {tên}"
fn subs(label: &str, dir: &str, items: &mut Vec<Item>) {
    for sub in entries(dir) {
        let size = size_e(&sub);
        if size > 0 {
            items.push(Item::new(s(&sub.path()), size, is_dir_e(&sub), format!("{label} — {}", name(&sub))));
        }
    }
}

fn scan_win(items: &mut Vec<Item>, allowed: &mut Vec<String>) {
    let local = env("LOCALAPPDATA");
    let prog86 = env_or("ProgramFiles(x86)", "C:\\Program Files (x86)");
    for e in entries(&local).iter().filter(|e| is_dir_e(e)) {
        let n = name(e);
        let low = n.to_lowercase();
        if !(low.ends_with("-updater") || low.ends_with(".update") || low == "squirrel-temp") {
            continue;
        }
        allowed.push(s(&e.path()));
        for sub in entries(&s(&e.path())) {
            let size = size_e(&sub);
            if size == 0 {
                continue;
            }
            let sn = name(&sub);
            if is_dir_e(&sub) {
                let label = trf("{app} / {name} (Gói chờ cập nhật cũ)", &[("app", &n), ("name", &sn)]);
                items.push(Item::new(s(&sub.path()), size, true, label));
            } else if sub.file_type().is_ok_and(|t| t.is_file()) {
                items.push(Item::new(s(&sub.path()), size, false, format!("{n} / {sn}")));
            }
        }
    }
    for e in entries(&local).iter().filter(|e| is_dir_e(e) && !reparse(e)) {
        let n = name(e);
        if matches!(n.to_lowercase().as_str(), "application data" | "packages" | "microsoft" | "temp" | "programs") {
            continue;
        }
        let helper = join(&s(&e.path()), &["launcher-update-helper"]);
        if is_dir(&helper) {
            allowed.push(helper.clone());
            subs(&n, &helper, items);
        }
        let pkg = join(&s(&e.path()), &["packages"]);
        if !is_dir(&pkg) {
            continue;
        }
        allowed.push(pkg.clone());
        for sub in entries(&pkg) {
            let sn = name(&sub);
            if sub.file_type().is_ok_and(|t| t.is_file()) && sn.to_lowercase().ends_with(".nupkg") {
                let size = sub.metadata().map(|m| m.len()).unwrap_or(0);
                items.push(Item::new(s(&sub.path()), size, false, trf("{app} — Gói cài đặt {name}", &[("app", &n), ("name", &sn)])));
            } else if is_dir_e(&sub) && sn.to_lowercase() == "squirreltemp" {
                let size = dir_size(&sub.path());
                if size > 0 {
                    let label = trf("{app} — Thư mục tạm packages/{name}", &[("app", &n), ("name", &sn)]);
                    items.push(Item::new(s(&sub.path()), size, true, label));
                }
            }
        }
    }
    let dirs = [
        ("Google Chrome Updater", join(&prog86, &["Google", "GoogleUpdater", "crx_cache"])),
        ("Google Chrome Updater (Local)", join(&local, &["Google", "Update", "Download"])),
        ("Microsoft Edge Updater (Download)", join(&prog86, &["Microsoft", "EdgeUpdate", "Download"])),
        ("Microsoft Edge Updater (Install)", join(&prog86, &["Microsoft", "EdgeUpdate", "Install"])),
        ("Microsoft Edge Updater (Local)", join(&local, &["Microsoft", "EdgeUpdate", "Download"])),
    ];
    for (label, d) in dirs {
        if is_dir(&d) && dir_size(std::path::Path::new(&d)) > 0 {
            allowed.push(d.clone());
            subs(label, &d, items);
        }
    }
}

fn scan_mac(items: &mut Vec<Item>, allowed: &mut Vec<String>) {
    let home = h();
    let caches = join(&home, &["Library", "Caches"]);
    let support = join(&home, &["Library", "Application Support"]);
    for root in [&caches, &support] {
        for e in entries(root).iter().filter(|e| is_dir_e(e)) {
            let n = name(e);
            let low = n.to_lowercase();
            if low.ends_with(".shipit") || low.ends_with("-updater") || low.ends_with(".update") || low.contains("sparkle") {
                let size = dir_size(&e.path());
                if size > 0 {
                    allowed.push(s(&e.path()));
                    items.push(Item::new(s(&e.path()), size, true, format!("macOS Updater — {n}")));
                }
            }
        }
    }
    let dirs = [
        ("Google Updater Cache", join(&support, &["Google", "GoogleUpdater", "crx_cache"])),
        ("Homebrew Downloads", join(&caches, &["Homebrew", "downloads"])),
    ];
    for (label, d) in dirs {
        if is_dir(&d) {
            allowed.push(d.clone());
            subs(label, &d, items);
        }
    }
}

/// Bộ cài cập nhật tải về bỏ quên (*-updater, .nupkg, ShipIt, Sparkle...)
pub fn scan() -> Found {
    let (mut items, mut allowed) = (Vec::new(), Vec::new());
    if IS_WIN {
        scan_win(&mut items, &mut allowed);
    } else if IS_MAC {
        scan_mac(&mut items, &mut allowed);
    }
    Ok((items, allowed))
}
