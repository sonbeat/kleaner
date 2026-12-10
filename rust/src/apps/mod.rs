// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
mod icons;
#[cfg(target_os = "macos")]
mod mac;
#[cfg(windows)]
mod win;

use crate::util::{self, tr, trf};
use crate::{App, AppRow, AppWindow, AppsState};
use slint::{ComponentHandle, Model, VecModel, Weak};
use std::cell::{Cell, RefCell};
use std::rc::Rc;

#[derive(Clone, Debug)]
pub struct InstalledApp {
    pub name: String,
    pub size: u64,
    pub location: String,
    #[cfg_attr(not(windows), allow(dead_code))]
    pub uninstall: String,
    pub installed: Option<f64>,
    pub last_used: Option<f64>,
    pub icon: String,
}

thread_local! {
    static APPS: RefCell<Vec<InstalledApp>> = const { RefCell::new(Vec::new()) };
    static ROWS: Rc<VecModel<AppRow>> = Rc::new(VecModel::default());
    static ROWS_REST: Rc<VecModel<AppRow>> = Rc::new(VecModel::default());
    static N_OLD: Cell<usize> = const { Cell::new(0) };
    static GEN: Cell<u32> = const { Cell::new(0) };
    static STARTED: Cell<bool> = const { Cell::new(false) };
}

fn now() -> f64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs_f64()).unwrap_or(0.0)
}

/// Lâu không mở, lớn trước
#[cfg_attr(not(test), allow(dead_code))]
pub fn unused_apps(apps: Vec<InstalledApp>, days: u32, now: f64) -> Vec<InstalledApp> {
    let mut out: Vec<InstalledApp> = apps.into_iter().filter(|a| is_unused(a, days, now)).collect();
    out.sort_by_key(|a| std::cmp::Reverse(a.size));
    out
}

/// Lâu không mở: lần mở cuối cách đây hơn `days` ngày; chưa thấy mở thì xét ngày cài
pub fn is_unused(a: &InstalledApp, days: u32, now: f64) -> bool {
    let cutoff = now - days as f64 * 86400.0;
    let nz = |t: Option<f64>| t.filter(|t| *t != 0.0);
    match nz(a.last_used) {
        Some(t) => t < cutoff,
        None => nz(a.installed).is_some_and(|t| t < cutoff),
    }
}

fn installed_apps() -> Vec<InstalledApp> {
    #[cfg(windows)]
    return win::installed_apps();
    #[cfg(target_os = "macos")]
    return mac::mac_apps();
    #[allow(unreachable_code)]
    Vec::new()
}

fn ago(t: Option<f64>) -> String {
    let Some(t) = t.filter(|t| *t != 0.0) else { return tr("Chưa thấy mở") };
    let fmt = if util::is_vi() { "%-d/%-m/%Y" } else { "%d/%m/%Y" };
    let date = chrono::DateTime::from_timestamp(t as i64, 0)
        .map(|d| d.with_timezone(&chrono::Local).format(fmt).to_string())
        .unwrap_or_default();
    let days = ((now() - t) / 86400.0).floor() as i64;
    trf("Mở lần cuối {date} ({days} ngày)", &[("date", &date), ("days", &days)])
}

fn row(a: &InstalledApp, idx: usize, unused: bool) -> AppRow {
    AppRow {
        name: a.name.clone().into(),
        size: a.size as f32,
        ago: ago(a.last_used).into(),
        icon: Default::default(),
        idx: idx as i32,
        unused,
    }
}

/// Sửa một dòng theo chỉ số trong danh sách đầy đủ (0..n_old là phần lâu không dùng)
fn with_row(i: usize, f: impl FnOnce(&mut AppRow)) {
    let n = N_OLD.get();
    let (m, j) = if i < n { (ROWS.with(|r| r.clone()), i) } else { (ROWS_REST.with(|r| r.clone()), i - n) };
    if let Some(mut x) = m.row_data(j) {
        f(&mut x);
        m.set_row_data(j, x);
    }
}

pub fn init(ui: &AppWindow) {
    let s = ui.global::<AppsState>();
    s.set_old_apps(ROWS.with(|r| r.clone()).into());
    s.set_rest_apps(ROWS_REST.with(|r| r.clone()).into());
    let w = ui.as_weak();
    s.on_shown({
        let w = w.clone();
        move || {
            if !STARTED.replace(true) {
                load(&w);
            }
        }
    });
    s.on_refresh({
        let w = w.clone();
        move || load(&w)
    });
    s.on_uninstall(move |i| remove(&w, i as usize));
    util::on_lang(|| {
        APPS.with_borrow(|apps| {
            for (i, a) in apps.iter().enumerate() {
                with_row(i, |x| x.ago = ago(a.last_used).into());
            }
        })
    });
    if ui.global::<App>().get_page() == "apps" {
        s.invoke_shown();
    }
}

/// App giải nén (Keka, The Unarchiver, BetterZip, WinRAR...): không đưa vào danh sách Ứng dụng
pub fn is_archiver(name: &str) -> bool {
    let n = name.to_lowercase();
    ["keka", "the unarchiver", "unarchiver", "betterzip", "winrar", "7-zip", "7zip", "peazip", "zipeg", "stuffit", "archive utility"]
        .iter()
        .any(|k| n.contains(k))
}

fn load(w: &Weak<AppWindow>) {
    let Some(ui) = w.upgrade() else { return };
    STARTED.set(true);
    let g = GEN.get() + 1;
    GEN.set(g);
    let s = ui.global::<AppsState>();
    s.set_loading(true);
    s.set_total(0.0);
    ROWS.with(|r| r.set_vec(Vec::new()));
    ROWS_REST.with(|r| r.set_vec(Vec::new()));
    ui.global::<App>().set_busy_apps(true);
    let w = w.clone();
    util::bg(
        || {
            // Toàn bộ app, sắp theo dung lượng; app lâu không dùng đưa lên đầu, phần còn lại theo sau
            let now = now();
            let mut all = installed_apps();
            all.retain(|a| !is_archiver(&a.name));
            all.sort_by_key(|a| std::cmp::Reverse(a.size));
            let (mut old, rest): (Vec<InstalledApp>, Vec<InstalledApp>) =
                all.into_iter().partition(|a| is_unused(a, 60, now));
            let n_old = old.len();
            old.extend(rest);
            (old, n_old)
        },
        move |(apps, n_old)| {
            let Some(ui) = w.upgrade() else { return };
            if GEN.get() != g {
                return;
            }
            let s = ui.global::<AppsState>();
            N_OLD.set(n_old);
            s.set_old_count(n_old as i32);
            s.set_total(apps[..n_old].iter().map(|a| a.size).sum::<u64>() as f32);
            ROWS.with(|r| r.set_vec(apps[..n_old].iter().enumerate().map(|(i, a)| row(a, i, true)).collect::<Vec<_>>()));
            ROWS_REST.with(|r| {
                r.set_vec(apps[n_old..].iter().enumerate().map(|(j, a)| row(a, n_old + j, false)).collect::<Vec<_>>())
            });
            s.set_loading(false);
            ui.global::<App>().set_busy_apps(false);
            let specs: Vec<(String, String)> =
                apps.iter().map(|a| (if a.icon.is_empty() { &a.location } else { &a.icon }.clone(), a.location.clone())).collect();
            APPS.replace(apps);
            util::bg(
                move || specs.iter().enumerate().map(|(i, (s, f))| icons::get(s, f, i)).collect::<Vec<_>>(),
                move |raws| {
                    if GEN.get() != g {
                        return;
                    }
                    for (i, raw) in raws.into_iter().enumerate() {
                        if let Some(raw) = raw {
                            with_row(i, |x| x.icon = icons::image(raw));
                        }
                    }
                },
            );
        },
    );
}

fn remove(w: &Weak<AppWindow>, i: usize) {
    let Some(ui) = w.upgrade() else { return };
    let Some(a) = APPS.with_borrow(|v| v.get(i).cloned()) else { return };
    let win = util::IS_WIN;
    let ask = util::Ask {
        title: trf("Gỡ {name}?", &[("name", &a.name)]),
        body: tr(if win {
            "Kleaner sẽ mở trình gỡ cài đặt của chính app này. Làm theo hướng dẫn trong đó."
        } else {
            "Chuyển app vào Thùng rác. Dữ liệu của app trong ~/Library vẫn giữ."
        }),
        ok: tr(if win { "Gỡ cài đặt" } else { "Chuyển vào Thùng rác" }),
        ..Default::default()
    };
    let w = w.clone();
    util::confirm(&ui, ask, move |ok| {
        if !ok {
            return;
        }
        util::bg(
            move || uninstall(&a),
            move |(msg, reload)| {
                let Some(ui) = w.upgrade() else { return };
                ui.global::<AppsState>().set_msg(msg.into());
                if reload {
                    load(&w);
                }
            },
        );
    });
}

fn uninstall(a: &InstalledApp) -> (String, bool) {
    #[cfg(windows)]
    let r = win::uninstall(&a.uninstall).map(|_| trf("Đã mở trình gỡ {name}.", &[("name", &a.name)])).map_err(|e| e.to_string());
    #[cfg(target_os = "macos")]
    let r = trash::delete(&a.location).map(|_| trf("Đã chuyển {name} vào Thùng rác.", &[("name", &a.name)])).map_err(|e| e.to_string());
    #[cfg(not(any(windows, target_os = "macos")))]
    let r: Result<String, String> = Err("unsupported".into());
    match r {
        Ok(m) => (m, util::IS_MAC),
        Err(e) => (trf("Không gỡ được {name}: {err}", &[("name", &a.name), ("err", &e)]), false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(size: u64, installed: Option<f64>, last: Option<f64>) -> InstalledApp {
        InstalledApp { name: size.to_string(), size, location: String::new(), uninstall: String::new(), installed, last_used: last, icon: String::new() }
    }

    #[test]
    fn unused() {
        let now = 1_000_000_000.0;
        let old = now - 61.0 * 86400.0;
        let new = now - 10.0 * 86400.0;
        let v = unused_apps(vec![app(1, Some(old), None), app(5, None, Some(old)), app(9, Some(old), Some(new)), app(7, None, None)], 60, now);
        assert_eq!(v.iter().map(|a| a.size).collect::<Vec<_>>(), [5, 1]);
    }
}
