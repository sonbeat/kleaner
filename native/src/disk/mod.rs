// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
use crate::AppWindow;

pub fn init(_ui: &AppWindow) {}

// chạy ở chế độ helper (quyền admin) thì trả mã thoát
pub fn helper_mode() -> Option<i32> {
    None
}

pub fn shutdown() {}
