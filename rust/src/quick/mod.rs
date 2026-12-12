// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
mod clean;
pub(crate) mod docker;
mod dups;
mod old_versions;
mod paths;
mod rules;
mod safety;
mod scan;
mod updaters;

use crate::util::{self, Ask, fmt_num, fmt_size, tr, trf};
use crate::{App, AppWindow, QCat, QGroup, QItem, QSeg, QSub, QuickState};
use rules::{Item, Kind, Rule, base_name, split_note};
use scan::Cat;
use slint::{ComponentHandle, Model, ModelRc, Timer, TimerMode, VecModel};
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{LazyLock, Mutex, MutexGuard};
use std::time::{Duration, Instant};

static RULES: LazyLock<Vec<Rule>> = LazyLock::new(rules::rules);
thread_local!(static SCAN_TICK: RefCell<Option<Timer>> = const { RefCell::new(None) });
static DATA: LazyLock<Mutex<Vec<Cat>>> = LazyLock::new(|| Mutex::new(vec![Cat::default(); RULES.len()]));
static STOP: AtomicBool = AtomicBool::new(false);

struct Group {
    name: &'static str,
    idx: Vec<usize>,
    cats: Rc<VecModel<QCat>>,
}

#[derive(Default)]
struct St {
    sel: HashSet<usize>,
    /// mục con bị bỏ chọn
    off: HashSet<(usize, String)>,
    /// File loại trừ, có lưu
    skip: HashSet<String>,
    done: Vec<bool>,
    groups: Vec<Group>,
}

impl St {
    fn is_off(&self, i: usize, name: &str) -> bool {
        self.off.contains(&(i, name.to_string()))
    }

    fn dropped(&self, i: usize, it: &Item) -> bool {
        self.skip.contains(&it.path) || !it.sub.is_empty() && self.is_off(i, &it.sub)
    }

    /// Dung lượng sẽ xoá
    fn picked(&self, i: usize, c: &Cat) -> u64 {
        let off: HashSet<&str> = self.off.iter().filter(|o| o.0 == i).map(|o| o.1.as_str()).collect();
        if self.skip.is_empty() && off.is_empty() {
            return c.size;
        }
        let gone = |it: &&Item| self.skip.contains(&it.path) || !it.sub.is_empty() && off.contains(it.sub.as_str());
        c.size.saturating_sub(c.items.iter().filter(gone).map(|it| it.size).sum())
    }

    /// Hết mục con thì bỏ cả mục
    fn flip_sub(&mut self, i: usize, names: &[String], name: &str, on: bool) {
        if !self.sel.contains(&i) {
            self.sel.insert(i);
            self.off.extend(names.iter().map(|n| (i, n.clone())));
        }
        if on {
            self.off.remove(&(i, name.to_string()));
        } else {
            self.off.insert((i, name.to_string()));
        }
        if names.iter().all(|n| self.is_off(i, n)) {
            self.sel.remove(&i);
            self.off.retain(|o| o.0 != i);
        }
    }
}

thread_local! {
    static ST: RefCell<St> = RefCell::default();
    static DET: RefCell<Det> = RefCell::default();
}

struct Row {
    paths: Vec<String>,
    name: String,
    size: u64,
    key: String,
}

/// Chi tiết đang mở
#[derive(Default)]
struct Det {
    rule: usize,
    rows: Vec<Row>,
    shown: Vec<usize>,
    query: String,
}

/// Bỏ dấu, bỏ khoảng trắng
fn search_key(s: &str) -> String {
    util::plain(s).split_whitespace().collect()
}

const SKIP_KEY: &str = "quick_skip";

/// Tên ngắn đã dịch
fn title(i: usize) -> String {
    split_note(&tr(RULES[i].name)).0
}

fn data() -> MutexGuard<'static, Vec<Cat>> {
    DATA.lock().unwrap_or_else(|e| e.into_inner())
}

fn defaults() -> HashSet<usize> {
    (0..RULES.len()).filter(|&i| RULES[i].def).collect()
}

fn spawn(f: impl FnOnce() + Send + 'static) {
    let _ = std::thread::Builder::new().stack_size(16 << 20).spawn(f);
}

fn set_mode(ui: &AppWindow, m: &str) {
    ui.global::<QuickState>().set_mode(m.into());
    ui.global::<App>().set_busy_quick(m != "idle");
}

/// Đẩy toàn bộ trạng thái ra giao diện (tên dịch lại theo ngôn ngữ hiện tại)
fn refresh(ui: &AppWindow) {
    let q = ui.global::<QuickState>();
    let scanning = q.get_mode() == "scan";
    let d = data();
    ST.with_borrow(|st| {
        let groups = q.get_groups();
        let (mut found, mut count, mut sel_size, mut segs) = (0u64, 0u64, 0u64, Vec::new());
        for (gi, g) in st.groups.iter().enumerate() {
            let (mut on, mut on_size, mut total, mut busy, mut part_any) = (0, 0u64, 0u64, false, false);
            for (k, &i) in g.idx.iter().enumerate() {
                let (c, sel) = (&d[i], st.sel.contains(&i));
                let off = if sel { c.size - st.picked(i, c) } else { 0 };
                let subs: Vec<QSub> =
                    c.subs.iter().map(|(k, n, s)| QSub { key: k.into(), name: n.into(), size: *s as f32, sel: sel && !st.is_off(i, k) }).collect();
                let part = sel && c.subs.iter().any(|s| st.is_off(i, &s.0));
                part_any |= part;
                let subs = match g.cats.row_data(k) {
                    Some(o) if o.subs.iter().eq(subs.iter().cloned()) => o.subs,
                    _ => util::model(subs),
                };
                let row = QCat {
                    mixed: part,
                    subs,
                    id: RULES[i].id.into(),
                    name: title(i).into(),
                    note: split_note(&tr(RULES[i].name)).1.into(),
                    size: c.size as f32,
                    count: c.count as f32,
                    items: c.items.len() as i32,
                    done: st.done[i],
                    error: c.error.as_str().into(),
                    sel: sel && !part,
                };
                if g.cats.row_data(k).as_ref() != Some(&row) {
                    g.cats.set_row_data(k, row);
                }
                found += c.size;
                count += c.count;
                total += c.size;
                busy |= scanning && !st.done[i];
                if sel {
                    on += 1;
                    on_size += c.size - off;
                    if c.size > 0 || c.count > 0 {
                        sel_size += c.size - off;
                    }
                }
                if c.size > 0 {
                    segs.push(QSeg { group: g.name.into(), size: c.size as f32, on: sel, tip: format!("{}: {}", title(i), fmt_size(c.size)).into() });
                }
            }
            let row = QGroup {
                name: g.name.into(),
                title: tr(g.name).into(),
                checked: on == g.idx.len() && !part_any,
                mixed: on > 0 && (on < g.idx.len() || part_any),
                on_size: on_size as f32,
                total: total as f32,
                busy,
                cats: ModelRc::from(g.cats.clone()),
            };
            if groups.row_data(gi).as_ref() != Some(&row) {
                groups.set_row_data(gi, row);
            }
        }
        q.set_found(found as f32);
        q.set_count(count as f32);
        q.set_sel_size(sel_size as f32);
        q.set_all_on(!RULES.is_empty() && st.sel.len() == RULES.len() && st.off.is_empty());
        q.set_segs(util::model(segs));
    });
}

fn select(ui: &AppWindow, pick: impl Fn(&Rule) -> bool, on: bool) {
    ST.with_borrow_mut(|st| {
        st.off.retain(|o| !pick(&RULES[o.0]));
        for i in (0..RULES.len()).filter(|&i| pick(&RULES[i])) {
            if on {
                st.sel.insert(i);
            } else {
                st.sel.remove(&i);
            }
        }
    });
    refresh(ui);
}

fn start_scan(ui: &AppWindow, keep_result: bool) {
    let q = ui.global::<QuickState>();
    if !keep_result {
        q.set_has_result(false);
    }
    set_mode(ui, "scan");
    q.set_ratio(0.0);
    let tick = Timer::default();
    let tw = ui.as_weak();
    tick.start(TimerMode::Repeated, Duration::from_millis(100), move || {
        let Some(ui) = tw.upgrade() else { return };
        let (n, total) = ST.with_borrow(|st| (st.done.iter().filter(|d| **d).count() as f32, st.done.len().max(1) as f32));
        let q = ui.global::<QuickState>();
        let r = q.get_ratio();
        let (target, cap) = (n / total, ((n + 0.9) / total).min(0.99));
        q.set_ratio(if r < target { (r + ((target - r) * 0.25).max(0.0005)).min(target) } else { (r + 0.0005).min(cap) });
    });
    SCAN_TICK.with(|c| *c.borrow_mut() = Some(tick));
    q.set_status(tr("Đang quét...").into());
    ST.with_borrow_mut(|st| st.done.fill(false));
    refresh(ui);
    STOP.store(false, Relaxed);
    let w = ui.as_weak();
    spawn(move || {
        let last = Cell::new(Instant::now() - Duration::from_secs(1));
        let status = &mut |i: usize| {
            if last.get().elapsed() < Duration::from_millis(100) {
                return;
            }
            last.set(Instant::now());
            let text = trf("Đang quét: {name}", &[("name", &title(i))]);
            let _ = w.upgrade_in_event_loop(move |ui| ui.global::<QuickState>().set_status(text.into()));
        };
        let done = &mut |i: usize, c: Cat| {
            data()[i] = c;
            last.set(Instant::now());
            let _ = w.upgrade_in_event_loop(move |ui| {
                ST.with_borrow_mut(|st| st.done[i] = true);
                refresh(&ui);
            });
        };
        scan::scan(&RULES, &STOP, status, done);
        let stopped = STOP.load(Relaxed);
        let _ = w.upgrade_in_event_loop(move |ui| {
            SCAN_TICK.with(|c| c.borrow_mut().take());
            set_mode(&ui, "idle");
            let q = ui.global::<QuickState>();
            q.set_status(if stopped { tr("Đã dừng quét.") } else { String::new() }.into());
            refresh(&ui);
        });
    });
}

fn start_clean(ui: &AppWindow, ids: Vec<usize>, size: u64) {
    let q = ui.global::<QuickState>();
    set_mode(ui, "clean");
    let perm = q.get_perm();
    util::work_start(ui, size, !perm, || STOP.store(true, Relaxed));
    q.set_ratio(0.0);
    q.set_status(tr("Đang dọn...").into());
    STOP.store(false, Relaxed);
    let cats: Vec<(usize, Cat)> = ST.with_borrow(|st| {
        let d = data();
        ids.iter()
            .map(|&i| {
                let mut c = d[i].clone();
                c.items.retain(|it| !st.dropped(i, it));
                (i, c)
            })
            .collect()
    });
    let w = ui.as_weak();
    spawn(move || {
        let mut last = Instant::now() - Duration::from_secs(1);
        let s = clean::clean(&RULES, &cats, &STOP, !perm, &mut |i, n, path| {
            if last.elapsed() < Duration::from_millis(80) {
                return;
            }
            last = Instant::now();
            let ratio = if n > 0 { i as f32 / n as f32 } else { 0.0 };
            let text = trf(
                "Đang xoá ({i}/{n}): {name}",
                &[("i", &fmt_num(i as u64)), ("n", &fmt_num(n as u64)), ("name", &base_name(path))],
            );
            let _ = w.upgrade_in_event_loop(move |ui| {
                let q = ui.global::<QuickState>();
                q.set_ratio(ratio);
                q.set_status(text.clone().into());
                util::work_step(&ui, ratio, text);
            });
        });
        let _ = w.upgrade_in_event_loop(move |ui| {
            let q = ui.global::<QuickState>();
            q.set_has_result(true);
            q.set_freed(s.freed as f32);
            q.set_deleted(s.deleted as f32);
            q.set_skipped(s.skipped as f32);
            q.set_trashed(!perm);
            let mut note = trf(if perm { "Đã xoá {n} mục" } else { "{n} mục" }, &[("n", &fmt_num(s.deleted))]);
            if s.skipped > 0 {
                note += &trf(" · bỏ qua {n} mục đang dùng", &[("n", &fmt_num(s.skipped))]);
            }
            if STOP.load(Relaxed) {
                note = format!("{} · {note}", tr("Đã dừng"));
            }
            util::work_done(&ui, s.freed, note);
            start_scan(&ui, true);
        });
    });
}

fn ask_clean(ui: &AppWindow) {
    let (ids, lines, size) = {
        let d = data();
        ST.with_borrow(|st| {
            let picked = |i: usize| st.picked(i, &d[i]);
            let ids: Vec<usize> =
                (0..RULES.len()).filter(|&i| st.sel.contains(&i) && (picked(i) > 0 || d[i].size == 0 && d[i].count > 0)).collect();
            let lines = ids.iter().map(|&i| format!("{} · {}", fmt_size(picked(i)), title(i))).collect();
            let size: u64 = ids.iter().map(|&i| picked(i)).sum();
            (ids, lines, size)
        })
    };
    if ids.is_empty() {
        return;
    }
    let w = ui.as_weak();
    let (perm, size_s) = (ui.global::<QuickState>().get_perm(), fmt_size(size));
    let ask = Ask {
        title: if perm { trf("Xoá vĩnh viễn {size}?", &[("size", &size_s)]) } else { trf("Chuyển {size} vào Thùng rác?", &[("size", &size_s)]) },
        lines,
        ok: tr(if perm { "Xoá vĩnh viễn" } else { "Chuyển vào Thùng rác" }),
        danger: perm,
        ..Default::default()
    };
    util::confirm(ui, ask, move |ok| {
        if let (true, Some(ui)) = (ok, w.upgrade()) {
            start_clean(&ui, ids, size);
        }
    });
}

/// Gom mục cùng tên hiển thị (hoặc cùng đường dẫn), 300 mục lớn nhất
fn details(ui: &AppWindow, id: &str) {
    let Some(i) = RULES.iter().position(|r| r.id == id) else { return };
    let d = data();
    let c = &d[i];
    let (mut rows, mut at): (Vec<(Vec<String>, String, u64)>, HashMap<&str, usize>) = (Vec::new(), HashMap::new());
    for it in &c.items {
        let name = it.display();
        let key = if name != base_name(&it.path) { name } else { it.path.as_str() };
        match at.get(key) {
            Some(&k) => {
                rows[k].2 += it.size;
                rows[k].0.push(it.path.clone());
            }
            None => {
                at.insert(key, rows.len());
                rows.push((vec![it.path.clone()], name.to_string(), it.size));
            }
        }
    }
    rows.sort_by(|a, b| b.2.cmp(&a.2));
    let rows: Vec<Row> = rows
        .into_iter()
        .map(|(paths, name, size)| Row { key: search_key(&format!("{name}\0{}", paths.join("\0"))), paths, name, size })
        .collect();
    let q = ui.global::<QuickState>();
    q.set_det_max(rows.len().min(SHOW) as i32);
    DET.with_borrow_mut(|d| *d = Det { rule: i, rows, ..Default::default() });
    q.set_det_name(title(i).into());
    q.set_det_size(c.size as f32);
    q.set_det_count(c.count as f32);
    drop(d);
    show_det(ui);
    q.set_det_open(true);
}

const SHOW: usize = 300;

/// Lọc theo ô tìm
fn show_det(ui: &AppWindow) {
    let q = ui.global::<QuickState>();
    DET.with_borrow_mut(|d| {
        let k = search_key(&d.query);
        d.shown = (0..d.rows.len()).filter(|&j| d.rows[j].key.contains(&k)).collect();
        q.set_det_total(d.shown.len() as f32);
        d.shown.truncate(SHOW);
        let can_skip = !matches!(RULES[d.rule].kind, Kind::Docker | Kind::Recycle);
        let items: Vec<QItem> = ST.with_borrow(|st| {
            d.shown
                .iter()
                .map(|&j| {
                    let r = &d.rows[j];
                    let n = r.paths.len();
                    QItem {
                        can_open: n == 1 && std::path::Path::new(&r.paths[0]).exists(),
                        path: if n == 1 { r.paths[0].clone() } else { trf("{n} file", &[("n", &n)]) }.into(),
                        name: r.name.as_str().into(),
                        size: r.size as f32,
                        can_skip,
                        skip: r.paths.iter().all(|p| st.skip.contains(p)),
                    }
                })
                .collect()
        });
        q.set_det_items(util::model(items));
    });
}

fn on(ui: &AppWindow, f: impl Fn(&AppWindow) + 'static) -> impl Fn() + 'static {
    let w = ui.as_weak();
    move || {
        if let Some(ui) = w.upgrade() {
            f(&ui);
        }
    }
}

pub fn init(ui: &AppWindow) {
    let q = ui.global::<QuickState>();
    let mut groups: Vec<Group> = Vec::new();
    for (i, r) in RULES.iter().enumerate() {
        match groups.iter_mut().find(|g| g.name == r.group) {
            Some(g) => g.idx.push(i),
            None => groups.push(Group { name: r.group, idx: vec![i], cats: Rc::default() }),
        }
    }
    for g in &mut groups {
        g.cats = Rc::new(VecModel::from(vec![QCat::default(); g.idx.len()]));
    }
    let rows: Vec<QGroup> = groups.iter().map(|g| QGroup { cats: ModelRc::from(g.cats.clone()), ..Default::default() }).collect();
    q.set_groups(ModelRc::new(VecModel::from(rows)));
    let mut skip: HashSet<String> = util::prefs().get(SKIP_KEY).and_then(|v| serde_json::from_value(v.clone()).ok()).unwrap_or_default();
    skip.retain(|p| paths::exists(p));
    ST.with_borrow_mut(|st| *st = St { sel: defaults(), done: vec![false; RULES.len()], groups, skip, ..Default::default() });

    let w = ui.as_weak();
    let pick = move |f: Box<dyn Fn(&Rule) -> bool>, v: bool| {
        if let Some(ui) = w.upgrade() {
            select(&ui, f, v);
        }
    };
    let p = pick.clone();
    q.on_toggle(move |id, v| p(Box::new(move |r| r.id == id.as_str()), v));
    let w = ui.as_weak();
    q.on_toggle_sub(move |id, name, v| {
        let Some(i) = RULES.iter().position(|r| r.id == id.as_str()) else { return };
        let names: Vec<String> = data()[i].subs.iter().map(|s| s.0.clone()).collect();
        ST.with_borrow_mut(|st| st.flip_sub(i, &names, &name, v));
        if let Some(ui) = w.upgrade() {
            refresh(&ui);
        }
    });
    let p = pick.clone();
    q.on_toggle_group(move |g, v| p(Box::new(move |r| r.group == g.as_str()), v));
    q.on_select_all(move |v| pick(Box::new(|_| true), v));
    q.on_defaults(on(ui, |ui| {
        ST.with_borrow_mut(|st| {
            st.sel = defaults();
            st.off.clear();
        });
        refresh(ui);
    }));
    q.on_scan(on(ui, |ui| start_scan(ui, false)));
    q.on_stop(|| STOP.store(true, Relaxed));
    q.on_clean(on(ui, ask_clean));
    let w = ui.as_weak();
    q.on_details(move |id| {
        if let Some(ui) = w.upgrade() {
            details(&ui, &id);
        }
    });
    let w = ui.as_weak();
    q.on_skip(move |row| {
        let Some(ui) = w.upgrade() else { return };
        let Some(paths) = DET.with_borrow(|d| d.shown.get(row as usize).map(|&j| d.rows[j].paths.clone())) else { return };
        let list = ST.with_borrow_mut(|st| {
            if paths.iter().all(|p| st.skip.contains(p)) {
                paths.iter().for_each(|p| _ = st.skip.remove(p));
            } else {
                st.skip.extend(paths);
            }
            st.skip.iter().cloned().collect::<Vec<_>>()
        });
        util::set_pref(SKIP_KEY, list.into());
        show_det(&ui);
        refresh(&ui);
    });
    let w = ui.as_weak();
    q.on_det_search(move |t| {
        DET.with_borrow_mut(|d| d.query = t.into());
        if let Some(ui) = w.upgrade() {
            show_det(&ui);
        }
    });
    util::on_lang(on(ui, refresh));
    start_scan(ui, false);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subs() {
        let n: Vec<String> = ["a", "b"].map(String::from).to_vec();
        let mut st = St::default();
        st.flip_sub(0, &n, "a", true);
        assert!(st.sel.contains(&0) && !st.is_off(0, "a") && st.is_off(0, "b"));
        st.flip_sub(0, &n, "b", true);
        assert!(st.off.is_empty());
        st.flip_sub(0, &n, "a", false);
        st.flip_sub(0, &n, "b", false);
        assert!(!st.sel.contains(&0) && st.off.is_empty());
        let it = |p: &str, sub: &str| Item { sub: sub.into(), ..Item::new(p.into(), 10, false, String::new()) };
        let c = Cat { size: 30, items: vec![it("x", "a"), it("y", "b"), it("z", "b")], ..Default::default() };
        st.skip.insert("x".into());
        st.flip_sub(0, &n, "a", true);
        assert!(st.dropped(0, &c.items[0]) && st.dropped(0, &c.items[1]) && st.picked(0, &c) == 0);
        st.skip.clear();
        assert_eq!(st.picked(0, &c), 10);
    }
}
