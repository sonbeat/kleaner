// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

slint::include_modules!();

mod apps;
mod disk;
mod health;
mod quick;
mod system;
mod util;

fn main() -> Result<(), slint::PlatformError> {
    if let Some(code) = disk::helper_mode() {
        std::process::exit(code);
    }
    slint::BackendSelector::new().backend_name("winit-skia-software".into()).select()?;
    let ui = AppWindow::new()?;
    util::init(&ui);
    system::init(&ui);
    quick::init(&ui);
    disk::init(&ui);
    apps::init(&ui);
    health::init(&ui);
    ui.run()?;
    disk::shutdown();
    system::exit(&ui);
    Ok(())
}
