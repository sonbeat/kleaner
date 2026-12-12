// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
mod disks;

use crate::util::{self, fmt_num, fmt_size, tr, trf};
use crate::{App, AppWindow, HealthDisk, HealthState, HealthStat, HealthVol};
use disks::{Disk, Level, Vol};
use slint::{Color, ComponentHandle, Weak};
use std::cell::{Cell, RefCell};

thread_local! {
    static LAST: RefCell<Option<(Vec<Disk>, Vec<Vol>)>> = const { RefCell::new(None) };
    static STARTED: Cell<bool> = const { Cell::new(false) };
}

pub fn init(ui: &AppWindow) {
    let s = ui.global::<HealthState>();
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
    s.on_elevate({
        let w = w.clone();
        move || elevate(&w)
    });
    s.on_ignore({
        let w = w.clone();
        move |key| ignore(&w, key.into())
    });
    s.on_unignore({
        let w = w.clone();
        move |key| {
            let mut m = oks();
            m.remove(key.as_str());
            util::set_pref(OK_KEY, m.into());
            if let Some(ui) = w.upgrade() {
                push(&ui);
            }
        }
    });
    util::on_lang({
        let w = w.clone();
        move || {
            if let Some(ui) = w.upgrade() {
                push(&ui);
            }
        }
    });
    if std::env::args().any(|a| a == "--health") {
        ui.global::<App>().set_page("health".into());
    }
    if ui.global::<App>().get_page() == "health" {
        s.invoke_shown();
    }
}

fn load(w: &Weak<AppWindow>) {
    let Some(ui) = w.upgrade() else { return };
    STARTED.set(true);
    ui.global::<HealthState>().set_loading(true);
    ui.global::<App>().set_busy_health(true);
    let w = w.clone();
    util::bg(
        || (disks::disks(), disks::volumes()),
        move |r| {
            let Some(ui) = w.upgrade() else { return };
            LAST.replace(Some(r));
            push(&ui);
            ui.global::<HealthState>().set_loading(false);
            ui.global::<App>().set_busy_health(false);
        },
    );
}

/// Mở lại bằng quyền admin
fn elevate(w: &Weak<AppWindow>) {
    let Some(ui) = w.upgrade() else { return };
    ui.global::<HealthState>().set_asking(true);
    let w = w.clone();
    util::bg(
        || util::relaunch_as_admin("--health"),
        move |ok| {
            if let Some(ui) = w.upgrade() {
                ui.global::<HealthState>().set_asking(false);
            }
            if ok {
                let _ = slint::quit_event_loop();
            }
        },
    );
}

const OK_KEY: &str = "health_ok";

fn oks() -> serde_json::Map<String, serde_json::Value> {
    util::prefs().get(OK_KEY).and_then(|v| v.as_object().cloned()).unwrap_or_default()
}

fn snap(m: &serde_json::Map<String, serde_json::Value>, key: &str, d: &Disk) -> Option<Disk> {
    m.get(key).and_then(|v| serde_json::from_value::<Disk>(v.clone()).ok()).filter(|o| d.same(o))
}

fn ignore(w: &Weak<AppWindow>, key: String) {
    let Some(ui) = w.upgrade() else { return };
    let found = LAST.with_borrow(|l| {
        let ds = &l.as_ref()?.0;
        disks::keys(ds).iter().position(|k| *k == key).map(|i| ds[i].clone())
    });
    let Some(d) = found else { return };
    let old = snap(&oks(), &key, &d).unwrap_or_default();
    let ask = util::Ask {
        title: tr("Bỏ qua cảnh báo?"),
        body: trf("Lần quét sau không báo lại các lỗi này của {name}, trừ khi nặng hơn.", &[("name", &d.name.clone().unwrap_or_default())]),
        lines: d.verdict(&old).1,
        ok: tr("Bỏ qua"),
        ..Default::default()
    };
    let w = w.clone();
    util::confirm(&ui, ask, move |yes| {
        let Some(ui) = w.upgrade().filter(|_| yes) else { return };
        let mut m = oks();
        m.insert(key, serde_json::to_value(d.worst(&old)).unwrap_or_default());
        util::set_pref(OK_KEY, m.into());
        push(&ui);
    });
}

fn push(ui: &AppWindow) {
    LAST.with_borrow(|l| {
        let Some((ds, vs)) = l else { return };
        let admin = util::is_admin();
        let s = ui.global::<HealthState>();
        s.set_can_elevate(util::IS_WIN && !admin);
        let oks = oks();
        let rows = ds.iter().zip(disks::keys(ds)).map(|(d, k)| disk_row(d, admin, snap(&oks, &k, d), k)).collect();
        s.set_disks(util::model(rows));
        s.set_vols(util::model(vs.iter().map(vol_row).collect()));
    });
}

fn disk_row(d: &Disk, admin: bool, ok: Option<Disk>, key: String) -> HealthDisk {
    let ignored = ok.is_some();
    let (level, issues) = d.verdict(&ok.unwrap_or_default());
    let ignored = ignored && (matches!(level, Level::Ignored) || !issues.is_empty());
    let (text, tint) = match level {
        Level::Ok => ("Tốt", 0x34d399),
        Level::Warn => ("Cảnh báo", 0xfbbf24),
        Level::Bad => ("Nên thay ổ", 0xef4444),
        Level::Unknown => ("Không rõ", 0x6e6e6e),
        Level::Ignored => ("Đã bỏ qua", 0xa1a1aa),
    };
    let pct = d.health_pct();
    let media = d.media.as_deref().unwrap_or("");
    let mut kind = vec![if !media.is_empty() && media != "Unspecified" { media.to_string() } else { tr("Không rõ loại") }];
    kind.extend(d.bus.clone().filter(|b| !b.is_empty()));
    kind.push(fmt_size(d.size.unwrap_or(0)));
    let mut stats = Vec::new();
    let mut stat = |label: String, value: String| stats.push(HealthStat { label: label.into(), value: value.into() });
    if let Some(p) = pct {
        stat(tr("Sức khoẻ"), format!("{p}%"));
    }
    if let Some(t) = d.temp {
        let label = match d.temp_max.filter(|m| *m != 0) {
            Some(m) => trf("Nhiệt độ · cao nhất {max}°C", &[("max", &m)]),
            None => tr("Nhiệt độ"),
        };
        stat(label, format!("{t}°C"));
    }
    if let Some(h) = d.hours {
        stat(tr("Giờ chạy"), fmt_num(h.max(0) as u64));
    }
    if d.has_smart() {
        stat(tr("Lỗi đọc/ghi"), d.errors().to_string());
    }
    let note = if util::IS_MAC {
        "macOS chỉ cho biết ổ còn tốt hay đang hỏng."
    } else if admin {
        "Ổ này không cung cấp % sức khoẻ, nhiệt độ."
    } else {
        "% sức khoẻ, nhiệt độ, lỗi đọc/ghi cần quyền admin."
    };
    HealthDisk {
        name: d.name.clone().unwrap_or_default().into(),
        key: key.into(),
        ignored,
        kind: kind.join(" · ").into(),
        badge: (tr(text) + &pct.map(|p| format!(" {p}%")).unwrap_or_default()).into(),
        tint: Color::from_argb_encoded(0xff00_0000 | tint),
        smart: d.has_smart(),
        stats: util::model(stats),
        note: tr(note).into(),
        issues: issues.join("; ").into(),
    }
}

fn vol_row(v: &Vol) -> HealthVol {
    let low = (v.free as f64) < v.total as f64 * 0.1;
    let mut text = trf("trống {free} / {total}", &[("free", &fmt_size(v.free)), ("total", &fmt_size(v.total))]);
    if low && v.total > 0 {
        text += &trf(" · còn {pct}%", &[("pct", &(v.free * 100 / v.total))]);
    }
    HealthVol {
        root: v.root.clone().into(),
        used: if v.total > 0 { (v.total - v.free.min(v.total)) as f32 / v.total as f32 } else { 0.0 },
        text: text.into(),
        low,
    }
}
