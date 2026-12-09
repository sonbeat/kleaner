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


def _row(c: CategoryScanResult, done: bool = False) -> dict:
    r = c.rule
    return {"id": r.id, "name": r.name, "group": r.group, "def": r.default_selected, "size": c.total_size,
            "count": c.file_count, "items": len(c.items), "done": done, "error": c.error_message or ""}


class Api:
    def __init__(self):
        self._win = None
        self._scanner = Scanner()
        self._cleaner = Cleaner()
        self._res = {r.id: CategoryScanResult(r) for r in RULES}
        self._last = 0.0

    def _emit(self, e: dict, every: float = 0):
        now = time.monotonic()
        if every and now - self._last < every:
            return
        self._last = now
        self._win.evaluate_js(f"window.kleaner&&window.kleaner({json.dumps(e)})")

    def rules(self):
        return [_row(c) for c in self._res.values()]

    def scan(self):
        def done(c):
            self._res[c.rule.id] = c
            self._emit({"t": "cat", "cat": _row(c, True)})

        self._scanner.scan(progress_cb=lambda name, _p: self._emit({"t": "status", "text": f"Đang quét: {name}"}, 0.1),
                           category_done_cb=done)
        return self._scanner.is_cancelled

    def clean(self, ids):
        res = list(self._res.values())
        for r in res:
            r.selected = r.rule.id in ids

        def prog(i, n, path):
            self._emit({"t": "progress", "ratio": i / n if n else 0,
                        "text": f"Đang xoá ({i:,}/{n:,}): {os.path.basename(path) or path}"}, 0.08)

        s = self._cleaner.clean(res, progress_cb=prog)
        return {k: s[k] for k in ("freed_bytes", "deleted_files", "skipped_files")}

    def cancel(self):
        self._scanner.cancel()
        self._cleaner.cancel()

    def items(self, rid):
        g = {}
        for i in self._res[rid].items:
            named = i.display_name != os.path.basename(i.path)
            k = g.setdefault(i.display_name if named else i.path, {"path": i.path, "name": i.display_name, "size": 0, "n": 0})
            k["size"] += i.size
            k["n"] += 1
        out = sorted(g.values(), key=lambda x: -x["size"])[:300]
        for x in out:
            x["path"] = x["path"] if x["n"] == 1 else f"{x['n']} file"
        return out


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
