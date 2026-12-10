// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
//! Cài đặt (sáng/tối, cỡ giao diện, ngôn ngữ), màn chào lần đầu, cập nhật, giấy phép.
mod update;
mod window;

use crate::util::{self, set_pref};
use crate::{AppWindow, SystemState, Theme};
use serde_json::Value;
use slint::ComponentHandle;

const SCALES: [f64; 4] = [0.8, 0.9, 1.0, 1.1];
const DEFAULT_SCALE: f64 = 0.9;
const THEMES: [&str; 3] = ["light", "dark", "auto"];

struct Prefs {
    theme: String,
    lang: String,
    scale: f64,
    first: bool,
}

fn read() -> Prefs {
    let s = util::prefs();
    let get = |k: &str, d: &str| s.get(k).and_then(Value::as_str).unwrap_or(d).to_string();
    let scale = s.get("scale").and_then(Value::as_f64).filter(|v| SCALES.contains(v)).unwrap_or(DEFAULT_SCALE);
    Prefs { theme: get("theme", "dark"), lang: get("lang", "vi"), scale, first: !s.contains_key("lang") }
}

fn open_license() {
    let exe = util::exe_dir();
    let dev = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().map(|p| p.join("LICENSE"));
    let found = [Some(exe.join("LICENSE")), Some(exe.join("notices").join("LICENSE.txt")), dev].into_iter().flatten().find(|p| p.exists());
    if let Some(p) = found {
        util::open_path(&p.to_string_lossy(), false);
    }
}

pub fn init(ui: &AppWindow) {
    let p = read();
    util::set_lang(&p.lang);
    ui.global::<Theme>().set_mac(util::IS_MAC);
    let s = ui.global::<SystemState>();
    s.set_theme(p.theme.as_str().into());
    s.set_lang(p.lang.as_str().into());
    s.set_scale(p.scale.to_string().into());
    window::init(ui, &p.theme, p.scale as f32);
    update::init(ui);
    s.on_open_license(open_license);
    s.on_open_url(|u| util::open_path(&u, false));

    let weak = ui.as_weak();
    s.on_pick_theme(move |v| {
        if THEMES.contains(&v.as_str()) {
            set_pref("theme", v.as_str().into());
            window::apply_theme(&weak.unwrap(), &v);
        }
    });
    let weak = ui.as_weak();
    s.on_pick_scale(move |v| {
        if let Some(z) = v.parse::<f64>().ok().filter(|z| SCALES.contains(z)) {
            set_pref("scale", z.into());
            window::rescale(&weak.unwrap(), z as f32);
        }
    });
    s.on_pick_lang(|v| {
        if ["vi", "en"].contains(&v.as_str()) && read().lang != v.as_str() {
            set_pref("lang", v.as_str().into());
            util::set_lang(&v);
        }
    });

    let weak = ui.as_weak();
    s.on_preview(move |lang, theme| {
        util::set_lang(&lang);
        window::apply_theme(&weak.unwrap(), &theme);
    });
    let weak = ui.as_weak();
    s.on_start(move |lang, theme| {
        let ui = weak.unwrap();
        set_pref("theme", theme.as_str().into());
        set_pref("lang", lang.as_str().into());
        let s = ui.global::<SystemState>();
        s.set_theme(theme);
        s.set_lang(lang);
        s.set_onboarding(false);
        update::check(&ui, true);
    });

    if p.first {
        s.set_onboarding(true);
        s.invoke_preview("vi".into(), "dark".into());
    } else {
        update::check(ui, true);
    }
}

pub fn exit(_ui: &AppWindow) {
    window::save_size();
    update::run_pending();
}
