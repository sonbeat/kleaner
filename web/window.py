# Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
"""Cửa sổ app: thanh tiêu đề theo sáng/tối, co giãn theo cỡ giao diện, nhớ kích thước người dùng kéo.

Kích thước lưu theo cỡ 100% (chia cho cỡ giao diện), mở lại hay đổi cỡ thì nhân lại, nên đổi cỡ giao diện là
cả cửa sổ to/nhỏ theo chứ không chỉ chữ.
"""

import ctypes
import subprocess
import threading

from core.common import IS_MAC, IS_WIN

BG = {"dark": "#131313", "light": "#eceef3"}
FG = {"dark": "#fefefe", "light": "#18181b"}
BASE, MIN = (1180, 780), (900, 600)  # cửa sổ ở cỡ 100%
FIT = 0.92  # cửa sổ không to quá 92% màn hình


def _ref(h: str) -> int:
    return int(h[5:7] + h[3:5] + h[1:3], 16)


def _screen() -> tuple:
    """(rộng, cao) màn hình chính theo điểm ảnh logic; không đọc được thì coi như rất lớn."""
    try:
        import webview
        sc = webview.screens() if callable(webview.screens) else webview.screens
        return sc[0].width, sc[0].height
    except Exception:
        return 100000, 100000


def system_theme() -> str:
    """Sáng/tối hệ thống đang dùng ("light"/"dark"), cho lựa chọn Tự động."""
    try:
        if IS_MAC:
            r = subprocess.run(["defaults", "read", "-g", "AppleInterfaceStyle"], capture_output=True, text=True,
                               timeout=3)
            return "dark" if "Dark" in r.stdout else "light"
        if IS_WIN:
            import winreg
            with winreg.OpenKey(winreg.HKEY_CURRENT_USER,
                                r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize") as k:
                return "light" if winreg.QueryValueEx(k, "AppsUseLightTheme")[0] else "dark"
    except Exception:
        pass
    return "dark"


def effective(pref: str) -> str:
    return system_theme() if pref == "auto" else pref


def start_size(saved, z: float) -> tuple:
    """(rộng, cao, cỡ tối thiểu) lúc mở app: cỡ lần trước × cỡ giao diện, không quá màn hình."""
    w, h = saved if isinstance(saved, list) and len(saved) == 2 else BASE
    sw, sh = _screen()
    mw, mh = min(round(MIN[0] * z), round(sw * FIT)), min(round(MIN[1] * z), round(sh * FIT))
    w = min(max(round(max(w, MIN[0]) * z), mw), round(sw * FIT))
    h = min(max(round(max(h, MIN[1]) * z), mh), round(sh * FIT))
    return w, h, (mw, mh)


class WindowMixin:
    _win = None
    _size = None  # cỡ cửa sổ gần nhất (không tính lúc phóng to toàn màn hình / thu xuống thanh Dock)
    _odd = False

    def _track(self):
        ev = self._win.events
        ev.resized += self._on_resize
        ev.maximized += lambda: setattr(self, "_odd", True)
        ev.minimized += lambda: setattr(self, "_odd", True)
        ev.restored += lambda: setattr(self, "_odd", False)

    def _on_resize(self, width, height):
        if not self._odd and width >= 500 and height >= 350:
            self._size = (int(width), int(height))

    def save_size(self, z: float):
        """Gọi sau khi cửa sổ đóng: lưu cỡ theo 100% để lần sau mở lại đúng cỡ."""
        if self._size:
            self._pref("size", [round(self._size[0] / z), round(self._size[1] / z)], None)

    def _set_min(self, w: int, h: int):
        native = self._win.native
        try:
            if IS_MAC:
                import AppKit
                from PyObjCTools import AppHelper
                AppHelper.callAfter(native.setMinSize_, AppKit.NSSize(w, h))
            elif IS_WIN:
                from System import Func, Type
                from System.Drawing import Size

                def apply():
                    s = native._scale  # MinimumSize tính theo điểm ảnh thật
                    native.MinimumSize = Size(int(w * s), int(h * s))
                native.Invoke(Func[Type](apply))
        except Exception:
            pass

    def _rescale(self, old: float, new: float):
        """Đổi cỡ giao diện: cửa sổ co giãn cùng tỉ lệ, giữ nguyên tâm, không quá màn hình."""
        win = self._win
        if not win or old == new:
            return
        try:
            sw, sh = _screen()
            mw, mh = min(round(MIN[0] * new), round(sw * FIT)), min(round(MIN[1] * new), round(sh * FIT))
            if self._odd:  # đang toàn màn hình: chỉ đổi cỡ tối thiểu
                return self._set_min(mw, mh)
            w0, h0 = self._size or (win.width, win.height)
            x0, y0 = win.x, win.y
            w = min(max(round(w0 * new / old), mw), round(sw * FIT))
            h = min(max(round(h0 * new / old), mh), round(sh * FIT))
            if new < old:
                self._set_min(mw, mh)  # thu nhỏ: hạ cỡ tối thiểu trước
            win.resize(w, h)
            if new > old:
                self._set_min(mw, mh)
            x, y = x0 + (w0 - w) // 2, y0 + (h0 - h) // 2  # giữ tâm cửa sổ
            win.move(max(0, x) if x0 >= 0 else x, max(0, y) if y0 >= 0 else y)  # màn phụ bên trái có x âm
        except Exception:
            pass

    def _apply_theme(self, pref: str):
        """Tô thanh tiêu đề / nền cửa sổ theo cài đặt; Tự động thì theo hệ thống."""
        self._caption(effective(pref), pref == "auto")

    def _mac_bar(self, theme: str, auto: bool = False):
        """macOS: thanh tiêu đề trong suốt, giao diện tràn lên sát mép trên (như Windows tô cùng màu nền).
        Tự động: để cửa sổ theo hệ thống (appearance = None) thì giao diện web mới nhận được đổi sáng/tối."""
        import AppKit
        from PyObjCTools import AppHelper
        w = self._win.native

        def apply():
            w.setStyleMask_(w.styleMask() | AppKit.NSWindowStyleMaskFullSizeContentView)
            w.setTitlebarAppearsTransparent_(True)
            w.setTitleVisibility_(AppKit.NSWindowTitleHidden)
            if not w.toolbar():  # thanh công cụ trống kiểu unified: 3 nút cửa sổ thấp và lùi vào như app Mac mới
                bar = AppKit.NSToolbar.alloc().initWithIdentifier_("kleaner")
                bar.setAllowsUserCustomization_(False)
                bar.setShowsBaselineSeparator_(False)
                w.setToolbar_(bar)
            if w.respondsToSelector_("setToolbarStyle:"):
                w.setToolbarStyle_(getattr(AppKit, "NSWindowToolbarStyleUnified", 3))
            if not getattr(self, "_fs_obs", None):  # full màn hình: ẩn thanh công cụ, không thì nó thành dải đặc che nội dung
                nc = AppKit.NSNotificationCenter.defaultCenter()

                def show(on):
                    def handler(_n):
                        if w.toolbar():
                            w.toolbar().setVisible_(on)
                        # báo giao diện bỏ/giữ khoảng chừa 3 nút; chạy luồng khác vì evaluate_js chờ luồng chính
                        js = f"document.documentElement.toggleAttribute('data-fullscreen', {str(not on).lower()})"
                        threading.Thread(target=self._win.evaluate_js, args=(js,), daemon=True).start()
                    return handler
                self._fs_obs = [
                    nc.addObserverForName_object_queue_usingBlock_(AppKit.NSWindowWillEnterFullScreenNotification, w,
                                                                   None, show(False)),
                    nc.addObserverForName_object_queue_usingBlock_(AppKit.NSWindowWillExitFullScreenNotification, w,
                                                                   None, show(True)),
                ]
            dark = AppKit.NSAppearanceNameDarkAqua if theme == "dark" else AppKit.NSAppearanceNameAqua
            w.setAppearance_(None if auto else AppKit.NSAppearance.appearanceNamed_(dark))
            r, g, b = (int(BG[theme][i:i + 2], 16) / 255 for i in (1, 3, 5))
            w.setBackgroundColor_(AppKit.NSColor.colorWithSRGBRed_green_blue_alpha_(r, g, b, 1.0))
            for v in w.contentView().superview().subviews():  # pywebview tô nền xám cho vùng thanh tiêu đề
                if v != w.contentView() and v.respondsToSelector_("setBackgroundColor:"):
                    v.setBackgroundColor_(AppKit.NSColor.clearColor())

        apply() if AppKit.NSThread.isMainThread() else AppHelper.callAfter(apply)

    def _caption(self, theme: str, auto: bool = False):
        if not (self._win and self._win.native):
            return
        if IS_MAC:
            return self._mac_bar(theme, auto)
        if not IS_WIN:
            return
        try:
            hwnd = self._win.native.Handle.ToInt32()
            dwm = ctypes.WinDLL("dwmapi")
            for attr, v in ((20, int(theme == "dark")), (35, _ref(BG[theme])), (36, _ref(FG[theme]))):
                dwm.DwmSetWindowAttribute(hwnd, attr, ctypes.byref(ctypes.c_int(v)), 4)
            opt = (ctypes.c_uint * 2)(3, 3)
            ctypes.WinDLL("uxtheme").SetWindowThemeAttribute(hwnd, 1, ctypes.byref(opt), 8)
            u = ctypes.WinDLL("user32")
            u.CreateIcon.restype = ctypes.c_void_p
            blank = u.CreateIcon(None, 16, 16, 1, 1, b"\xff" * 32, b"\0" * 32)
            u.SendMessageW(hwnd, 0x80, 0, ctypes.c_void_p(blank))
            u.SetWindowPos(hwnd, 0, 0, 0, 0, 0, 0x27)
        except Exception:
            pass
