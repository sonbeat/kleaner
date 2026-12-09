"""Kleaner giao diện React (pywebview). Chạy: python webapp.py [--dev]"""

import os
import sys
import json
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

import webview

from core.rules import RULES
from core.scanner import Scanner, CategoryScanResult
from core.cleaner import Cleaner
from web.quick import QuickApi
from web.disk import DiskApi
from web.system import SystemApi
from web.elevated import Elevated, serve

SETTINGS = os.path.join(os.environ.get("LOCALAPPDATA") or os.path.expanduser("~/Library/Application Support"),
                        "Kleaner", "settings.json")


def _settings() -> dict:
    try:
        with open(SETTINGS, encoding="utf-8") as f:
            return json.load(f)
    except (OSError, ValueError):
        return {}


class Api(QuickApi, DiskApi, SystemApi):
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

    def theme(self, value=None):
        s = _settings()
        if value in ("light", "dark"):
            s["theme"] = value
            os.makedirs(os.path.dirname(SETTINGS), exist_ok=True)
            with open(SETTINGS, "w", encoding="utf-8") as f:
                json.dump(s, f)
        return s.get("theme", "light")


def _page() -> str:
    base = getattr(sys, "_MEIPASS", os.path.dirname(os.path.abspath(__file__)))
    return os.path.join(base, "webui", "dist", "index.html")


def main():
    if "--helper" in sys.argv:
        i = sys.argv.index("--helper")
        return serve(int(sys.argv[i + 1]), sys.argv[i + 2])
    dev = "--dev" in sys.argv
    api = Api()
    api._win = webview.create_window("Kleaner", "http://localhost:5173" if dev else _page(), js_api=api,
                                     width=1180, height=780, min_size=(900, 600),
                                     background_color="#131313" if api.theme() == "dark" else "#f5f5f5")
    webview.start(debug=dev, http_server=not dev)


if __name__ == "__main__":
    main()
