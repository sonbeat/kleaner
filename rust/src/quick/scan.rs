// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
use super::rules::{Item, Kind, Rule, is_open, open_files};
use super::safety::is_safe_target;
use super::{docker, dups, paths};
use crate::util::{IS_MAC, disk_bytes, tr, trf};
use std::collections::HashSet;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::SystemTime;

#[derive(Clone, Default)]
pub struct Cat {
    pub size: u64,
    pub count: u64,
    pub items: Vec<Item>,
    pub bases: Vec<String>,
    pub error: String,
    /// (nhãn, dung lượng)
    pub subs: Vec<(String, String, u64)>,
}

impl Cat {
    fn set(&mut self, items: Vec<Item>) {
        self.size = items.iter().map(|i| i.size).sum();
        self.count = items.len() as u64;
        self.items = items;
    }
}

#[cfg(windows)]
fn recycle(c: &mut Cat) {
    use windows_sys::Win32::UI::Shell::{SHQUERYRBINFO, SHQueryRecycleBinW};
    let mut info = SHQUERYRBINFO { cbSize: size_of::<SHQUERYRBINFO>() as u32, ..Default::default() };
    let r = unsafe { SHQueryRecycleBinW(std::ptr::null(), &mut info) };
    if r == 0 {
        c.size = info.i64Size.max(0) as u64;
        c.count = info.i64NumItems.max(0) as u64;
    } else {
        c.error = trf("Không thể lấy thông tin Thùng rác (mã {code})", &[("code", &r)]);
    }
}

#[cfg(not(windows))]
fn recycle(_: &mut Cat) {}

struct Walk<'a> {
    rule: &'a Rule,
    stop: &'a AtomicBool,
    opened: &'a HashSet<String>,
    now: SystemTime,
}

impl Walk<'_> {
    fn dir(&self, base: &str, sub: &str, c: &mut Cat, status: &mut dyn FnMut()) {
        let roots = [base.to_string()];
        let mut stack = vec![PathBuf::from(base)];
        while let Some(d) = stack.pop() {
            let Ok(rd) = fs::read_dir(&d) else { continue };
            for e in rd.flatten() {
                if self.stop.load(Relaxed) {
                    return;
                }
                let p = e.path();
                let ps = p.to_string_lossy();
                if !is_safe_target(&ps, &roots) {
                    continue;
                }
                let Ok(ft) = e.file_type() else { continue };
                if ft.is_dir() {
                    stack.push(p);
                    continue;
                }
                if !ft.is_file() || !self.rule.matches(&e.file_name().to_string_lossy()) {
                    continue;
                }
                let Ok(md) = e.metadata() else { continue };
                if self.rule.min_age_h > 0 {
                    let age = md.modified().ok().and_then(|m| self.now.duration_since(m).ok());
                    if age.is_none_or(|a| a.as_secs() < self.rule.min_age_h * 3600) {
                        continue;
                    }
                }
                if is_open(&ps, self.opened) {
                    continue;
                }
                let size = disk_bytes(&md);
                c.size += size;
                c.count += 1;
                c.items.push(Item { sub: sub.into(), ..Item::new(ps.into_owned(), size, false, String::new()) });
                if c.count % 40 == 0 {
                    status();
                }
            }
        }
    }
}

/// Quét từng luật; status(i) khi bắt đầu/đang quét, done(i, kết quả) khi xong (kể cả khi dừng giữa chừng)
pub fn scan(rules: &[Rule], stop: &AtomicBool, status: &mut dyn FnMut(usize), done: &mut dyn FnMut(usize, Cat)) {
    let opened = open_files();
    for (i, rule) in rules.iter().enumerate() {
        if stop.load(Relaxed) {
            break;
        }
        let mut c = Cat::default();
        match rule.kind {
            Kind::Recycle => {
                status(i);
                recycle(&mut c);
            }
            Kind::Docker => {
                status(i);
                match docker::info() {
                    Ok((size, count, items)) => {
                        c.items = items.into_iter().map(|(n, s)| Item::new(n.clone(), s, false, n)).collect();
                        c.size = size;
                        c.count = count;
                    }
                    Err(_) => c.error = tr("Docker chưa chạy: mở Docker Desktop rồi quét lại"),
                }
            }
            Kind::Dups => {
                status(i);
                c.set(dups::find(&dups::bases()));
            }
            Kind::Custom(f) => {
                status(i);
                match f() {
                    Ok((items, bases)) => {
                        c.set(items.into_iter().filter(|it| is_safe_target(&it.path, &bases)).collect());
                        c.bases = bases;
                    }
                    Err(e) => c.error = e.to_string(),
                }
            }
            Kind::Dirs(_) | Kind::Subs(_) => {
                let w = Walk { rule, stop, opened: &opened, now: SystemTime::now() };
                for (base, sub, label) in rule.labeled() {
                    if stop.load(Relaxed) {
                        break;
                    }
                    if !paths::exists(&base) {
                        continue;
                    }
                    match fs::read_dir(&base) {
                        Err(e) if e.kind() == ErrorKind::PermissionDenied => {
                            c.error = if IS_MAC {
                                tr("Cần cấp Full Disk Access cho Kleaner (Cài đặt hệ thống → Quyền riêng tư)")
                            } else {
                                trf("Không có quyền đọc {path}", &[("path", &base)])
                            };
                            continue;
                        }
                        Err(_) => continue,
                        Ok(_) => {}
                    }
                    let before = c.size;
                    w.dir(&base, &sub, &mut c, &mut || status(i));
                    let add = c.size - before;
                    match c.subs.iter_mut().find(|s| s.0 == sub) {
                        Some(s) => s.2 += add,
                        None if !sub.is_empty() => c.subs.push((sub, label, add)),
                        None => {}
                    }
                }
            }
        }
        done(i, c);
    }
}
