# Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
"""Kleaner (pywebview + React). Chạy: python main.py [--dev]"""

import os
import sys
import json
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
# bộ cài/helper mở Kleaner mới: giải nén riêng, không dùng _MEI của bản này (bị xoá khi thoát)
os.environ["PYINSTALLER_RESET_ENVIRONMENT"] = "1"

import webview

from core.common import IS_MAC
from core.i18n import set_lang
from core.update import VERSION
from core.rules import RULES
from core.scanner import Scanner, CategoryScanResult
from core.cleaner import Cleaner
from web.quick import QuickApi
from web.disk import DiskApi
from web.system import SystemApi
from web.elevated import Elevated, serve
from web.window import BG, WindowMixin, effective, start_size

SETTINGS = os.path.join(os.environ.get("LOCALAPPDATA") or os.path.expanduser("~/Library/Application Support"),
                        "Kleaner", "settings.json")
SCALES = (0.8, 0.9, 1.0, 1.1)
DEFAULT_SCALE = 0.9


def _settings() -> dict:
    try:
        with open(SETTINGS, encoding="utf-8") as f:
            return json.load(f)
    except (OSError, ValueError):
        return {}


class Api(QuickApi, DiskApi, SystemApi, WindowMixin):
    def __init__(self):
        self._win = None
        self._scanner = Scanner()
        self._cleaner = Cleaner()
        self._res = {r.id: CategoryScanResult(r) for r in RULES}
        self._tree = self._sugg = None
        self._apps = []
        self._stop_disk = False
        self._elev = Elevated()
        self._last = 0.0

    def _emit(self, e: dict, every: float = 0):
        now = time.monotonic()
        if every and now - self._last < every:
            return
        self._last = now
        self._win.evaluate_js(f"window.kleaner&&window.kleaner({json.dumps(e)})")

    def _pref(self, key, value, default):
        s = _settings()
        if value is not None:
            s[key] = value
            os.makedirs(os.path.dirname(SETTINGS), exist_ok=True)
            with open(SETTINGS, "w", encoding="utf-8") as f:
                json.dump(s, f)
        return s.get(key, default)

    def prefs(self):
        s = _settings()
        scale = s.get("scale", DEFAULT_SCALE)
        return {"theme": s.get("theme", "dark"), "lang": s.get("lang", "vi"),
                "scale": scale if scale in SCALES else DEFAULT_SCALE, "first": "lang" not in s, "version": VERSION,
                "os": sys.platform}

    def set_pref(self, key, value):
        """Lưu một cài đặt (theme / lang / scale), giá trị lạ thì bỏ qua."""
        ok = {"theme": ("light", "dark", "auto"), "lang": ("vi", "en"), "scale": SCALES}.get(key, ())
        if value in ok:
            old = self.prefs()["scale"]
            self._pref(key, value, None)
            if key == "scale":
                self._rescale(old, value)
            elif key == "theme":
                self._apply_theme(value)
            elif key == "lang":
                set_lang(value)
        return self.prefs()

    def window_theme(self):
        """Giao diện báo hệ thống vừa đổi sáng/tối (đang để Tự động): tô lại thanh tiêu đề."""
        self._apply_theme(self.prefs()["theme"])

    def fast_pref(self, value=None):
        return self._pref("fast", None if value is None else bool(value), False)


def _page() -> str:
    base = getattr(sys, "_MEIPASS", os.path.dirname(os.path.abspath(__file__)))
    return os.path.join(base, "webui", "dist", "index.html")


def main():
    if "--helper" in sys.argv:
        i = sys.argv.index("--helper")
        return serve(int(sys.argv[i + 1]), sys.argv[i + 2])
    dev = "--dev" in sys.argv
    api = Api()
    p = api.prefs()
    set_lang(p["lang"])
    t, z = effective(p["theme"]), p["scale"]
    w, h, mins = start_size(_settings().get("size"), z)
    api._win = webview.create_window("Kleaner", ("http://localhost:5173" if dev else _page()) + "#" + t, js_api=api,
                                     width=w, height=h, min_size=mins, background_color=BG[t])
    api._track()
    if IS_MAC:  # trước khi hiện để không nháy thanh tiêu đề xám
        api._win.events.before_show += lambda: api._apply_theme(api.prefs()["theme"])
    api._win.events.shown += lambda: api._apply_theme(api.prefs()["theme"])
    webview.start(debug=dev, http_server=not dev)
    api.save_size(api.prefs()["scale"])


if __name__ == "__main__":
    main()
