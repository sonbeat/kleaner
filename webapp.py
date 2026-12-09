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

START = {"--fast": "deep", "--health": "health"}


class Api(QuickApi, DiskApi, SystemApi):
    def __init__(self):
        self._win = None
        self._scanner = Scanner()
        self._cleaner = Cleaner()
        self._res = {r.id: CategoryScanResult(r) for r in RULES}
        self._tree = self._sugg = None
        self._apps = []
        self._stop_disk = False
        self._last = 0.0

    def _emit(self, e: dict, every: float = 0):
        now = time.monotonic()
        if every and now - self._last < every:
            return
        self._last = now
        self._win.evaluate_js(f"window.kleaner&&window.kleaner({json.dumps(e)})")

    def start_page(self):
        return next((p for a, p in START.items() if a in sys.argv), "quick")


def _page() -> str:
    base = getattr(sys, "_MEIPASS", os.path.dirname(os.path.abspath(__file__)))
    return os.path.join(base, "webui", "dist", "index.html")


def main():
    dev = "--dev" in sys.argv
    api = Api()
    api._win = webview.create_window("Kleaner", "http://localhost:5173" if dev else _page(), js_api=api,
                                     width=1180, height=780, min_size=(900, 600), background_color="#131313")
    webview.start(debug=dev, http_server=not dev)


if __name__ == "__main__":
    main()
