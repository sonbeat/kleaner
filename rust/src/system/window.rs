// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
//! Cửa sổ: sáng/tối + thanh tiêu đề, cỡ giao diện (nhân với DPI hệ thống), nhớ kích thước.
//! Kích thước lưu theo cỡ 100%, mở lại hay đổi cỡ thì nhân lại: đổi cỡ là cả cửa sổ to/nhỏ theo.
use crate::util;
use crate::{AppWindow, Theme};
use serde_json::Value;
use slint::platform::WindowEvent;
use slint::{ComponentHandle, LogicalSize, PhysicalPosition, PhysicalSize};
use std::cell::{Cell, RefCell};

const BASE: (f64, f64) = (1180.0, 780.0);
const MIN: (f64, f64) = (900.0, 600.0);
const FIT: f64 = 0.92;

thread_local! {
    static PREF: RefCell<String> = RefCell::new("dark".into());
    static OS_DARK: Cell<bool> = const { Cell::new(true) };
    static OS: Cell<f32> = const { Cell::new(1.0) };
    static ZOOM: Cell<f32> = const { Cell::new(0.9) };
    static CUR: Cell<f32> = const { Cell::new(0.0) };
    static LAST: Cell<Option<(f32, f32)>> = const { Cell::new(None) };
}

/// Sáng/tối hệ thống đang dùng, cho lựa chọn Tự động
fn system_dark() -> bool {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RegGetValueW};
        let w = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
        let (key, name) = (w(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize"), w("AppsUseLightTheme"));
        let (mut v, mut n) = (1u32, 4u32);
        let r = RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), RRF_RT_REG_DWORD, std::ptr::null_mut(), (&mut v as *mut u32).cast(), &mut n);
        r != 0 || v == 0
    }
    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("defaults")
            .args(["read", "-g", "AppleInterfaceStyle"])
            .output()
            .is_ok_and(|o| String::from_utf8_lossy(&o.stdout).contains("Dark"))
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    true
}

/// (rộng, cao) màn hình chính theo điểm logic; không biết thì coi như rất lớn
fn screen() -> (f64, f64) {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::UI::HiDpi::GetDpiForSystem;
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};
        let k = 96.0 / GetDpiForSystem().max(1) as f64;
        (GetSystemMetrics(SM_CXSCREEN) as f64 * k, GetSystemMetrics(SM_CYSCREEN) as f64 * k)
    }
    #[cfg(not(windows))]
    (100000.0, 100000.0)
}

/// Kẹp (rộng, cao) trong [cỡ tối thiểu × z, 92% màn hình]
fn fit(w: f64, h: f64, z: f64, sc: (f64, f64)) -> (f64, f64) {
    let cap = |s: f64| (s * FIT).round();
    let (mw, mh) = ((MIN.0 * z).round().min(cap(sc.0)), (MIN.1 * z).round().min(cap(sc.1)));
    (w.round().max(mw).min(cap(sc.0)), h.round().max(mh).min(cap(sc.1)))
}

/// Cỡ lúc mở app: cỡ lần trước × cỡ giao diện, không quá màn hình
fn start_size(saved: Option<(f64, f64)>, z: f64, sc: (f64, f64)) -> (f64, f64) {
    let (w, h) = saved.unwrap_or(BASE);
    fit(w.max(MIN.0) * z, h.max(MIN.1) * z, z, sc)
}

#[cfg(windows)]
fn hwnd(ui: &AppWindow) -> Option<windows_sys::Win32::Foundation::HWND> {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    match ui.window().window_handle().window_handle().ok()?.as_raw() {
        RawWindowHandle::Win32(h) => Some(h.hwnd.get() as _),
        _ => None,
    }
}

/// Thanh tiêu đề cùng màu nền, không chữ, không icon
#[cfg(windows)]
fn caption(ui: &AppWindow, dark: bool) {
    use windows_sys::Win32::Graphics::Dwm::DwmSetWindowAttribute;
    use windows_sys::Win32::UI::Controls::{SetWindowThemeAttribute, WTA_NONCLIENT, WTA_OPTIONS};
    use windows_sys::Win32::UI::WindowsAndMessaging::*;
    use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
    static BLANK: std::sync::OnceLock<isize> = std::sync::OnceLock::new();
    static BIG: std::sync::OnceLock<isize> = std::sync::OnceLock::new();
    let Some(h) = hwnd(ui) else { return };
    let (bg, fg) = if dark { (0x131313u32, 0xfefefeu32) } else { (0xf3eeecu32, 0x1b1818u32) };
    unsafe {
        for (attr, v) in [(20u32, dark as u32), (35, bg), (36, fg)] {
            DwmSetWindowAttribute(h, attr, (&v as *const u32).cast(), 4);
        }
        let opt = WTA_OPTIONS { dwFlags: 3, dwMask: 3 };
        SetWindowThemeAttribute(h, WTA_NONCLIENT, (&opt as *const WTA_OPTIONS).cast(), 8);
        let blank = *BLANK.get_or_init(|| CreateIcon(std::ptr::null_mut(), 16, 16, 1, 1, [0xffu8; 32].as_ptr(), [0u8; 32].as_ptr()) as isize);
        SendMessageW(h, WM_SETICON, ICON_SMALL as usize, blank);
        let big = *BIG.get_or_init(|| LoadImageW(GetModuleHandleW(std::ptr::null()), 1 as _, IMAGE_ICON, GetSystemMetrics(SM_CXICON), GetSystemMetrics(SM_CYICON), 0) as isize);
        SendMessageW(h, WM_SETICON, ICON_BIG as usize, big);
        SetWindowPos(h, std::ptr::null_mut(), 0, 0, 0, 0, SWP_NOSIZE | SWP_NOMOVE | SWP_NOZORDER | SWP_FRAMECHANGED);
    }
}

#[cfg(target_os = "macos")]
fn caption(ui: &AppWindow, dark: bool) {
    mac::style(ui, dark);
}

#[cfg(not(any(windows, target_os = "macos")))]
fn caption(_ui: &AppWindow, _dark: bool) {}

/// Sáng/tối đang áp dụng (theo cài đặt, Tự động thì theo hệ thống)
fn current_dark() -> bool {
    let pref = PREF.with(|p| p.borrow().clone());
    if pref == "auto" { OS_DARK.get() } else { pref != "light" }
}

/// macOS: thanh tiêu đề trong suốt, nội dung tràn lên sát mép trên, ba nút cửa sổ hạ thấp như app Mac mới
#[cfg(target_os = "macos")]
mod mac {
    use super::*;
    use objc2::rc::Retained;
    use objc2::runtime::AnyObject;
    use objc2::{class, msg_send};
    use objc2_foundation::NSString;

    const FULLSIZE: usize = 1 << 15; // NSWindowStyleMaskFullSizeContentView
    const FULLSCREEN: usize = 1 << 14; // NSWindowStyleMaskFullScreen
    const TITLE_HIDDEN: isize = 1; // NSWindowTitleHidden
    const UNIFIED: isize = 3; // NSWindowToolbarStyleUnified

    thread_local! {
        static DONE: Cell<bool> = const { Cell::new(false) };
        static LAST_FS: Cell<Option<bool>> = const { Cell::new(None) };
        static TIMER: RefCell<Option<slint::Timer>> = const { RefCell::new(None) };
    }

    /// NSWindow của cửa sổ Slint (lấy từ NSView)
    fn win(ui: &AppWindow) -> Option<*mut AnyObject> {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let RawWindowHandle::AppKit(h) = ui.window().window_handle().window_handle().ok()?.as_raw() else {
            return None;
        };
        let w: *mut AnyObject = unsafe {
            let view: &AnyObject = &*h.ns_view.as_ptr().cast::<AnyObject>();
            msg_send![view, window]
        };
        (!w.is_null()).then_some(w)
    }

    fn fullscreen(w: *mut AnyObject) -> bool {
        let m: usize = unsafe { msg_send![w, styleMask] };
        m & FULLSCREEN != 0
    }

    /// Thanh công cụ trống kiểu unified: đẩy ba nút cửa sổ xuống và lùi vào trong
    fn toolbar(w: *mut AnyObject) {
        unsafe {
            let cur: *mut AnyObject = msg_send![w, toolbar];
            if !cur.is_null() {
                return;
            }
            let id = NSString::from_str("kleaner");
            let raw: *mut AnyObject = msg_send![class!(NSToolbar), alloc];
            let raw: *mut AnyObject = msg_send![raw, initWithIdentifier: &*id];
            let Some(tb) = Retained::from_raw(raw) else { return };
            let _: () = msg_send![&*tb, setAllowsUserCustomization: false];
            let _: () = msg_send![&*tb, setShowsBaselineSeparator: false];
            let _: () = msg_send![w, setToolbar: &*tb];
            let _: () = msg_send![w, setToolbarStyle: UNIFIED];
        }
    }

    fn set_toolbar_visible(w: *mut AnyObject, on: bool) {
        unsafe {
            let tb: *mut AnyObject = msg_send![w, toolbar];
            if !tb.is_null() {
                let _: () = msg_send![tb, setVisible: on];
            }
        }
    }

    /// Thanh tiêu đề trong suốt, nền cửa sổ cùng màu giao diện, sáng/tối theo cài đặt
    pub fn style(ui: &AppWindow, dark: bool) {
        let Some(w) = win(ui) else { return };
        let auto = PREF.with(|p| p.borrow().as_str() == "auto");
        unsafe {
            let m: usize = msg_send![w, styleMask];
            let _: () = msg_send![w, setStyleMask: m | FULLSIZE];
            let _: () = msg_send![w, setTitlebarAppearsTransparent: true];
            let _: () = msg_send![w, setTitleVisibility: TITLE_HIDDEN];
            let ap: *mut AnyObject = if auto {
                std::ptr::null_mut()
            } else {
                let name = NSString::from_str(if dark { "NSAppearanceNameDarkAqua" } else { "NSAppearanceNameAqua" });
                msg_send![class!(NSAppearance), appearanceNamed: &*name]
            };
            let _: () = msg_send![w, setAppearance: ap];
            let (r, g, b) = if dark { (0x13, 0x13, 0x13) } else { (0xec, 0xee, 0xf3) };
            let c: *mut AnyObject = msg_send![class!(NSColor),
                colorWithSRGBRed: r as f64 / 255.0, green: g as f64 / 255.0, blue: b as f64 / 255.0, alpha: 1.0f64];
            let _: () = msg_send![w, setBackgroundColor: c];
        }
        toolbar(w);
    }

    /// Chừa chỗ cho ba nút cửa sổ (72pt tính từ mép trên). Đơn vị logic của Slint = Z pt (Z = cỡ giao diện),
    /// nên khoảng cách đổi theo Z. Full màn hình không có ba nút nên bỏ chỗ chừa.
    pub fn insets(ui: &AppWindow, fs: bool) {
        let z = ZOOM.get() as f64;
        let (side, page) = if fs { (8.0, 0.0) } else { ((72.0 / z - 16.0).max(0.0), (72.0 / z - 24.0).max(0.0)) };
        let t = ui.global::<Theme>();
        t.set_mac_inset(side as f32);
        t.set_mac_page_inset(page as f32);
    }

    /// Chạy định kỳ: khi cửa sổ đã có, áp kiểu một lần, rồi theo dõi vào/ra full màn hình
    fn tick(ui: &AppWindow) {
        let Some(w) = win(ui) else { return };
        let fs = fullscreen(w);
        if !DONE.get() || LAST_FS.get() != Some(fs) {
            style(ui, current_dark());
            set_toolbar_visible(w, !fs);
            LAST_FS.set(Some(fs));
            DONE.set(true);
            insets(ui, fs);
        }
    }

    pub fn start(ui: &AppWindow) {
        let weak = ui.as_weak();
        let timer = slint::Timer::default();
        timer.start(slint::TimerMode::Repeated, std::time::Duration::from_millis(100), move || {
            if let Some(ui) = weak.upgrade() {
                tick(&ui);
            }
        });
        TIMER.with(|t| *t.borrow_mut() = Some(timer));
    }

    /// Ssau khi đổi cỡ giao diện: tính lại khoảng chừa
    pub fn refresh(ui: &AppWindow) {
        insets(ui, LAST_FS.get().unwrap_or(false));
    }
}

#[cfg(target_os = "macos")]
fn mac_refresh(ui: &AppWindow) {
    mac::refresh(ui);
}

#[cfg(not(target_os = "macos"))]
fn mac_refresh(_ui: &AppWindow) {}

/// Tô giao diện + thanh tiêu đề theo cài đặt; Tự động thì theo hệ thống
pub fn apply_theme(ui: &AppWindow, pref: &str) {
    PREF.with(|p| *p.borrow_mut() = pref.into());
    let dark = if pref == "auto" { OS_DARK.get() } else { pref != "light" };
    ui.global::<Theme>().set_dark(dark);
    caption(ui, dark);
}

fn apply_scale(ui: &AppWindow) {
    let w = ui.window();
    let cur = OS.get() * ZOOM.get();
    CUR.set(cur);
    w.dispatch_event(WindowEvent::ScaleFactorChanged { scale_factor: cur });
    let s = w.size();
    if s.width > 0 && s.height > 0 {
        w.dispatch_event(WindowEvent::Resized { size: s.to_logical(cur) });
    }
}

/// Slint vừa đặt hệ số theo DPI hệ thống (mở cửa sổ, đổi màn hình): nhân lại với cỡ giao diện
fn scale_seen(ui: &AppWindow, sf: f32) {
    if sf != CUR.get() {
        OS.set(sf);
        apply_scale(ui);
    }
}

fn odd(ui: &AppWindow) -> bool {
    let w = ui.window();
    w.is_maximized() || w.is_minimized() || w.is_fullscreen()
}

/// Đổi cỡ giao diện: cửa sổ co giãn cùng tỉ lệ, giữ nguyên tâm, không quá màn hình
pub fn rescale(ui: &AppWindow, new: f32) {
    let old = ZOOM.replace(new);
    if old == new {
        return;
    }
    let w = ui.window();
    let (p0, pos) = (w.size(), w.position());
    apply_scale(ui);
    mac_refresh(ui);
    if odd(ui) || p0.width == 0 {
        return;
    }
    let os = OS.get() as f64;
    let k = new as f64 / old as f64;
    let (dw, dh) = fit(p0.width as f64 / os * k, p0.height as f64 / os * k, new as f64, screen());
    let (pw, ph) = ((dw * os).round() as i32, (dh * os).round() as i32);
    w.set_size(PhysicalSize::new(pw as u32, ph as u32));
    let x = pos.x + (p0.width as i32 - pw).div_euclid(2);
    let y = pos.y + (p0.height as i32 - ph).div_euclid(2);
    w.set_position(PhysicalPosition::new(if pos.x >= 0 { x.max(0) } else { x }, if pos.y >= 0 { y.max(0) } else { y }));
}

/// Cỡ cửa sổ gần nhất (không tính lúc phóng to / thu nhỏ), theo cỡ 100%
fn track(ui: &AppWindow) {
    let s = ui.window().size();
    let (os, cur) = (OS.get(), CUR.get());
    if !odd(ui) && cur > 0.0 && s.width as f32 / os >= 500.0 && s.height as f32 / os >= 350.0 {
        LAST.set(Some((s.width as f32 / cur, s.height as f32 / cur)));
    }
}

pub fn save_size() {
    if let Some((w, h)) = LAST.get() {
        util::set_pref("size", serde_json::json!([w.round() as i64, h.round() as i64]));
    }
}

pub fn init(ui: &AppWindow, pref: &str, zoom: f32) {
    OS_DARK.set(system_dark());
    ZOOM.set(zoom);
    apply_theme(ui, pref);
    #[cfg(target_os = "macos")]
    mac::start(ui);
    let saved = util::prefs().get("size").and_then(Value::as_array).filter(|a| a.len() == 2).and_then(|a| Some((a[0].as_f64()?, a[1].as_f64()?)));
    let (w, h) = start_size(saved, zoom as f64, screen());
    ui.window().set_size(LogicalSize::new(w as f32, h as f32));
    let s = ui.global::<crate::SystemState>();
    let weak = ui.as_weak();
    s.on_os_theme(move |dark| {
        let weak = weak.clone();
        slint::Timer::single_shot(std::time::Duration::ZERO, move || {
            let Some(ui) = weak.upgrade() else { return };
            OS_DARK.set(dark);
            apply_theme(&ui, &PREF.with(|p| p.borrow().clone()));
            scale_seen(&ui, ui.window().scale_factor());
        });
    });
    let weak = ui.as_weak();
    s.on_scale_seen(move |sf| {
        let weak = weak.clone();
        slint::Timer::single_shot(std::time::Duration::ZERO, move || {
            if let Some(ui) = weak.upgrade() {
                scale_seen(&ui, sf);
            }
        });
    });
    let weak = ui.as_weak();
    s.on_resized(move || track(&weak.unwrap()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        let big = (100000.0, 100000.0);
        assert_eq!(start_size(None, 0.9, big), (1062.0, 702.0));
        assert_eq!(start_size(Some((800.0, 500.0)), 1.0, big), (900.0, 600.0));
        assert_eq!(start_size(Some((1500.0, 900.0)), 1.1, big), (1650.0, 990.0));
        assert_eq!(start_size(None, 1.1, (1280.0, 720.0)), (1178.0, 662.0));
        assert_eq!(fit(1062.0 * 1.1 / 0.9, 702.0 * 1.1 / 0.9, 1.1, big), (1298.0, 858.0));
        assert_eq!(fit(500.0, 300.0, 0.8, big), (720.0, 480.0));
    }
}
