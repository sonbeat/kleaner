# Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
"""Cảnh báo trước khi xoá tay: thư mục quan trọng nhưng vẫn cho xoá."""

import os
import re
import sys

from .disk_rules import rule_for
from .i18n import tr

_E = os.environ.get
_n = lambda p: os.path.normcase(os.path.abspath(p))
_HOME = _n(os.path.expanduser("~"))
_USERS = os.path.dirname(_HOME)
_APP = [_n(p) for p in (_E("APPDATA"), _E("LOCALAPPDATA"), os.path.join(_HOME, "AppData", "LocalLow"),
                        os.path.join(_HOME, "Library")) if p]
_BROWSER = "Hồ sơ trình duyệt: mất mật khẩu, dấu trang, lịch sử"
_SPECIAL = [(_n(os.path.join(b, *rel)), t) for b, rel, t in [
    (_E("LOCALAPPDATA"), ("Google", "Chrome", "User Data"), _BROWSER),
    (_E("LOCALAPPDATA"), ("CocCoc", "Browser", "User Data"), _BROWSER),
    (_E("LOCALAPPDATA"), ("BraveSoftware", "Brave-Browser", "User Data"), _BROWSER),
    (_E("APPDATA"), ("Mozilla", "Firefox"), _BROWSER),
    (_HOME, ("Library", "Application Support", "Google", "Chrome"), _BROWSER),
    (_E("LOCALAPPDATA"), ("Docker",), "Dữ liệu Docker: mất toàn bộ image, container, volume"),
] if b]
_ME = {"desktop", "documents", "pictures", "music", "videos", "movies"}
_SYNC = re.compile(r"onedrive|dropbox|google drive|icloud ?drive", re.I)


def risk(path: str) -> str:
    r = rule_for(path)
    if r and r.deletable:
        return ""
    n = _n(path)
    for k, t in _SPECIAL:
        if n == k or n.startswith(k + os.sep) or k.startswith(n + os.sep):
            return tr(t)
    if r:
        return tr("Kleaner không khuyên xoá: {text}", text=tr(r.text))
    if os.path.basename(n) == ".git" or os.path.isdir(os.path.join(path, ".git")):
        return tr("Kho mã nguồn (.git): mất code và lịch sử chưa đẩy lên")
    if n.startswith(_HOME + os.sep):
        top = n[len(_HOME) + 1:].split(os.sep)[0].lower()
        if _SYNC.match(top):
            return tr("Thư mục đồng bộ đám mây: xoá ở đây là xoá luôn trên mây")
        if top in _ME:
            return tr("Dữ liệu cá nhân (tài liệu, ảnh, video…)")
    elif n.startswith(_USERS + os.sep):
        return tr("Dữ liệu của tài khoản khác trên máy")
    if any(n.startswith(k + os.sep) for k in _APP):
        return tr("Dữ liệu ứng dụng (cài đặt, tài khoản): app có thể mất dữ liệu hoặc lỗi")
    return ""


def bin_max(path: str) -> int:
    """Dung lượng tối đa Thùng rác của ổ chứa path (byte); 0 = tắt Thùng rác; -1 = không rõ."""
    if sys.platform != "win32":
        return -1
    import ctypes
    import winreg
    buf = ctypes.create_unicode_buffer(64)
    if not ctypes.windll.kernel32.GetVolumeNameForVolumeMountPointW(os.path.splitdrive(path)[0] + "\\", buf, 64):
        return -1
    guid = buf.value[buf.value.find("{"):buf.value.find("}") + 1]
    try:
        with winreg.OpenKey(winreg.HKEY_CURRENT_USER,
                            r"Software\Microsoft\Windows\CurrentVersion\Explorer\BitBucket\Volume" + "\\" + guid) as k:
            if winreg.QueryValueEx(k, "NukeOnDelete")[0]:
                return 0
            return winreg.QueryValueEx(k, "MaxCapacity")[0] * 1024 ** 2
    except OSError:
        return -1


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    j = os.path.join
    assert "cá nhân" in risk(j(_HOME, "Documents", "x")) and "mây" in risk(j(_HOME, "OneDrive - KICK", "a"))
    assert "khác" in risk(j(_USERS, "someone", "Desktop")) and not risk(j(_HOME, "Downloads", "a.zip"))
    if _E("LOCALAPPDATA"):
        assert "Docker" in risk(j(_E("LOCALAPPDATA"), "Docker", "wsl"))
        assert "trình duyệt" in risk(j(_E("LOCALAPPDATA"), "Google"))
        assert "ứng dụng" in risk(j(_E("APPDATA"), "Zalo"))
    print("selfcheck cảnh báo: ok · thùng rác ổ hệ thống", bin_max(os.path.expanduser("~")) // 1024 ** 2, "MB")
