# Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
"""Dự án code: gốc repo và số ngày không đụng tới, để chỉ tick sẵn build/cache của dự án cũ."""

import os
import time
from functools import lru_cache
from typing import Tuple

from .i18n import tr


def repo(p: str) -> str:
    d = os.path.dirname(p)
    for _ in range(12):
        if os.path.exists(os.path.join(d, ".git")):
            return d
        parent = os.path.dirname(d)
        if parent == d:
            break
        d = parent
    return ""


def in_repo(p: str) -> bool:
    return bool(repo(p))


STALE_DAYS = 30
_ART = {"node_modules", "target", "build", "dist", ".next", ".turbo", ".parcel-cache", ".dart_tool", ".git",
        ".venv", "venv", "__pycache__", ".gradle"}


@lru_cache(maxsize=512)
def _idle_days(root: str) -> int:
    """Số ngày dự án không đụng tới: file mới nhất (sâu 3 cấp, bỏ thư mục build) và .git."""
    # ponytail: tối đa 3000 mục mỗi dự án, file sửa ở sâu hơn thì .git/index vẫn bắt khi git status/commit
    newest, n, stack = 0.0, 0, [(root, 0)]
    for m in ("index", "HEAD", "logs/HEAD"):  # bỏ FETCH_HEAD: app tự fetch ngầm
        try:
            newest = max(newest, os.stat(os.path.join(root, ".git", m)).st_mtime)
        except OSError:
            pass
    while stack and n < 3000:
        d, depth = stack.pop()
        try:
            with os.scandir(d) as it:
                for e in it:
                    n += 1
                    if e.name in _ART or e.is_symlink():
                        continue
                    newest = max(newest, e.stat(follow_symlinks=False).st_mtime)
                    if depth < 3 and e.is_dir(follow_symlinks=False):
                        stack.append((e.path, depth + 1))
        except OSError:
            pass
    return int((time.time() - newest) / 86400) if newest else 0


def stale(p: str) -> Tuple[bool, str]:
    d = _idle_days(repo(p) or os.path.dirname(p))
    return (True, tr("dự án {d} ngày chưa đụng tới", d=d)) if d >= STALE_DAYS else \
        (False, tr("dự án mới làm gần đây, nên giữ"))



def _last_use(p: str) -> float:
    """Lần mở file gần nhất (atime, NTFS bật mặc định), thư mục thì lấy file mới dùng nhất bên trong."""
    if not os.path.isdir(p):
        st = os.stat(p)
        return max(st.st_atime, st.st_mtime)
    newest, n = 0.0, 0
    for dp, _, fns in os.walk(p):  # ponytail: bỏ atime thư mục, quét đĩa liệt kê là nó đổi
        for f in fns:
            n += 1
            try:
                st = os.stat(os.path.join(dp, f))
                newest = max(newest, st.st_atime, st.st_mtime)
            except OSError:
                pass
        if n > 3000:
            break
    return newest


def unused(p: str) -> Tuple[bool, str]:
    try:
        d = int((time.time() - _last_use(p)) / 86400)
    except OSError:
        return False, ""
    if d >= STALE_DAYS:
        return True, tr("{d} ngày chưa dùng", d=d)
    return False, tr("mới dùng {d} ngày trước, nên giữ", d=d) if d else tr("mới dùng hôm nay, nên giữ")


if __name__ == "__main__":
    import sys
    import shutil
    import tempfile
    sys.stdout.reconfigure(encoding="utf-8")
    tmp = tempfile.mkdtemp()
    old, new = os.path.join(tmp, "old"), os.path.join(tmp, "new")
    for r in (old, new):
        os.makedirs(os.path.join(r, ".git"))
        os.makedirs(os.path.join(r, "node_modules"))
        open(os.path.join(r, "package.json"), "w").close()
    t = time.time() - 90 * 86400
    for dp, dns, fns in os.walk(old):
        for x in dns + fns:
            os.utime(os.path.join(dp, x), (t, t))
    os.utime(old, (t, t))
    assert stale(os.path.join(old, "node_modules"))[0] and not stale(os.path.join(new, "node_modules"))[0]
    assert unused(os.path.join(old, "package.json"))[0] and not unused(os.path.join(new, "package.json"))[0]
    shutil.rmtree(tmp)
    print("selfcheck dự án cũ: ok")
