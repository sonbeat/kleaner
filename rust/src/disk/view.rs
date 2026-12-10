// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
//! Dựng model cho giao diện từ trạng thái (chạy trên luồng UI)
use super::api::{Dir, Drive, Group, Row};
use super::scan::under;
use crate::util::{fmt_size, top_level, tr, trf};
use crate::{DGroup, DRow, DiskState, Opt};
use slint::{Model, ModelRc, VecModel};
use std::collections::HashMap;
use std::rc::Rc;

pub type Sel = HashMap<String, u64>;

#[derive(Default)]
pub struct St {
    pub drives: Vec<Drive>,
    pub admin: bool,
    pub busy: &'static str,
    pub scanned: bool,
    pub root: String,
    pub groups: Vec<Group>,
    pub dir: Option<Dir>,
    pub big: Vec<Row>,
    pub open: HashMap<String, Vec<Row>>,
    pub sel: [Sel; 2],
    pub shown: Vec<Row>,
    pub gm: Rc<VecModel<DGroup>>,
    pub rows: Vec<Rc<VecModel<DRow>>>,
    pub tm: Rc<VecModel<DRow>>,
}

pub fn mi(mode: &str) -> usize {
    (mode == "tree") as usize
}

/// Cập nhật model tối thiểu: giữ phần đầu/cuối giống nhau, chỉ thay phần giữa
pub fn sync<T: Clone + PartialEq + 'static>(m: &VecModel<T>, v: Vec<T>) {
    let n = m.row_count();
    let k = n.min(v.len());
    let pre = (0..k).take_while(|&i| m.row_data(i).as_ref() == Some(&v[i])).count();
    let suf = (0..k - pre).take_while(|&i| m.row_data(n - 1 - i).as_ref() == Some(&v[v.len() - 1 - i])).count();
    let (old, new) = (n - pre - suf, v.len() - pre - suf);
    let common = old.min(new);
    for i in 0..common {
        m.set_row_data(pre + i, v[pre + i].clone());
    }
    for _ in common..old {
        m.remove(pre + common);
    }
    for i in common..new {
        m.insert(pre + i, v[pre + i].clone());
    }
}

/// (số mục, tổng) của lựa chọn sau khi bỏ mục con
pub fn eff(sel: &Sel) -> (Vec<String>, u64) {
    let e = top_level(&sel.keys().cloned().collect::<Vec<_>>());
    let s = e.iter().map(|p| sel[p]).sum();
    (e, s)
}

pub fn pct(size: u64, max: u64) -> f64 {
    if max > 0 { size as f64 / max as f64 * 100.0 } else { 0.0 }
}

pub fn is_docker_dir(p: &str) -> bool {
    let p = p.to_lowercase().replace('/', "\\");
    p.ends_with("\\appdata\\local\\docker") || p.ends_with("docker_data.vhdx")
}

fn drow(r: &Row, sel: &Sel, max: u64, depth: Option<i32>, open: bool) -> DRow {
    let p = pct(r.size, max);
    let compact = is_docker_dir(&r.path) && crate::quick::docker::has_vhdx();
    let note = if r.note.is_empty() || r.deletable || r.path.is_empty() || compact { r.note.clone() } else { trf("Chỉ gợi ý: {note}", &[("note", &r.note)]) };
    DRow {
        path: r.path.clone().into(),
        compact,
        name: r.name.clone().into(),
        note: note.into(),
        warn: r.deletable,
        size: fmt_size(r.size).into(),
        pct: (p / 100.0).min(1.0) as f32,
        pct_text: if p < 10.0 { format!("{p:.1}%") } else { format!("{}%", p.round()) }.into(),
        deletable: r.deletable,
        checked: sel.contains_key(&r.path),
        locks: depth.is_some(),
        kids: r.kids,
        open,
        depth: depth.unwrap_or(0),
        tree: depth.is_some(),
    }
}

impl St {
    fn branch(&self, rows: &[Row], max: u64, depth: i32, out: &mut Vec<(Row, i32, u64)>) {
        for r in rows {
            out.push((r.clone(), depth, max));
            if r.kids {
                if let Some(k) = self.open.get(&r.path) {
                    self.branch(k, r.size, depth + 1, out);
                }
            }
        }
    }

    /// Đẩy toàn bộ trạng thái ra giao diện
    pub fn render(&mut self, s: &DiskState, view: &str) {
        s.set_busy(self.busy.into());
        s.set_scanned(self.scanned);
        let deep = &self.sel[0];
        let mut groups = Vec::new();
        for (i, g) in self.groups.iter().enumerate() {
            if self.rows.len() <= i {
                self.rows.push(Rc::new(VecModel::default()));
            }
            let max = g.rows.first().map_or(0, |r| r.size);
            sync(&self.rows[i], g.rows.iter().map(|r| drow(r, deep, max, None, false)).collect());
            let del: Vec<&Row> = g.rows.iter().filter(|r| r.deletable).collect();
            let on: Vec<&&Row> = del.iter().filter(|r| deep.contains_key(&r.path)).collect();
            let on_size: u64 = on.iter().map(|r| r.size).sum();
            groups.push(DGroup {
                group: g.group.into(),
                title: tr(g.group).into(),
                total: fmt_size(g.total).into(),
                on_size: if on_size > 0 { fmt_size(on_size).into() } else { "".into() },
                has_check: !del.is_empty(),
                checked: !del.is_empty() && on.len() == del.len(),
                mixed: !on.is_empty() && on.len() < del.len(),
                rows: ModelRc::from(self.rows[i].clone()),
            });
        }
        self.rows.truncate(self.groups.len());
        sync(&self.gm, groups);
        s.set_can(self.groups.iter().map(|g| g.can).sum::<u64>() as f32);
        let tree = &self.sel[1];
        let flat: Vec<DRow> = if view == "big" {
            let max = self.big.first().map_or(0, |r| r.size);
            self.shown = self.big.clone();
            self.big.iter().map(|r| DRow { locks: true, ..drow(r, tree, max, None, false) }).collect()
        } else {
            let mut out = Vec::new();
            if let Some(d) = &self.dir {
                self.branch(&d.rows, d.total, 0, &mut out);
            }
            self.shown = out.iter().map(|x| x.0.clone()).collect();
            out.iter().map(|(r, d, max)| drow(r, tree, *max, Some(*d), self.open.contains_key(&r.path))).collect()
        };
        let h: f32 = flat.iter().map(|r| if r.tree { if r.note.is_empty() { 40.0 } else { 48.0 } } else if r.note.is_empty() { 48.0 } else { 56.0 }).sum();
        s.set_rows_h(h);
        sync(&self.tm, flat);
        s.set_dir_name(self.dir.as_ref().map_or(String::new(), |d| d.name.clone()).into());
        s.set_dir_total(fmt_size(self.dir.as_ref().map_or(0, |d| d.total)).into());
        for (i, (n, z)) in self.sel.iter().map(eff).map(|(e, z)| (e.len() as i32, fmt_size(z))).enumerate() {
            if i == 0 {
                s.set_deep_n(n);
                s.set_deep_size(z.into());
            } else {
                s.set_tree_n(n);
                s.set_tree_size(z.into());
            }
        }
    }

    pub fn drives_out(&self, s: &DiskState) {
        let opts: Vec<Opt> = self
            .drives
            .iter()
            .map(|d| Opt { value: d.root.clone().into(), label: d.root.clone().into(), meta: trf("trống {size}", &[("size", &fmt_size(d.free))]).into() })
            .collect();
        s.set_drives(crate::util::model(opts));
        let d = self.drives.iter().find(|d| d.root == s.get_root().as_str());
        s.set_hdd(d.is_some_and(|d| d.hdd));
        s.set_total(d.map_or(0.0, |d| d.total as f32));
        s.set_free(d.map_or(0.0, |d| d.free as f32));
        s.set_used(d.map_or(0.0, |d| (d.total - d.free) as f32));
    }

    pub fn size_of(&self, mode: &str, path: &str) -> u64 {
        let rows: Box<dyn Iterator<Item = &Row>> =
            if mi(mode) == 0 { Box::new(self.groups.iter().flat_map(|g| g.rows.iter())) } else { Box::new(self.shown.iter()) };
        rows.into_iter().find(|r| r.path == path).map_or(0, |r| r.size)
    }

    /// Sau khi xoá: bỏ mục đã xoá (và mục con) hoặc còn sót khỏi lựa chọn
    pub fn drop_gone(&mut self, done: &[String], failed: &[String]) {
        for m in &mut self.sel {
            m.retain(|p, _| !(failed.contains(p) || done.iter().any(|d| p == d || under(p, d))));
        }
    }
}
