// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
use super::scan::dirname;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

pub const STALE_DAYS: i64 = 30;
const ART: [&str; 13] = [
    "node_modules", "target", "build", "dist", ".next", ".turbo", ".parcel-cache", ".dart_tool", ".git", ".venv", "venv",
    "__pycache__", ".gradle",
];

/// Lý do tick sẵn hay không: khoá tiếng Việt + số ngày, dịch lúc hiển thị
#[derive(Clone, Copy, Default)]
pub struct Why(pub &'static str, pub i64);

impl Why {
    pub fn text(&self) -> String {
        crate::util::trf(self.0, &[("d", &self.1)])
    }
}

pub fn repo(p: &str) -> Option<String> {
    let mut d = dirname(p);
    for _ in 0..12 {
        if Path::new(&d).join(".git").exists() {
            return Some(d);
        }
        let parent = dirname(&d);
        if parent == d {
            break;
        }
        d = parent;
    }
    None
}

pub fn in_repo(p: &str) -> bool {
    repo(p).is_some()
}

fn secs(t: std::io::Result<SystemTime>) -> f64 {
    t.ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0.0, |d| d.as_secs_f64())
}

fn now() -> f64 {
    secs(Ok(SystemTime::now()))
}

static IDLE: LazyLock<Mutex<HashMap<String, i64>>> = LazyLock::new(Default::default);

// ponytail: tối đa 3000 mục mỗi dự án, sửa sâu hơn thì .git/index vẫn bắt
fn idle_days(root: &str) -> i64 {
    if let Some(d) = IDLE.lock().unwrap().get(root) {
        return *d;
    }
    let mut newest = 0f64;
    for m in ["index", "HEAD", "logs/HEAD"] {
        if let Ok(md) = std::fs::metadata(Path::new(root).join(".git").join(m)) {
            newest = newest.max(secs(md.modified()));
        }
    }
    let (mut n, mut stack) = (0, vec![(PathBuf::from(root), 0)]);
    while n < 3000 {
        let Some((d, depth)) = stack.pop() else { break };
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            n += 1;
            let Ok(md) = e.metadata() else { continue };
            if ART.contains(&e.file_name().to_string_lossy().as_ref()) || md.is_symlink() {
                continue;
            }
            newest = newest.max(secs(md.modified()));
            if depth < 3 && md.is_dir() {
                stack.push((e.path(), depth + 1));
            }
        }
    }
    let d = if newest > 0.0 { ((now() - newest) / 86400.0) as i64 } else { 0 };
    let mut c = IDLE.lock().unwrap();
    if c.len() > 512 {
        c.clear();
    }
    c.insert(root.to_string(), d);
    d
}

pub fn stale(p: &str) -> (bool, Why) {
    let d = idle_days(&repo(p).unwrap_or_else(|| dirname(p)));
    if d >= STALE_DAYS { (true, Why("dự án {d} ngày chưa đụng tới", d)) } else { (false, Why("dự án mới làm gần đây, nên giữ", 0)) }
}

fn last_use(p: &Path) -> std::io::Result<f64> {
    if !p.is_dir() {
        let md = std::fs::metadata(p)?;
        return Ok(secs(md.accessed()).max(secs(md.modified())));
    }
    let (mut newest, mut n, mut stack) = (0f64, 0, vec![p.to_path_buf()]);
    while let Some(d) = stack.pop() {
        let Ok(rd) = std::fs::read_dir(&d) else { continue };
        let mut subs = Vec::new();
        for e in rd.flatten() {
            let path = e.path();
            match e.file_type() {
                Ok(ft) if ft.is_dir() => subs.push(path),
                Ok(ft) if ft.is_symlink() && path.is_dir() => {}
                _ => {
                    n += 1;
                    if let Ok(md) = std::fs::metadata(&path) {
                        newest = newest.max(secs(md.accessed())).max(secs(md.modified()));
                    }
                }
            }
        }
        if n > 3000 {
            break;
        }
        stack.extend(subs.into_iter().rev());
    }
    Ok(newest)
}

pub fn unused(p: &str) -> (bool, Why) {
    let Ok(t) = last_use(Path::new(p)) else { return (false, Why::default()) };
    let d = ((now() - t) / 86400.0) as i64;
    if d >= STALE_DAYS {
        (true, Why("{d} ngày chưa dùng", d))
    } else if d != 0 {
        (false, Why("mới dùng {d} ngày trước, nên giữ", d))
    } else {
        (false, Why("mới dùng hôm nay, nên giữ", 0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    pub fn age(p: &Path, days: u64) {
        let t = SystemTime::now() - std::time::Duration::from_secs(days * 86400);
        let f = fs::File::options().write(true).open(p).unwrap();
        f.set_times(fs::FileTimes::new().set_accessed(t).set_modified(t)).unwrap();
    }

    #[test]
    fn stale_projects() {
        let tmp = std::env::temp_dir().join(format!("kleaner-proj-{}", std::process::id()));
        let (old, new) = (tmp.join("old"), tmp.join("new"));
        for r in [&old, &new] {
            fs::create_dir_all(r.join(".git")).unwrap();
            fs::create_dir_all(r.join("node_modules")).unwrap();
            fs::write(r.join("package.json"), "").unwrap();
        }
        age(&old.join("package.json"), 90);
        let s = |p: &Path| p.to_string_lossy().into_owned();
        assert!(stale(&s(&old.join("node_modules"))).0 && !stale(&s(&new.join("node_modules"))).0);
        assert!(unused(&s(&old.join("package.json"))).0 && !unused(&s(&new.join("package.json"))).0);
        fs::remove_dir_all(&tmp).unwrap();
    }
}
