// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
use crate::{AppWindow, SystemState};
use slint::ComponentHandle;

pub fn init(ui: &AppWindow) {
    let p = crate::util::prefs();
    crate::util::set_lang(p.get("lang").and_then(|v| v.as_str()).unwrap_or("vi"));
    ui.global::<SystemState>().on_open_license(|| crate::util::open_path(&crate::util::exe_dir().join("LICENSE").to_string_lossy(), false));
}

pub fn exit(_ui: &AppWindow) {}
