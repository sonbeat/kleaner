"""Kiểu dữ liệu và hàm dùng chung."""

import os
import sys
import stat
import ctypes
import subprocess
from dataclasses import dataclass
from typing import Callable, List, Optional, Tuple

IS_MAC = sys.platform == "darwin"
IS_WIN = sys.platform == "win32"
NO_WINDOW = {"creationflags": subprocess.CREATE_NO_WINDOW} if IS_WIN else {}

if IS_WIN:
    from ctypes import wintypes

    class SHQUERYRBINFO(ctypes.Structure):
        _fields_ = [
            ('cbSize', wintypes.DWORD),
            ('i64Size', ctypes.c_int64),
            ('i64NumItems', ctypes.c_int64),
        ]

    SHERB_FLAGS = 0x00000001 | 0x00000002 | 0x00000004


@dataclass
class CleanItem:
    """Đại diện cho một tệp hoặc thư mục (như thư mục version cũ) được phát hiện."""
    path: str
    size: int
    category_id: str
    is_dir: bool = False
    display_name: str = ""
    keep: str = ""  # file trùng: bản được giữ lại

    def __post_init__(self):
        if not self.display_name:
            self.display_name = os.path.basename(self.path) or self.path


@dataclass
class CleanRule:
    """Định nghĩa một quy tắc dọn dẹp an toàn."""
    id: str
    name: str
    description: str
    group: str
    default_selected: bool
    get_bases: Callable[[], List[str]]
    is_special: bool = False
    file_patterns: Optional[List[str]] = None
    custom_scanner: Optional[Callable[[], Tuple[List[CleanItem], List[str]]]] = None


def format_size(bytes_size: int) -> str:
    """Format dung lượng bytes thành chuỗi thân thiện (B, KB, MB, GB)."""
    if bytes_size < 1024:
        return f"{bytes_size} B"
    elif bytes_size < 1024 * 1024:
        return f"{bytes_size / 1024:.1f} KB"
    elif bytes_size < 1024 * 1024 * 1024:
        return f"{bytes_size / (1024 * 1024):.1f} MB"
    else:
        return f"{bytes_size / (1024 * 1024 * 1024):.2f} GB"


def dir_size(path: str) -> int:
    total = 0
    try:
        for root, _, files in os.walk(path):
            for f in files:
                try:
                    total += os.stat(os.path.join(root, f), follow_symlinks=False).st_size
                except OSError:
                    pass
    except OSError:
        pass
    return total


def on_rmtree_error(func, path, exc_info):
    """Gỡ bỏ thuộc tính Read-Only nếu gặp khi xóa thư mục phiên bản cũ."""
    try:
        os.chmod(path, stat.S_IWRITE)
        func(path)
    except Exception:
        pass


def open_path(path: str, select: bool = False):
    if sys.platform == "win32":
        if select:
            subprocess.Popen(["explorer", "/select,", os.path.normpath(path)])
        else:
            os.startfile(path)
    else:
        subprocess.Popen(["open", "-R", path] if select else ["open", path])


def is_admin() -> bool:
    if sys.platform != "win32":
        return False
    import ctypes
    return bool(ctypes.windll.shell32.IsUserAnAdmin())


def relaunch_as_admin(arg: str = "--fast") -> bool:
    """Mở lại Kleaner với quyền admin (hiện popup UAC). True nếu user đồng ý."""
    import ctypes
    if getattr(sys, "frozen", False):
        exe, params = sys.executable, arg
    else:
        w = os.path.join(os.path.dirname(sys.executable), "pythonw.exe")
        exe, params = (w if os.path.exists(w) else sys.executable), f'"{os.path.abspath(sys.argv[0])}" {arg}'
    return ctypes.windll.shell32.ShellExecuteW(None, "runas", exe, params, os.getcwd(), 1) > 32
