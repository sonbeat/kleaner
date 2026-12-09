"""
Rule Definitions for Kleaner — Cross-Platform (Windows & macOS)
Tập trung xóa:
- Các bản cài đặt / phiên bản cũ của phần mềm (CapCut, Chrome, Edge, Zalo, Discord, Figma, Electron Updaters / ShipIt...)
- Rác hệ thống (Temp, Thùng rác / ~/.Trash, Crash Dumps / Logs)
- Rác công cụ Lập trình & AI (NPM/PIP/Homebrew, Docker, HuggingFace)
Không đụng vào Cache hay Lịch sử trình duyệt hàng ngày.
"""

import os
import re
import sys
import tempfile
from dataclasses import dataclass
from typing import List, Callable, Optional, Tuple

IS_MAC = sys.platform == "darwin"
IS_WIN = sys.platform == "win32"


@dataclass
class CleanItem:
    """Đại diện cho một tệp hoặc thư mục (như thư mục version cũ) được phát hiện."""
    path: str
    size: int
    category_id: str
    is_dir: bool = False
    display_name: str = ""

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


# ================== BỘ DÒ PHIÊN BẢN CŨ & BỘ CÀI CẬP NHẬT ==================

_VER_DIR_RE = re.compile(r'^(app-|Zalo-)?\d+\.\d+(\.\d+)*', re.IGNORECASE)
_PLAYWRIGHT_VER_RE = re.compile(r'^([a-zA-Z_]+)-(\d+)$')


def _parse_version_tuple(name: str) -> Tuple[int, ...]:
    nums = [int(x) for x in re.findall(r'\d+', name)]
    return tuple(nums)


def _dir_size_fast(path: str) -> int:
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


def scan_old_app_versions() -> Tuple[List[CleanItem], List[str]]:
    """
    Dò tìm các thư mục phiên bản cũ của CapCut, Chrome, Edge, Zalo, Discord, Figma, GitHub Desktop, Playwright...
    Nguyên tắc bất di bất dịch: Luôn giữ lại phiên bản MỚI NHẤT, chỉ xóa các bản CŨ HƠN.
    """
    items: List[CleanItem] = []
    allowed_bases: List[str] = []
    home = os.path.expanduser("~")

    app_containers: List[Tuple[str, str]] = []

    if IS_WIN:
        local = os.environ.get("LOCALAPPDATA", "")
        prog = os.environ.get("ProgramFiles", r"C:\Program Files")
        prog86 = os.environ.get("ProgramFiles(x86)", r"C:\Program Files (x86)")

        app_containers.extend([
            ("CapCut", os.path.join(local, "CapCut", "Apps")),
            ("Google Chrome (User)", os.path.join(local, "Google", "Chrome", "Application")),
            ("Google Chrome", os.path.join(prog, "Google", "Chrome", "Application")),
            ("Google Chrome (x86)", os.path.join(prog86, "Google", "Chrome", "Application")),
            ("Microsoft Edge", os.path.join(prog86, "Microsoft", "Edge", "Application")),
            ("Microsoft Edge (x64)", os.path.join(prog, "Microsoft", "Edge", "Application")),
            ("Google Updater", os.path.join(prog86, "Google", "GoogleUpdater")),
            ("Edge Updater", os.path.join(prog86, "Microsoft", "EdgeUpdate")),
        ])

        for root_dir in [local, os.path.join(local, "Programs")]:
            if not os.path.exists(root_dir):
                continue
            try:
                for entry in os.scandir(root_dir):
                    if entry.is_dir(follow_symlinks=False):
                        app_containers.append((entry.name, entry.path))
            except OSError:
                pass
    elif IS_MAC:
        app_support = os.path.join(home, "Library", "Application Support")
        app_containers.extend([
            ("CapCut", os.path.join(home, "Movies", "CapCut", "User Data", "Apps")),
            ("CapCut", os.path.join(app_support, "CapCut", "Apps")),
            ("Google Updater", os.path.join(app_support, "Google", "GoogleUpdater")),
            ("Google Software Update", os.path.join(home, "Library", "Google", "GoogleSoftwareUpdate", "TicketStore")),
            ("GoogleChrome Versions", "/Applications/Google Chrome.app/Contents/Frameworks/Google Chrome Framework.framework/Versions"),
            ("MicrosoftEdge Versions", "/Applications/Microsoft Edge.app/Contents/Frameworks/Microsoft Edge Framework.framework/Versions"),
        ])

    seen_containers = set()
    for app_label, container_path in app_containers:
        if not os.path.exists(container_path):
            continue
        norm_c = os.path.normcase(os.path.abspath(container_path))
        if norm_c in seen_containers:
            continue
        seen_containers.add(norm_c)

        try:
            ver_dirs = []
            for sub in os.scandir(container_path):
                if sub.is_dir(follow_symlinks=False) and not sub.is_symlink() and _VER_DIR_RE.match(sub.name):
                    vt = _parse_version_tuple(sub.name)
                    if vt:
                        try:
                            mtime = sub.stat(follow_symlinks=False).st_mtime
                        except OSError:
                            mtime = 0.0
                        ver_dirs.append((vt, mtime, sub.path, sub.name))
                elif sub.is_file(follow_symlinks=False) and sub.name.lower() in ("old_chrome.exe", "old_msedge.exe"):
                    try:
                        sz = sub.stat(follow_symlinks=False).st_size
                    except OSError:
                        sz = 0
                    items.append(CleanItem(
                        path=sub.path,
                        size=sz,
                        category_id="app_old_versions",
                        is_dir=False,
                        display_name=f"{app_label} — Tệp bản cũ {sub.name}"
                    ))
                    allowed_bases.append(sub.path)

            if len(ver_dirs) > 1:
                ver_dirs.sort(key=lambda x: (x[0], x[1]))
                newest_name = ver_dirs[-1][3]
                older_list = ver_dirs[:-1]
                for _, _, old_path, old_name in older_list:
                    sz = _dir_size_fast(old_path)
                    items.append(CleanItem(
                        path=old_path,
                        size=sz,
                        category_id="app_old_versions",
                        is_dir=True,
                        display_name=f"{app_label} — Bản cũ {old_name} (Giữ {newest_name})"
                    ))
                    allowed_bases.append(old_path)
        except OSError:
            pass

    # Kiểm tra ms-playwright (Windows: %LOCALAPPDATA%\ms-playwright, macOS: ~/Library/Caches/ms-playwright)
    pw_dir = os.path.join(os.environ.get("LOCALAPPDATA", ""), "ms-playwright") if IS_WIN else os.path.join(home, "Library", "Caches", "ms-playwright")
    if os.path.exists(pw_dir):
        try:
            groups = {}
            for sub in os.scandir(pw_dir):
                if sub.is_dir(follow_symlinks=False):
                    m = _PLAYWRIGHT_VER_RE.match(sub.name)
                    if m:
                        prefix, rev = m.group(1), int(m.group(2))
                        groups.setdefault(prefix, []).append((rev, sub.path, sub.name))
            for prefix, rev_list in groups.items():
                if len(rev_list) > 1:
                    rev_list.sort(key=lambda x: x[0])
                    newest_name = rev_list[-1][2]
                    for _, old_path, old_name in rev_list[:-1]:
                        sz = _dir_size_fast(old_path)
                        items.append(CleanItem(
                            path=old_path,
                            size=sz,
                            category_id="app_old_versions",
                            is_dir=True,
                            display_name=f"Playwright — Bản cũ {old_name} (Giữ {newest_name})"
                        ))
                        allowed_bases.append(old_path)
        except OSError:
            pass

    return items, allowed_bases


def scan_app_updaters() -> Tuple[List[CleanItem], List[str]]:
    r"""
    Dò tìm tất cả các bộ cài đặt cập nhật tải về bỏ quên:
    - Windows: *-updater, *.update, packages/*.nupkg, GoogleUpdater\crx_cache, EdgeUpdate
    - macOS: ~/Library/Caches/*.ShipIt (Electron ShipIt updaters), *-updater, Sparkle, Homebrew downloads
    """
    items: List[CleanItem] = []
    allowed_bases: List[str] = []
    home = os.path.expanduser("~")

    if IS_WIN:
        local = os.environ.get("LOCALAPPDATA", "")
        prog86 = os.environ.get("ProgramFiles(x86)", r"C:\Program Files (x86)")

        # 1. Quét *-updater và *.update trong %LOCALAPPDATA%
        if os.path.exists(local):
            try:
                for entry in os.scandir(local):
                    if not entry.is_dir(follow_symlinks=False):
                        continue
                    low = entry.name.lower()
                    if low.endswith("-updater") or low.endswith(".update") or low == "squirrel-temp":
                        allowed_bases.append(entry.path)
                        try:
                            for sub in os.scandir(entry.path):
                                if sub.is_file(follow_symlinks=False):
                                    sz = sub.stat(follow_symlinks=False).st_size
                                    if sz > 0:
                                        items.append(CleanItem(
                                            path=sub.path,
                                            size=sz,
                                            category_id="app_updaters",
                                            is_dir=False,
                                            display_name=f"{entry.name} / {sub.name}"
                                        ))
                                elif sub.is_dir(follow_symlinks=False):
                                    sz = _dir_size_fast(sub.path)
                                    if sz > 0:
                                        items.append(CleanItem(
                                            path=sub.path,
                                            size=sz,
                                            category_id="app_updaters",
                                            is_dir=True,
                                            display_name=f"{entry.name} / {sub.name} (Gói chờ cập nhật cũ)"
                                        ))
                        except OSError:
                            pass
            except OSError:
                pass

        # 2. Quét thư mục packages (*.nupkg) của Squirrel apps
        if os.path.exists(local):
            try:
                for entry in os.scandir(local):
                    if not entry.is_dir(follow_symlinks=False):
                        continue
                    try:
                        if entry.stat(follow_symlinks=False).st_file_attributes & 0x400:
                            continue
                    except OSError:
                        continue
                    if entry.name.lower() in ("application data", "packages", "microsoft", "temp", "programs"):
                        continue

                    pkg_dir = os.path.join(entry.path, "packages")
                    if os.path.isdir(pkg_dir):
                        allowed_bases.append(pkg_dir)
                        try:
                            for sub in os.scandir(pkg_dir):
                                if sub.is_file(follow_symlinks=False) and sub.name.lower().endswith(".nupkg"):
                                    sz = sub.stat(follow_symlinks=False).st_size
                                    items.append(CleanItem(
                                        path=sub.path,
                                        size=sz,
                                        category_id="app_updaters",
                                        is_dir=False,
                                        display_name=f"{entry.name} — Gói cài đặt {sub.name}"
                                    ))
                                elif sub.is_dir(follow_symlinks=False) and sub.name.lower() == "squirreltemp":
                                    sz = _dir_size_fast(sub.path)
                                    if sz > 0:
                                        items.append(CleanItem(
                                            path=sub.path,
                                            size=sz,
                                            category_id="app_updaters",
                                            is_dir=True,
                                            display_name=f"{entry.name} — Thư mục tạm packages/{sub.name}"
                                        ))
                        except OSError:
                            pass
            except OSError:
                pass

        # 3. Bộ đệm tải bản cập nhật của Chrome & Edge
        browser_update_dirs = [
            ("Google Chrome Updater", os.path.join(prog86, "Google", "GoogleUpdater", "crx_cache")),
            ("Google Chrome Updater (Local)", os.path.join(local, "Google", "Update", "Download")),
            ("Microsoft Edge Updater (Download)", os.path.join(prog86, "Microsoft", "EdgeUpdate", "Download")),
            ("Microsoft Edge Updater (Install)", os.path.join(prog86, "Microsoft", "EdgeUpdate", "Install")),
            ("Microsoft Edge Updater (Local)", os.path.join(local, "Microsoft", "EdgeUpdate", "Download")),
        ]
        for label, b_dir in browser_update_dirs:
            if os.path.isdir(b_dir):
                sz = _dir_size_fast(b_dir)
                if sz > 0:
                    allowed_bases.append(b_dir)
                    try:
                        for sub in os.scandir(b_dir):
                            sub_sz = _dir_size_fast(sub.path) if sub.is_dir(follow_symlinks=False) else sub.stat(follow_symlinks=False).st_size
                            if sub_sz > 0:
                                items.append(CleanItem(
                                    path=sub.path,
                                    size=sub_sz,
                                    category_id="app_updaters",
                                    is_dir=sub.is_dir(follow_symlinks=False),
                                    display_name=f"{label} — {sub.name}"
                                ))
                    except OSError:
                        pass

    elif IS_MAC:
        mac_caches = os.path.join(home, "Library", "Caches")
        mac_support = os.path.join(home, "Library", "Application Support")
        for search_root in [mac_caches, mac_support]:
            if not os.path.exists(search_root):
                continue
            try:
                for entry in os.scandir(search_root):
                    if not entry.is_dir(follow_symlinks=False):
                        continue
                    low = entry.name.lower()
                    # Electron ShipIt (*.ShipIt), *-updater, Sparkle
                    if low.endswith(".shipit") or low.endswith("-updater") or low.endswith(".update") or "sparkle" in low:
                        sz = _dir_size_fast(entry.path)
                        if sz > 0:
                            allowed_bases.append(entry.path)
                            items.append(CleanItem(
                                path=entry.path,
                                size=sz,
                                category_id="app_updaters",
                                is_dir=True,
                                display_name=f"macOS Updater — {entry.name}"
                            ))
            except OSError:
                pass

        # GoogleUpdater crx_cache & Homebrew downloads trên Mac
        mac_updater_dirs = [
            ("Google Updater Cache", os.path.join(mac_support, "Google", "GoogleUpdater", "crx_cache")),
            ("Homebrew Downloads", os.path.join(mac_caches, "Homebrew", "downloads")),
        ]
        for label, b_dir in mac_updater_dirs:
            if os.path.isdir(b_dir):
                allowed_bases.append(b_dir)
                try:
                    for sub in os.scandir(b_dir):
                        sub_sz = _dir_size_fast(sub.path) if sub.is_dir(follow_symlinks=False) else sub.stat(follow_symlinks=False).st_size
                        if sub_sz > 0:
                            items.append(CleanItem(
                                path=sub.path,
                                size=sub_sz,
                                category_id="app_updaters",
                                is_dir=sub.is_dir(follow_symlinks=False),
                                display_name=f"{label} — {sub.name}"
                            ))
                except OSError:
                    pass

    return items, allowed_bases


def get_capcut_junk_bases() -> List[str]:
    if IS_WIN:
        local = os.environ.get("LOCALAPPDATA", "")
        ud = os.path.join(local, "CapCut", "User Data")
        targets = [
            os.path.join(ud, "Cache"),
            os.path.join(ud, "Download"),
            os.path.join(ud, "CEF"),
            os.path.join(ud, "Log"),
            os.path.join(ud, "ByteBench"),
        ]
    else:
        home = os.path.expanduser("~")
        ud1 = os.path.join(home, "Movies", "CapCut", "User Data")
        ud2 = os.path.join(home, "Library", "Containers", "com.lemon.lvoverseas", "Data", "Movies", "CapCut", "User Data")
        targets = []
        for ud in [ud1, ud2]:
            for sub in ["Cache", "Download", "CEF", "Log", "ByteBench"]:
                targets.append(os.path.join(ud, sub))
    return [t for t in targets if os.path.exists(t)]


def get_ide_vsix_cache_bases() -> List[str]:
    if IS_WIN:
        root = os.environ.get("APPDATA", "")
    else:
        root = os.path.join(os.path.expanduser("~"), "Library", "Application Support")
    bases = []
    for ide in ["Code", "Antigravity", "Kiro", "Cursor"]:
        for sub in ["CachedExtensionVSIXs", "CachedData"]:
            p = os.path.join(root, ide, sub)
            if os.path.exists(p):
                bases.append(p)
    return bases


_PROFILE_CACHES = ["Cache", "Code Cache", "GPUCache", "DawnCache", "DawnWebGPUCache", "DawnGraphiteCache"]
_ROOT_CACHES = ["ShaderCache", "GrShaderCache", "GraphiteDawnCache", "component_crx_cache", "extensions_crx_cache"]


def get_browser_cache_bases() -> List[str]:
    # ponytail: chỉ thư mục cache, không bao giờ History/Cookies/Login Data/Storage
    home = os.path.expanduser("~")
    if IS_WIN:
        local = os.environ.get("LOCALAPPDATA", "")
        user_data = [os.path.join(local, *p, "User Data") for p in [
            ("Google", "Chrome"), ("Microsoft", "Edge"), ("BraveSoftware", "Brave-Browser"),
            ("CocCoc", "Browser"), ("Chromium",), ("Vivaldi",)]]
        extra = [os.path.join(local, "Opera Software", "Opera Stable", "Cache")]
        ff_root = os.path.join(local, "Mozilla", "Firefox", "Profiles")
    else:
        sup, caches = os.path.join(home, "Library", "Application Support"), os.path.join(home, "Library", "Caches")
        user_data = [os.path.join(sup, *p) for p in [
            ("Google", "Chrome"), ("Microsoft Edge",), ("BraveSoftware", "Brave-Browser"), ("Chromium",)]]
        user_data += [os.path.join(caches, *p) for p in [
            ("Google", "Chrome"), ("Microsoft Edge",), ("BraveSoftware", "Brave-Browser"), ("Chromium",)]]
        extra = []
        ff_root = os.path.join(caches, "Firefox", "Profiles")

    bases = list(extra)
    for ud in user_data:
        if not os.path.isdir(ud):
            continue
        bases += [os.path.join(ud, c) for c in _ROOT_CACHES]
        try:
            profiles = [e.path for e in os.scandir(ud) if e.is_dir(follow_symlinks=False)
                        and (e.name in ("Default", "Guest Profile", "System Profile") or e.name.startswith("Profile "))]
        except OSError:
            profiles = []
        for prof in profiles:
            bases += [os.path.join(prof, c) for c in _PROFILE_CACHES]
    if os.path.isdir(ff_root):
        try:
            bases += [os.path.join(e.path, "cache2") for e in os.scandir(ff_root) if e.is_dir(follow_symlinks=False)]
        except OSError:
            pass
    return [b for b in bases if os.path.isdir(b)]


def get_user_temp_bases() -> List[str]:
    bases = []
    t = os.environ.get("TEMP") or tempfile.gettempdir()
    if t and os.path.exists(t):
        bases.append(t)
    if IS_WIN:
        local_temp = os.path.join(os.environ.get("LOCALAPPDATA", ""), "Temp")
        if local_temp and os.path.exists(local_temp) and local_temp not in bases:
            bases.append(local_temp)
    return bases


def get_windows_temp_bases() -> List[str]:
    if IS_WIN:
        win = os.environ.get("WINDIR", r"C:\Windows")
        p = os.path.join(win, "Temp")
        return [p] if os.path.exists(p) else []
    else:
        # Trên macOS: ~/Library/Logs
        p = os.path.join(os.path.expanduser("~"), "Library", "Logs")
        return [p] if os.path.exists(p) else []


def get_crash_dump_bases() -> List[str]:
    bases = []
    if IS_WIN:
        local = os.environ.get("LOCALAPPDATA", "")
        dumps = os.path.join(local, "CrashDumps")
        if os.path.exists(dumps):
            bases.append(dumps)

        progdata = os.environ.get("PROGRAMDATA", r"C:\ProgramData")
        for sub in ["ReportArchive", "ReportQueue", "Temp"]:
            p = os.path.join(progdata, "Microsoft", "Windows", "WER", sub)
            if os.path.exists(p):
                bases.append(p)
    else:
        home = os.path.expanduser("~")
        for p in [
            os.path.join(home, "Library", "Logs", "DiagnosticReports"),
            os.path.join(home, "Library", "Application Support", "CrashReporter"),
        ]:
            if os.path.exists(p):
                bases.append(p)
    return bases


def get_delivery_optimization_bases() -> List[str]:
    if IS_WIN:
        win = os.environ.get("WINDIR", r"C:\Windows")
        targets = [
            os.path.join(win, "SoftwareDistribution", "DeliveryOptimization"),
            os.path.join(win, "Logs"),
        ]
        return [t for t in targets if os.path.exists(t)]
    else:
        # Trên macOS: Xcode DerivedData (nếu có)
        p = os.path.join(os.path.expanduser("~"), "Library", "Developer", "Xcode", "DerivedData")
        return [p] if os.path.exists(p) else []


def get_npm_pip_cache_bases() -> List[str]:
    bases = []
    home = os.path.expanduser("~")
    if IS_WIN:
        local = os.environ.get("LOCALAPPDATA", "")
        appdata = os.environ.get("APPDATA", "")
        candidates = [
            os.path.join(local, "npm-cache"),
            os.path.join(appdata, "npm-cache"),
            os.path.join(local, "pip", "cache"),
            os.path.join(local, "NuGet", "v3-cache"),
        ]
    else:
        candidates = [
            os.path.join(home, ".npm", "_cacache"),
            os.path.join(home, ".npm", "_npx"),
            os.path.join(home, "Library", "Caches", "pip"),
            os.path.join(home, "Library", "Caches", "Yarn"),
            os.path.join(home, "Library", "pnpm", "store"),
        ]
    for p in candidates:
        if os.path.exists(p) and p not in bases:
            bases.append(p)
    return bases


def get_huggingface_cache_bases() -> List[str]:
    user = os.path.expanduser("~")
    hf = os.path.join(user, ".cache", "huggingface", "hub")
    return [hf] if os.path.exists(hf) else []


SYS_GROUP_NAME = "Hệ thống macOS" if IS_MAC else "Hệ thống Windows"

# ================== DANH MỤC QUY TẮC RÁC MỤC TIÊU ==================
RULES: List[CleanRule] = [
    # 1. Bản cập nhật & Bộ cài cũ
    CleanRule(
        id="app_old_versions",
        name="Phiên bản phần mềm cũ (CapCut, Chrome, Zalo, Discord, Figma...)",
        description="",
        group="Bản cập nhật & Bộ cài cũ",
        default_selected=True,
        get_bases=lambda: [],
        custom_scanner=scan_old_app_versions,
    ),
    CleanRule(
        id="app_updaters",
        name="Bộ cài cập nhật bỏ quên (Updaters, installer.exe, .nupkg, ShipIt)",
        description="",
        group="Bản cập nhật & Bộ cài cũ",
        default_selected=True,
        get_bases=lambda: [],
        custom_scanner=scan_app_updaters,
    ),
    CleanRule(
        id="capcut_junk",
        name="Bộ đệm & tài nguyên tải thừa CapCut",
        description="",
        group="Bản cập nhật & Bộ cài cũ",
        default_selected=True,
        get_bases=get_capcut_junk_bases,
    ),
    CleanRule(
        id="ide_vsix_cache",
        name="Bộ cài Extension cũ (.vsix & CachedData)",
        description="",
        group="Bản cập nhật & Bộ cài cũ",
        default_selected=True,
        get_bases=get_ide_vsix_cache_bases,
    ),

    CleanRule(
        id="browser_cache",
        name="Cache trình duyệt (giữ lịch sử, cookie, đăng nhập)",
        description="",
        group="Trình duyệt",
        default_selected=True,
        get_bases=get_browser_cache_bases,
    ),

    # 2. Hệ thống
    CleanRule(
        id="user_temp",
        name="Tệp tạm người dùng (%TEMP%)" if IS_WIN else "Tệp tạm người dùng (System Temp)",
        description="",
        group=SYS_GROUP_NAME,
        default_selected=True,
        get_bases=get_user_temp_bases,
    ),
    CleanRule(
        id="recycle_bin",
        name="Thùng rác (Recycle Bin / Trash)",
        description="",
        group=SYS_GROUP_NAME,
        default_selected=True,
        get_bases=lambda: [os.path.join(os.path.expanduser("~"), ".Trash")] if IS_MAC else [],
        is_special=IS_WIN,
    ),
    CleanRule(
        id="windows_temp",
        name="Tệp tạm hệ thống (Windows\\Temp)" if IS_WIN else "Nhật ký ứng dụng (~/Library/Logs)",
        description="",
        group=SYS_GROUP_NAME,
        default_selected=True,
        get_bases=get_windows_temp_bases,
    ),
    CleanRule(
        id="crash_dumps",
        name="Báo cáo lỗi & Crash Dumps",
        description="",
        group=SYS_GROUP_NAME,
        default_selected=True,
        get_bases=get_crash_dump_bases,
    ),
    CleanRule(
        id="delivery_opt",
        name="Gói cập nhật Windows cũ & Logs" if IS_WIN else "Xcode DerivedData & Build Cache",
        description="",
        group=SYS_GROUP_NAME,
        default_selected=True,
        get_bases=get_delivery_optimization_bases,
        file_patterns=["*.log", "*.bak", "*.cab", "*.esd"] if IS_WIN else None,
    ),

    # 3. Công cụ Lập trình & AI
    CleanRule(
        id="npm_pip_cache",
        name="Bộ đệm thư viện (NPM / PIP / NuGet / Yarn)",
        description="",
        group="Lập trình & AI",
        default_selected=True,
        get_bases=get_npm_pip_cache_bases,
    ),
    CleanRule(
        id="docker_cache",
        name="Dữ liệu rác Docker (Containers tắt & Volumes)",
        description="",
        group="Lập trình & AI",
        default_selected=False,
        get_bases=lambda: [],
        is_special=True,
    ),
    CleanRule(
        id="huggingface_cache",
        name="Model AI tải về (HuggingFace Hub)",
        description="",
        group="Lập trình & AI",
        default_selected=False,
        get_bases=get_huggingface_cache_bases,
    ),
]
