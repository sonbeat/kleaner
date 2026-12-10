# Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
"""Dọn chuyên sâu và Cây thư mục: một lần quét dùng chung."""

import os
import sys
import time
import shutil
from collections import Counter

from core import disk_rules as dr, disk_scan as ds, mft
from core.common import format_size, is_admin, open_path
from core.disk_risk import bin_max, risk
from core.i18n import tr
from .elevated import tree_from

MAX_ROWS = 80
GROUP_ROWS = 30
HOME = os.path.expanduser("~")


def _short(p: str) -> str:
    return "~" + p[len(HOME):] if p.lower().startswith(HOME.lower()) else p


class DiskApi:
    def drives(self):
        out = []
        for d in ds.drives():
            try:
                u = shutil.disk_usage(d)
            except OSError:
                continue
            out.append({"root": d, "free": u.free, "total": u.total, "sys": d == ds.system_drive()})
        return out

    def fast_info(self):
        return {"win": sys.platform == "win32", "admin": is_admin() or self._elev.ready}

    def elevate(self):
        return is_admin() or self._elev.start()

    def open_path(self, path, select=False):
        open_path(path, select)

    def disk_scan(self, root, fast):
        self._stop_disk = False
        t0 = time.time()
        helper = fast and not is_admin() and self._elev.ready
        fast = fast and (helper or mft.supported(root))
        unit = tr("bản ghi MFT") if fast else tr("tệp")

        def progress(path, n):
            self._emit({"t": "disk", "text": tr("Đang quét {n} {unit} · {secs}s · {path}", n=f"{n:,}", unit=unit,
                                                 secs=int(time.time() - t0), path=_short(path))}, 0.15)

        stop = lambda: self._stop_disk
        tree = None
        try:
            if helper:
                m = self._elev.call({"cmd": "scan", "root": root}, progress)
                if m["t"] == "stopped":
                    return None
                tree = tree_from(m["tree"]) if m["t"] == "done" else None
            elif fast:
                tree = mft.scan_mft(root, progress, stop)
            tree = tree or ds.scan_disk(root, progress, stop)
        except InterruptedError:
            return None
        except OSError:
            tree = ds.scan_disk(root, progress, stop)
        self._tree, self._sugg = tree, dr.suggestions(tree)
        return {"root": tree.root, "scanned": tree.scanned, "used": tree.used, "secs": time.time() - t0,
                "stopped": self._stop_disk, "sel": {s.path: s.size for s in self._sugg if s.deletable and s.default}}

    def disk_cancel(self):
        self._stop_disk = True
        if self._elev.ready:
            self._elev.cancel()

    def disk_sugg(self):
        groups = {}
        for s in self._sugg:
            groups.setdefault(s.rule.group, []).append(s)
        return [{"group": g, "total": sum(s.size for s in groups[g]), "can": sum(s.size for s in groups[g] if s.deletable),
                 "rows": [{"path": s.path, "name": _short(s.path), "size": s.size, "note": s.note,
                           "deletable": s.deletable, "file": s.is_file} for s in groups[g][:GROUP_ROWS]]}
                for g in dr.GROUP_ORDER if g in groups]

    def disk_dir(self, path):
        t = self._tree
        if path not in t.sizes:
            path = t.root
        rows = [{"path": k, "name": os.path.basename(k.rstrip("\\/")) or k, "size": t.sizes[k], "kids": k in t.kids,
                 "note": dr.hint(k), "deletable": dr.can_delete(k, manual=True)} for k in t.kids.get(path, [])[:MAX_ROWS]]
        own = t.files_here.get(path, 0)
        if own >= 1024 ** 2:
            rows.append({"path": "", "name": tr("Tệp nằm trực tiếp trong thư mục này"), "size": own})
        if path == t.root and os.path.ismount(t.root) and t.used - t.scanned > 1024 ** 3:
            rows.append({"path": "", "name": tr("Không đọc được (System Volume Information, quyền admin...)"),
                         "size": t.used - t.scanned})
        parent = "" if path == t.root else os.path.dirname(path.rstrip("\\/"))
        return {"path": path, "name": _short(path), "total": t.sizes.get(path, 0),
                "parent": parent if not parent or parent in t.sizes else t.root, "rows": rows}

    def disk_big(self):
        files = self._tree.big_files[:MAX_ROWS]
        dup = Counter(s for s, _, _ in files)
        return [{"path": p, "name": _short(p), "size": s, "file": True, "deletable": dr.can_delete(p, manual=True),
                 "note": (tr("Có thể trùng (cùng dung lượng)") + " · " if dup[s] > 1 else "")
                 + (dr.hint(p) or tr("sửa {date}", date=time.strftime("%d/%m/%Y", time.localtime(m))))}
                for s, p, m in files]

    def disk_risk(self, sizes, trash):
        out, total = {}, Counter()
        for p, s in sizes.items():
            t, cap = risk(p), bin_max(p) if trash else -1
            total[os.path.splitdrive(p)[0]] += s
            if 0 <= cap < s:
                t = (t + " · " if t else "") + (tr("Lớn hơn Thùng rác ({cap}), Windows sẽ xoá vĩnh viễn", cap=format_size(cap))
                                                if cap else tr("Thùng rác ổ này đang tắt, sẽ xoá vĩnh viễn"))
            if t:
                out[p] = t
        for d, s in total.items():
            cap = bin_max(d + os.sep) if trash else -1
            if 0 < cap < s:
                out[""] = tr("Tổng {size} lớn hơn Thùng rác ổ {drive} ({cap}): Windows sẽ xoá vĩnh viễn "
                             "phần cũ nhất trong Thùng rác cho vừa", size=format_size(s), drive=d, cap=format_size(cap))
        return out

    def disk_delete(self, paths, manual, trash=False):
        self._stop_disk = False
        top = ds.top_level(paths)
        done, failed = dr.delete_paths(
            top, lambda i, p: self._emit({"t": "disk", "text": tr("Đang xoá {i}/{n}: {path}", i=i + 1, n=len(top), path=_short(p))}, 0.1), manual,
            lambda: self._stop_disk, trash)
        for p in done:
            ds.forget(self._tree, p)
        self._sugg = dr.suggestions(self._tree)
        return {"done": done, "failed": failed, "stopped": self._stop_disk}
