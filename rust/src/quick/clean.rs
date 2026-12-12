// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
use super::rules::{Item, Kind, Rule, is_open, open_files};
use super::safety::{assert_safe_to_delete, is_safe_target};
use super::scan::Cat;
use super::{docker, dups};
use crate::util::tr;
use std::collections::HashSet;
use std::fs::{self, FileType};
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

#[derive(Clone, Copy, Default)]
pub struct Summary {
    pub freed: u64,
    pub deleted: u64,
    pub skipped: u64,
}

fn writable(p: &Path) {
    let Ok(m) = fs::symlink_metadata(p) else { return };
    let mut perm = m.permissions();
    #[cfg(windows)]
    #[allow(clippy::permissions_set_readonly_false)]
    perm.set_readonly(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        perm.set_mode(perm.mode() | 0o200);
    }
    let _ = fs::set_permissions(p, perm);
}

fn retry(p: &Path, f: impl Fn(&Path) -> io::Result<()>) {
    if f(p).is_err() {
        writable(p);
        let _ = f(p);
    }
}

#[cfg(windows)]
fn link_dir(t: &FileType) -> bool {
    std::os::windows::fs::FileTypeExt::is_symlink_dir(t)
}

#[cfg(not(windows))]
fn link_dir(_: &FileType) -> bool {
    false
}

/// Như shutil.rmtree + gỡ Read-Only khi lỗi; không bao giờ đi theo link
fn rmtree(p: &Path) {
    if fs::symlink_metadata(p).map_or(true, |m| m.file_type().is_symlink()) {
        return;
    }
    if let Ok(rd) = fs::read_dir(p) {
        for e in rd.flatten() {
            let q = e.path();
            match e.file_type() {
                Ok(t) if t.is_dir() => rmtree(&q),
                Ok(t) if link_dir(&t) => retry(&q, |x| fs::remove_dir(x)),
                _ => retry(&q, |x| fs::remove_file(x)),
            }
        }
    }
    retry(p, |x| fs::remove_dir(x));
}

fn allowed(it: &Item, bases: &[String], opened: &HashSet<String>) -> bool {
    assert_safe_to_delete(&it.path, bases).is_ok() && (it.is_dir || !is_open(&it.path, opened))
}

/// true: đã xoá (hoặc không còn); false: bỏ qua (bảo mật chặn, đang mở, đang dùng)
fn remove(it: &Item, bases: &[String], opened: &HashSet<String>) -> bool {
    if !allowed(it, bases, opened) {
        return false;
    }
    let p = Path::new(&it.path);
    if !p.exists() {
        return true;
    }
    if it.is_dir && p.is_dir() {
        rmtree(p);
        return !p.exists();
    }
    writable(p);
    fs::remove_file(p).is_ok()
}

fn remove_empty(dir: &Path, bases: &[String]) {
    if !dir.is_dir() {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else { return };
    for e in rd.flatten() {
        if e.file_type().is_ok_and(|t| t.is_dir()) {
            remove_empty(&e.path(), bases);
        }
    }
    let s = dir.to_string_lossy();
    if !bases.iter().any(|b| *b == s) && is_safe_target(&s, bases) {
        let _ = fs::remove_dir(dir);
    }
}

/// Chuyển cả lô vào Thùng rác; lô lỗi thì thử từng mục
fn flush(pend: &mut Vec<&Item>, s: &mut Summary) {
    let ps: Vec<&str> = pend.iter().map(|it| it.path.as_str()).filter(|p| Path::new(p).exists()).collect();
    if !ps.is_empty() && crate::util::trash_all(&ps).is_err() {
        ps.iter().filter(|p| Path::new(p).exists()).for_each(|p| {
            let _ = crate::util::trash_all(&[p]);
        });
    }
    for it in pend.drain(..) {
        if Path::new(&it.path).exists() {
            s.skipped += 1;
        } else {
            s.freed += it.size;
            s.deleted += 1;
        }
    }
}

#[cfg(windows)]
fn empty_recycle() -> bool {
    use windows_sys::Win32::UI::Shell::*;
    let flags = SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND;
    unsafe { SHEmptyRecycleBinW(std::ptr::null_mut(), std::ptr::null(), flags) == 0 }
}

#[cfg(not(windows))]
fn empty_recycle() -> bool {
    false
}

/// Xoá các mục đã chọn; prog(bước, tổng, đường dẫn hoặc chữ trạng thái)
pub fn clean(rules: &[Rule], cats: &[(usize, Cat)], stop: &AtomicBool, to_trash: bool, prog: &mut dyn FnMut(usize, usize, &str)) -> Summary {
    let mut s = Summary::default();
    let (mut normal, mut dup, mut recycle, mut docker) = (Vec::new(), Vec::new(), None, false);
    let mut total = 0;
    for (i, c) in cats {
        match rules[*i].kind {
            Kind::Recycle => recycle = Some(c),
            Kind::Docker => docker = true,
            Kind::Dups => {
                dup.push(c);
                total += c.items.len();
            }
            _ => {
                normal.push((&rules[*i], c));
                total += c.items.len();
            }
        }
    }
    let mut step = 0;
    // ponytail: dọn Thùng rác trước, kẻo xoá luôn mục vừa chuyển vào
    if let Some(c) = recycle
        && !stop.load(Relaxed)
    {
        prog(step, total, &tr("Đang dọn dẹp Thùng rác (Recycle Bin)..."));
        if empty_recycle() {
            s.freed += c.size;
            s.deleted += c.count;
        }
    }
    let opened = open_files();
    let mut pend: Vec<&Item> = Vec::new();
    for (rule, c) in normal {
        if stop.load(Relaxed) {
            break;
        }
        let custom = matches!(rule.kind, Kind::Custom(_));
        let bases = if custom { c.bases.clone() } else { rule.bases() };
        for it in &c.items {
            if stop.load(Relaxed) {
                break;
            }
            if to_trash {
                if allowed(it, &bases, &opened) {
                    pend.push(it);
                } else {
                    s.skipped += 1;
                }
                if pend.len() >= 8 {
                    flush(&mut pend, &mut s);
                }
                prog((s.deleted + s.skipped) as usize, total, &it.path);
                continue;
            }
            step += 1;
            prog(step, total, &it.path);
            if remove(it, &bases, &opened) {
                s.freed += it.size;
                s.deleted += 1;
            } else {
                s.skipped += 1;
            }
        }
        flush(&mut pend, &mut s);
        if !custom {
            let keys: HashSet<&str> = c.items.iter().map(|it| it.sub.as_str()).collect();
            let picked = rule.labeled().into_iter().filter(|b| b.1.is_empty() || keys.contains(b.1.as_str()));
            picked.for_each(|b| remove_empty(Path::new(&b.0), &bases));
        }
    }
    let dup_bases = dups::bases();
    for it in dup.iter().flat_map(|c| &c.items) {
        if stop.load(Relaxed) {
            break;
        }
        if !to_trash {
            step += 1;
            prog(step, total, &it.path);
        }
        if !dups::same(it, &dup_bases) {
            s.skipped += 1;
        } else if to_trash {
            pend.push(it);
            if pend.len() >= 8 {
                flush(&mut pend, &mut s);
            }
        } else if fs::remove_file(&it.path).is_ok() {
            s.freed += it.size;
            s.deleted += 1;
        } else {
            s.skipped += 1;
        }
        if to_trash {
            prog((s.deleted + s.skipped) as usize, total, &it.path);
        }
    }
    flush(&mut pend, &mut s);
    if docker && !stop.load(Relaxed) {
        prog(step, total, &tr("Đang dọn dẹp Docker (Containers tắt & Volume mồ côi)..."));
        if let Some(freed) = docker::prune() {
            s.freed += freed;
            s.deleted += 1;
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::quick::rules::rules;

    #[test]
    fn clean_temp_tree() {
        let tmp = std::env::temp_dir().join(format!("kleaner-clean-{}", std::process::id()));
        let deep = tmp.join("old").join("x");
        fs::create_dir_all(&deep).unwrap();
        fs::create_dir_all(tmp.join("empty").join("e2")).unwrap();
        fs::write(deep.join("a.txt"), b"hi").unwrap();
        let ro = tmp.join("ro.txt");
        fs::write(&ro, b"ro").unwrap();
        let mut perm = fs::metadata(&ro).unwrap().permissions();
        perm.set_readonly(true);
        fs::set_permissions(&ro, perm).unwrap();
        let base = tmp.to_string_lossy().into_owned();
        let rs = rules();
        let i = rs.iter().position(|r| r.id == "app_updaters").unwrap();
        let mk = |p: &Path, d| Item::new(p.to_string_lossy().into_owned(), 2, d, String::new());
        let outside = Item::new(std::env::temp_dir().join("nope.txt").to_string_lossy().into_owned(), 9, false, String::new());
        let cat = Cat { items: vec![mk(&tmp.join("old"), true), mk(&ro, false), outside], bases: vec![base], ..Default::default() };
        let s = clean(&rs, &[(i, cat)], &AtomicBool::new(false), false, &mut |_, _, _| {});
        assert_eq!((s.deleted, s.skipped, s.freed), (2, 1, 4));
        assert!(!tmp.join("old").exists() && !ro.exists() && tmp.join("empty").join("e2").exists());
        fs::remove_dir_all(&tmp).unwrap();
    }
}
