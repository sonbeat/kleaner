// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
//! Dọn chuyên sâu và Cây thư mục: một lần quét dùng chung (như web/disk.py)
use super::rules::{self, GROUP_ORDER, Suggestion};
use super::scan::{self, DiskTree, basename, short};
use super::{delete, elevated, mft, risk};
use crate::util::{fmt_num, fmt_size, is_admin, tr, trf};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::Mutex;
use std::time::{Duration, Instant};

const MAX_ROWS: usize = 80;
const GROUP_ROWS: usize = 30;
const MB: u64 = 1 << 20;

struct Core {
    tree: Option<DiskTree>,
    sugg: Vec<Suggestion>,
}

static CORE: Mutex<Core> = Mutex::new(Core { tree: None, sugg: Vec::new() });
pub static STOP: AtomicBool = AtomicBool::new(false);

pub type Status<'a> = &'a (dyn Fn(String) + Sync);

struct Throttle(Duration, Mutex<Option<Instant>>);

impl Throttle {
    fn new(ms: u64) -> Self {
        Throttle(Duration::from_millis(ms), Mutex::new(None))
    }
    fn ok(&self) -> bool {
        let mut l = self.1.lock().unwrap();
        if l.is_some_and(|t| t.elapsed() < self.0) {
            return false;
        }
        *l = Some(Instant::now());
        true
    }
}

#[derive(Clone)]
pub struct Drive {
    pub root: String,
    pub free: u64,
    pub total: u64,
    pub sys: bool,
    pub hdd: bool,
}

pub fn drives() -> Vec<Drive> {
    let sys = scan::system_drive();
    scan::drives()
        .into_iter()
        .filter_map(|d| scan::disk_usage(&d).map(|(total, _, free)| Drive { sys: d == sys, hdd: scan::is_hdd(&d), root: d, free, total }))
        .collect()
}

pub struct ScanDone {
    pub root: String,
    pub scanned: u64,
    pub used: u64,
    pub secs: f64,
    pub stopped: bool,
    pub sel: HashMap<String, u64>,
}

pub fn disk_scan(root: &str, fast: bool, status: Status) -> Option<ScanDone> {
    STOP.store(false, Relaxed);
    scan::PROGRESS.store(0, Relaxed);
    let t0 = Instant::now();
    let helper = fast && !is_admin() && elevated::ready();
    let fast = fast && (helper || mft::supported(root));
    let unit = tr(if fast { "bản ghi MFT" } else { "tệp" });
    let th = Throttle::new(150);
    let progress = |path: &str, n: u64| {
        if th.ok() {
            let v = [("n", &fmt_num(n) as &dyn std::fmt::Display), ("unit", &unit), ("secs", &t0.elapsed().as_secs()), ("path", &short(path))];
            status(trf("Đang quét {n} {unit} · {secs}s · {path}", &v));
        }
    };
    let mut tree = None;
    if helper {
        let m = elevated::call(&serde_json::json!({"cmd": "scan", "root": root}), &progress);
        if m["t"] == "stopped" {
            return None;
        }
        tree = (m["t"] == "done").then(|| serde_json::from_value(m["tree"].clone()).ok()).flatten();
    } else if fast {
        match mft::scan_mft(root, &progress, &STOP) {
            Ok(t) => tree = Some(t),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => return None,
            Err(_) => {}
        }
    }
    let tree = tree.unwrap_or_else(|| scan::scan_disk(root, &progress, &STOP));
    let sugg = rules::suggestions(&tree, 300);
    let done = ScanDone {
        root: tree.root.clone(),
        scanned: tree.scanned,
        used: tree.used,
        secs: t0.elapsed().as_secs_f64(),
        stopped: STOP.load(Relaxed),
        sel: sugg.iter().filter(|s| s.deletable && s.default).map(|s| (s.path.clone(), s.size)).collect(),
    };
    *CORE.lock().unwrap() = Core { tree: Some(tree), sugg };
    Some(done)
}

pub fn cancel() {
    STOP.store(true, Relaxed);
    if elevated::ready() {
        elevated::cancel();
    }
}

#[derive(Clone, Default, PartialEq)]
pub struct Row {
    pub path: String,
    pub name: String,
    pub size: u64,
    pub note: String,
    pub deletable: bool,
    pub kids: bool,
}

pub struct Group {
    pub group: &'static str,
    pub total: u64,
    pub can: u64,
    pub rows: Vec<Row>,
}

pub fn disk_sugg() -> Vec<Group> {
    let c = CORE.lock().unwrap();
    GROUP_ORDER
        .iter()
        .filter_map(|g| {
            let v: Vec<&Suggestion> = c.sugg.iter().filter(|s| s.rule.group == *g).collect();
            (!v.is_empty()).then(|| Group {
                group: g,
                total: v.iter().map(|s| s.size).sum(),
                can: v.iter().filter(|s| s.deletable).map(|s| s.size).sum(),
                rows: v.iter().take(GROUP_ROWS).map(|s| Row { path: s.path.clone(), name: short(&s.path), size: s.size, note: s.note(), deletable: s.deletable, kids: false }).collect(),
            })
        })
        .collect()
}

#[derive(Default)]
pub struct Dir {
    pub path: String,
    pub name: String,
    pub total: u64,
    pub rows: Vec<Row>,
}

pub fn disk_dir(path: &str) -> Dir {
    let c = CORE.lock().unwrap();
    let Some(t) = &c.tree else { return Dir::default() };
    let path = if t.sizes.contains_key(path) { path } else { t.root.as_str() };
    let mut rows: Vec<Row> = t.kids.get(path).map_or(&[][..], |v| v).iter().take(MAX_ROWS).map(|k| {
        let n = basename(k);
        Row { name: if n.is_empty() { k.clone() } else { n }, size: t.sizes[k], kids: t.kids.contains_key(k), note: rules::hint(k), deletable: rules::can_delete(k, true), path: k.clone() }
    }).collect();
    let own = t.files_here.get(path).copied().unwrap_or(0);
    if own >= MB {
        rows.push(Row { name: tr("Tệp nằm trực tiếp trong thư mục này"), size: own, ..Default::default() });
    }
    if path == t.root && rules::is_mount_or_link(&t.root) && t.used.saturating_sub(t.scanned) > 1 << 30 {
        rows.push(Row { name: tr("Không đọc được (System Volume Information, quyền admin...)"), size: t.used - t.scanned, ..Default::default() });
    }
    Dir { path: path.to_string(), name: short(path), total: t.sizes.get(path).copied().unwrap_or(0), rows }
}

pub fn disk_big() -> Vec<Row> {
    let c = CORE.lock().unwrap();
    let Some(t) = &c.tree else { return vec![] };
    let n = t.big_files.iter().take_while(|f| f.0 >= 100 * MB).count();
    let files = &t.big_files[..n];
    let mut dup: HashMap<u64, usize> = HashMap::new();
    files.iter().for_each(|f| *dup.entry(f.0).or_default() += 1);
    files
        .iter()
        .map(|(s, p, m)| {
            let pre = if dup[s] > 1 { tr("Có thể trùng (cùng dung lượng)") + " · " } else { String::new() };
            let h = rules::hint(p);
            let h = if h.is_empty() { trf("sửa {date}", &[("date", &scan::local_date(*m))]) } else { h };
            Row { path: p.clone(), name: short(p), size: *s, deletable: rules::can_delete(p, true), note: pre + &h, kids: false }
        })
        .collect()
}

pub fn disk_risk(sizes: &[(String, u64)], trash: bool) -> HashMap<String, String> {
    let (mut out, mut total) = (HashMap::new(), HashMap::<String, u64>::new());
    for (p, s) in sizes {
        let mut t = risk::risk(p);
        let cap = if trash { risk::bin_max(p) } else { -1 };
        *total.entry(risk::drive_of(p)).or_default() += s;
        if cap >= 0 && (cap as u64) < *s {
            let w = if cap > 0 { trf("Lớn hơn Thùng rác ({cap}), Windows sẽ xoá vĩnh viễn", &[("cap", &fmt_size(cap as u64))]) } else { tr("Thùng rác ổ này đang tắt, sẽ xoá vĩnh viễn") };
            t = if t.is_empty() { w } else { format!("{t} · {w}") };
        }
        if !t.is_empty() {
            out.insert(p.clone(), t);
        }
    }
    for (d, s) in total {
        let cap = if trash { risk::bin_max(&format!("{d}{}", scan::SEP)) } else { -1 };
        if cap > 0 && (cap as u64) < s {
            let v = [("size", &fmt_size(s) as &dyn std::fmt::Display), ("drive", &d), ("cap", &fmt_size(cap as u64))];
            out.insert(String::new(), trf("Tổng {size} lớn hơn Thùng rác ổ {drive} ({cap}): Windows sẽ xoá vĩnh viễn phần cũ nhất trong Thùng rác cho vừa", &v));
        }
    }
    out
}

pub struct Deleted {
    pub done: Vec<String>,
    pub failed: Vec<String>,
    pub stopped: bool,
}

pub fn disk_delete(paths: &[String], manual: bool, trash: bool, prog: &(dyn Fn(f32, String) + Sync)) -> Deleted {
    STOP.store(false, Relaxed);
    let th = Throttle::new(100);
    let (done, failed) = delete::delete_paths(
        paths,
        |i, n, p| {
            if th.ok() {
                prog(i as f32 / n.max(1) as f32, trf("Đang xoá {i}/{n}: {path}", &[("i", &(i + 1)), ("n", &n), ("path", &short(p))]));
            }
        },
        manual,
        &STOP,
        trash,
    );
    let mut c = CORE.lock().unwrap();
    if let Some(t) = c.tree.as_mut() {
        done.iter().for_each(|p| scan::forget(t, p));
    }
    c.sugg = c.tree.as_ref().map(|t| rules::suggestions(t, 300)).unwrap_or_default();
    Deleted { done, failed, stopped: STOP.load(Relaxed) }
}
