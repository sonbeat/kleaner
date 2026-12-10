// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
use super::rules::{can_delete, is_mount_or_link};
use crate::util::top_level;
use std::fs;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

fn remove_file(p: &Path) {
    if fs::remove_file(p).is_ok() {
        return;
    }
    if let Ok(md) = fs::symlink_metadata(p) {
        let mut perm = md.permissions();
        #[allow(clippy::permissions_set_readonly_false)]
        perm.set_readonly(false);
        let _ = fs::set_permissions(p, perm);
        let _ = fs::remove_file(p);
    }
}

/// Như shutil.rmtree + onerror: xoá được gì xoá nấy, không đi theo link
fn rmtree(p: &Path) {
    if let Ok(rd) = fs::read_dir(p) {
        for e in rd.flatten() {
            let path = e.path();
            match e.file_type() {
                Ok(t) if t.is_symlink() => {
                    if fs::remove_file(&path).is_err() {
                        let _ = fs::remove_dir(&path);
                    }
                }
                Ok(t) if t.is_dir() => rmtree(&path),
                _ => remove_file(&path),
            }
        }
    }
    if fs::remove_dir(p).is_err() {
        remove_file(p);
        let _ = fs::remove_dir(p);
    }
}

fn rmtree_top(p: &Path, stop: &AtomicBool) {
    let kids: Vec<_> = fs::read_dir(p)
        .map(|rd| rd.flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).map(|e| e.path()).collect())
        .unwrap_or_default();
    for k in kids {
        if stop.load(Relaxed) {
            return;
        }
        rmtree(&k);
    }
    if !stop.load(Relaxed) {
        rmtree(p);
    }
}

/// Xoá vĩnh viễn hoặc vào Thùng rác, kiểm tra lại can_delete từng mục. Trả (đã xoá, còn sót)
pub fn delete_paths(
    paths: &[String],
    mut progress: impl FnMut(usize, usize, &str),
    manual: bool,
    stop: &AtomicBool,
    trash: bool,
) -> (Vec<String>, Vec<String>) {
    let (mut done, mut failed) = (Vec::new(), Vec::new());
    let top = top_level(paths);
    for (i, p) in top.iter().enumerate() {
        if stop.load(Relaxed) {
            break;
        }
        progress(i, top.len(), p);
        if !can_delete(p, manual) {
            failed.push(p.clone());
            continue;
        }
        let path = Path::new(p);
        if trash {
            let _ = crate::util::trash_all(&[p.as_str()]);
        } else if path.is_dir() && !is_mount_or_link(p) {
            rmtree_top(path, stop);
        } else {
            remove_file(path);
        }
        if path.exists() { &mut failed } else { &mut done }.push(p.clone());
    }
    (done, failed)
}

#[cfg(test)]
mod tests {
    use super::super::rules::suggestions;
    use super::super::scan::{forget, scan_with};
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn delete_selfcheck() {
        let tmp = std::env::temp_dir().join(format!("kleaner-test-{}", std::process::id()));
        let (repo, loose) = (tmp.join("repo"), tmp.join("loose"));
        for d in [".git", "node_modules", "target", "src"] {
            fs::create_dir_all(repo.join(d)).unwrap();
        }
        fs::create_dir_all(loose.join("node_modules")).unwrap();
        for (f, n) in [("package.json", 10), ("Cargo.toml", 10), ("node_modules/a.js", 3000), ("target/CACHEDIR.TAG", 10),
            ("target/big.bin", 5000), ("src/main.rs", 500), ("../loose/node_modules/b.js", 100)]
        {
            fs::write(repo.join(f), vec![b'x'; n]).unwrap();
        }
        let s = |p: &Path| p.to_string_lossy().into_owned();
        let (nm, tg, t) = (s(&repo.join("node_modules")), s(&repo.join("target")), s(&tmp));
        assert!(can_delete(&nm, false) && can_delete(&tg, false));
        assert!(!can_delete(&s(&loose.join("node_modules")), false), "ngoài repo git không được xoá");
        assert!(!can_delete(&s(&repo.join("src")), false) && !can_delete(&s(&repo), false));
        let no = AtomicBool::new(false);
        let mut tree = scan_with(&t, &|_, _| {}, &no, 0);
        let (before, gone) = (tree.sizes[&t], tree.sizes[&nm] + tree.sizes[&tg]);
        let sugg: HashSet<_> = suggestions(&tree, 300).into_iter().filter(|x| x.deletable).map(|x| x.path).collect();
        assert_eq!(sugg, HashSet::from([nm.clone(), tg.clone()]));
        let (done, failed) = delete_paths(&[nm.clone(), tg.clone(), s(&repo.join("target/big.bin"))], |_, _, _| {}, false, &no, false);
        assert!(HashSet::<_>::from_iter(done.clone()) == HashSet::from([nm.clone(), tg.clone()]) && failed.is_empty());
        assert!(repo.join("src/main.rs").exists());
        for p in &done {
            forget(&mut tree, p);
        }
        assert!(tree.sizes[&t] == before - gone && gone >= 8010 && !tree.sizes.contains_key(&nm));
        let lnm = s(&loose.join("node_modules"));
        let big = tmp.join("big");
        for d in ["a", "b"] {
            fs::create_dir_all(big.join(d)).unwrap();
        }
        let yes = AtomicBool::new(true);
        assert_eq!(delete_paths(&[s(&big)], |_, _, _| {}, true, &yes, false), (vec![], vec![]), "huỷ phải dừng");
        assert!(big.is_dir());
        assert_eq!(delete_paths(&[s(&big)], |_, _, _| {}, true, &no, false).0, vec![s(&big)]);
        assert!(!big.exists());
        assert!(delete_paths(&[lnm.clone()], |_, _, _| {}, false, &no, false).0.is_empty());
        assert_eq!(delete_paths(&[lnm.clone()], |_, _, _| {}, true, &no, false).0, vec![lnm], "xoá tay phải được");
        fs::remove_dir_all(&tmp).unwrap();
    }
}
