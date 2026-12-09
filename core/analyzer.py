"""
Phân tích máy: vì sao nặng, dung lượng đi đâu, app nào lâu không dùng.
Không cần AI: luật + số liệu hệ thống. Chỉ xoá mục khớp luật xoá được (can_delete).
"""

import os
import re
import sys
import time
import heapq
import json
import shutil
import subprocess
from dataclasses import dataclass, field
from typing import Callable, Dict, List, Optional, Tuple

import psutil

IS_WIN = sys.platform == "win32"
if IS_WIN:
    import winreg
    import codecs
    import struct

GB = 1024 ** 3
_SKIP_ATTR = 0x400 | 0x1000 | 0x40000 | 0x400000


# ================== DUNG LƯỢNG (QUÉT SÂU) ==================

@dataclass
class DiskTree:
    root: str
    sizes: Dict[str, int] = field(default_factory=dict)
    kids: Dict[str, List[str]] = field(default_factory=dict)
    files_here: Dict[str, int] = field(default_factory=dict)
    big_files: List[Tuple[int, str, float]] = field(default_factory=list)
    used: int = 0
    scanned: int = 0


def scan_disk(root: str, progress: Optional[Callable[[str, int], None]] = None,
              cancelled: Callable[[], bool] = lambda: False,
              keep_min: int = 50 * 1024 ** 2, top_files: int = 400) -> DiskTree:
    # ponytail: chỉ giữ thư mục >= keep_min để đỡ RAM
    tree = DiskTree(root=root)
    heap: List[Tuple[int, str, float]] = []
    counter = [0]

    def walk(path: str) -> int:
        total = own = 0
        subs: List[Tuple[str, int]] = []
        try:
            with os.scandir(path) as it:
                for e in it:
                    if cancelled():
                        break
                    try:
                        st = e.stat(follow_symlinks=False)
                    except OSError:
                        continue
                    attrs = getattr(st, "st_file_attributes", 0)
                    if e.is_dir(follow_symlinks=False):
                        if attrs & 0x400 or e.is_symlink():
                            continue
                        sz = walk(e.path)
                        total += sz
                        if sz >= keep_min:
                            subs.append((e.path, sz))
                    else:
                        if attrs & _SKIP_ATTR:
                            continue
                        sz = st.st_size
                        own += sz
                        if len(heap) < top_files:
                            heapq.heappush(heap, (sz, e.path, st.st_mtime))
                        elif sz > heap[0][0]:
                            heapq.heapreplace(heap, (sz, e.path, st.st_mtime))
                        counter[0] += 1
                        if progress and counter[0] % 5000 == 0:
                            progress(path, counter[0])
        except OSError:
            pass
        total += own
        if total >= keep_min or path == root:
            tree.sizes[path] = total
            tree.files_here[path] = own
        if subs:
            tree.kids[path] = [p for p, _ in sorted(subs, key=lambda x: -x[1])]
        return total

    tree.scanned = walk(root)
    try:
        tree.used = shutil.disk_usage(root).used
    except OSError:
        tree.used = tree.scanned
    tree.big_files = sorted(heap, reverse=True)
    return tree


def system_drive() -> str:
    return (os.environ.get("SystemDrive", "C:") + "\\") if IS_WIN else "/"


def drives() -> List[str]:
    if not IS_WIN:
        return [os.path.expanduser("~")]  # ponytail: "/" trên mac đếm trùng firmlink + lan ra /Volumes
    return [p.mountpoint for p in psutil.disk_partitions(all=False) if "fixed" in p.opts or not p.opts]


BUILD, CACHE, AI, VM, GAME, DL, MEDIA, SYS = (
    "Build code", "Cache lập trình", "AI & model", "Docker / máy ảo", "Game", "Tải về & bộ cài", "Video", "Hệ thống")
GROUP_ORDER = [BUILD, CACHE, AI, VM, DL, MEDIA, GAME, SYS]


@dataclass
class Rule:
    pattern: "re.Pattern"
    text: str
    group: str
    deletable: bool = False
    default: bool = False
    check: Optional[Callable[[str], bool]] = None


def _near(*rel: str) -> Callable[[str], bool]:
    return lambda p: any(os.path.exists(os.path.join(p, r)) for r in rel)


def _in_repo(p: str) -> bool:
    d = os.path.dirname(p)
    for _ in range(12):
        if os.path.exists(os.path.join(d, ".git")):
            return True
        parent = os.path.dirname(d)
        if parent == d:
            break
        d = parent
    return False


def _repo_and(*rel: str) -> Callable[[str], bool]:
    near = _near(*rel)
    return lambda p: _in_repo(p) and near(p)


_RULES = [Rule(re.compile(p, re.I), *rest) for p, *rest in [
    (r"\\node_modules$", "Thư viện npm, npm install lại khi cần", BUILD, True, True, _repo_and("../package.json")),
    (r"\\target$", "Build Rust/Java, như cargo clean", BUILD, True, True,
     _repo_and("../Cargo.toml", "../pom.xml", "CACHEDIR.TAG")),
    (r"\\build$", "Build Flutter/Gradle, build lại được", BUILD, True, True,
     _repo_and("../pubspec.yaml", "../build.gradle", "../build.gradle.kts")),
    (r"\\(\.next|\.turbo|\.parcel-cache|\.dart_tool)$", "Cache build, tạo lại khi build", BUILD, True, True, _in_repo),
    (r"\\dist\d*$", "Bản đóng gói, build lại được", BUILD, True, False, _repo_and("../package.json")),
    (r"\\library\\developer\\xcode\\deriveddata$", "Build Xcode, tạo lại khi build", BUILD, True, True),
    (r"\\library\\developer\\xcode\\archives$", "Bản archive Xcode cũ", BUILD, True, False),
    (r"\\library\\developer\\xcode\\ios devicesupport$", "Symbol iOS cũ, tự tải lại khi cắm máy", CACHE, True, True),
    (r"\\library\\developer\\coresimulator\\devices$", "Simulator iOS: dọn bằng xcrun simctl delete unavailable", VM),
    (r"\\library\\caches\\(homebrew|cocoapods|pip|yarn|go-build|jetbrains)$", "Cache, tự tải lại khi cần", CACHE, True, True),
    (r"docker\.raw$|\\library\\containers\\com\.docker\.docker$", "Docker Desktop: dọn bằng docker system prune", VM),
    (r"\\(\.gradle|\.nuget\\packages|\.cargo\\registry|go\\pkg\\mod|\.m2\\repository|\.pub-cache|"
     r"uv\\cache|pip\\cache|yarn\\cache|pnpm\\store|npm-cache)$", "Cache thư viện, tự tải lại khi build", CACHE, True, True),
    (r"\\workspacestorage$", "Dữ liệu workspace cũ của VS Code/Cursor", CACHE, True, False),
    (r"\\\.rustup$", "Toolchain Rust: gỡ bản cũ bằng rustup toolchain uninstall", CACHE),
    (r"\\\.cache\\(huggingface|torch|whisper)$|\\ollama\\models$|\\\.lmstudio\\models$",
     "Model tải về, tải lại khi cần", AI, True, False),
    (r"\\\.?venv[\w\-\.]*$", "Môi trường Python, tạo lại bằng pip install", AI, True, False, _near("pyvenv.cfg")),
    (r"\.(pt|pth|safetensors|gguf|ckpt|onnx|engine|plan|trt)$", "File model AI", AI, True, False),
    (r"\\appdata\\local\\docker$|docker_data\.vhdx$|ext4\.vhdx$", "Docker/WSL: dùng nút Docker VHDX", VM),
    (r"\.(vhdx?|vmdk|vdi)$", "Ổ đĩa ảo, chỉ bỏ cùng máy ảo đó", VM),
    (r"\\system-images\\[^\\]+$", "Image Android emulator, tải lại qua SDK Manager", VM, True, False),
    (r"\\\.android\\avd\\[^\\]+\.avd$", "Máy ảo Android (AVD)", VM, True, False),
    (r"\\(steamapps\\common|epic games|riot games)\\[^\\]+$", "Game: gỡ trong Steam/launcher", GAME),
    (r"\\(appdata\\local\\temp|windows\\temp|\$recycle\.bin)$", "Dọn ở màn chính", SYS),
    (r"\\windows\\(winsxs|installer)$", "Hệ thống: dùng Disk Cleanup", SYS),
    (r"\\hiberfil\.sys$", "Ngủ đông: tắt bằng powercfg /h off", SYS),
    (r"\\(pagefile|swapfile)\.sys$", "Bộ nhớ ảo của Windows", SYS),
    (r"\\appdata\\local\\capcut$", "CapCut: xoá dự án cũ trong app", MEDIA),
    (r"\\downloads\\[^\\]+$", "Nằm trong Downloads", DL, True, False),
    (r"\.(iso|msi|exe|zip|rar|7z|dmg)$", "Bộ cài / file nén", DL, True, False),
    (r"\.(mp4|mov|mkv|avi)$", "Video lớn", MEDIA, True, False),
]]

_ENV = os.environ.get
_NO_DELETE = [os.path.normcase(os.path.abspath(p)) for p in [
    _ENV("WINDIR", ""), _ENV("ProgramFiles", ""), _ENV("ProgramFiles(x86)", ""), _ENV("ProgramW6432", ""),
    _ENV("ProgramData", ""), os.path.join(_ENV("LOCALAPPDATA", ""), "Programs"),
    os.path.join(_ENV("LOCALAPPDATA", ""), "Microsoft"), os.path.join(_ENV("LOCALAPPDATA", ""), "Packages"),
    "/System", "/Library", "/Applications", "/usr", "/bin", "/sbin",
] if p]


def rule_for(path: str) -> Optional[Rule]:
    p = path.replace("/", "\\")
    for r in _RULES:
        if r.pattern.search(p):
            return r if r.check is None or r.check(path) else None
    return None


def hint(path: str) -> str:
    r = rule_for(path)
    return r.text if r else ""


def can_delete(path: str) -> bool:
    r = rule_for(path)
    if not r or not r.deletable:
        return False
    n = os.path.normcase(os.path.abspath(path))
    if any(n == f or n.startswith(f + os.sep) for f in _NO_DELETE) or n.strip(os.sep).count(os.sep) < 2:
        return False
    if os.path.ismount(path) or os.path.islink(path) or getattr(os.path, "isjunction", lambda _: False)(path):
        return False
    return os.path.exists(path)


@dataclass
class Suggestion:
    path: str
    size: int
    rule: Rule
    is_file: bool
    deletable: bool


def suggestions(tree: DiskTree, limit: int = 300) -> List[Suggestion]:
    """Chỗ có luật khớp, lớn trước, bỏ mục con nằm trong mục đã lấy."""
    picked: List[str] = []
    cands = [(s, p, False) for p, s in tree.sizes.items() if p != tree.root] + \
            [(s, p, True) for s, p, _ in tree.big_files]
    out: List[Suggestion] = []
    for size, path, is_file in sorted(cands, reverse=True):
        if any(path.startswith(q + os.sep) for q in picked):
            continue
        r = rule_for(path)
        if not r:
            continue
        picked.append(path)
        out.append(Suggestion(path, size, r, is_file, can_delete(path)))
        if len(out) >= limit:
            break
    return out


def top_level(paths: List[str]) -> List[str]:
    """Bỏ đường dẫn nằm trong một đường dẫn khác của danh sách."""
    keep = sorted(set(paths), key=len)
    out: List[str] = []
    for p in keep:
        if not any(p.startswith(q + os.sep) for q in out):
            out.append(p)
    return out


def delete_paths(paths: List[str], progress: Optional[Callable[[int, str], None]] = None) -> Tuple[List[str], List[str]]:
    """Xoá vĩnh viễn. Kiểm tra lại can_delete từng mục. Trả (đã xoá, còn sót)."""
    from .cleaner import _on_rmtree_error
    done, failed = [], []
    for i, p in enumerate(top_level(paths)):
        if progress:
            progress(i, p)
        if not can_delete(p):
            failed.append(p)
            continue
        try:
            if os.path.isdir(p):
                shutil.rmtree(p, onerror=_on_rmtree_error)
            else:
                os.chmod(p, 0o666)
                os.remove(p)
        except OSError:
            pass
        (failed if os.path.exists(p) else done).append(p)
    return done, failed


def forget(tree: DiskTree, path: str):
    """Cập nhật cây sau khi xoá path: bỏ nhánh, trừ dung lượng các thư mục cha."""
    is_file = path not in tree.sizes
    size = tree.sizes.get(path) or next((s for s, p, _ in tree.big_files if p == path), 0)
    pre = path + os.sep
    for k in [k for k in tree.sizes if k == path or k.startswith(pre)]:
        tree.sizes.pop(k)
        tree.kids.pop(k, None)
        tree.files_here.pop(k, None)
    tree.big_files = [f for f in tree.big_files if f[1] != path and not f[1].startswith(pre)]
    for v in tree.kids.values():
        if path in v:
            v.remove(path)
    parent = os.path.dirname(path)
    if is_file and parent in tree.files_here:
        tree.files_here[parent] -= size
    d = path
    while d != tree.root:
        nd = os.path.dirname(d)
        if nd == d:
            break
        d = nd
        if d in tree.sizes:
            tree.sizes[d] -= size
    tree.scanned -= size
    tree.used -= size


# ================== VÌ SAO MÁY NẶNG ==================

@dataclass
class Finding:
    level: str  # "bad" | "warn" | "ok"
    title: str
    detail: str = ""


_PS_PROCS = (
    "[Console]::OutputEncoding=[Text.Encoding]::UTF8; $a=@{}; Get-Process | % { $a[$_.Id]=$_.CPU }; "
    "Start-Sleep -Milliseconds SLEEP_MS; Get-Process | % { [pscustomobject]@{n=$_.ProcessName; m=$_.WorkingSet64; "
    "c=$(if ($a.ContainsKey($_.Id) -and $_.CPU) { $_.CPU - $a[$_.Id] } else { 0 })} } | ConvertTo-Json -Compress"
)


def _raw_processes(sample: float) -> List[Tuple[str, int, float]]:
    """(tên, RAM bytes, giây CPU trong lúc lấy mẫu)."""
    if IS_WIN:
        # ponytail: psutil trên Windows giữ GIL ~4s (proc_info chụp lại cả hệ thống cho mỗi tiến trình hệ thống)
        out = subprocess.run(["powershell", "-NoProfile", "-NonInteractive", "-Command", _PS_PROCS.replace("SLEEP_MS", str(int(sample * 1000)))],
                             capture_output=True, timeout=60, creationflags=subprocess.CREATE_NO_WINDOW).stdout
        data = json.loads(out.decode("utf-8", "replace") or "[]")
        return [(d["n"], int(d["m"] or 0), float(d["c"] or 0)) for d in (data if isinstance(data, list) else [data])]
    procs = list(psutil.process_iter(["name", "memory_info"]))
    for p in procs:
        try:
            p.cpu_times()
            p.cpu_percent(None)
        except psutil.Error:
            pass
    time.sleep(sample)
    rows = []
    for p in procs:
        try:
            mi = p.info["memory_info"]
            rows.append((p.info["name"] or "?", mi.rss if mi else 0, p.cpu_percent(None) / 100 * sample))
        except psutil.Error:
            continue
    return rows


def top_processes(sample: float = 1.0) -> List[Tuple[str, int, int, float]]:
    """(tên, số tiến trình, RAM bytes, CPU % cả máy) gộp theo tên, RAM giảm dần."""
    ncpu = psutil.cpu_count() or 1
    groups: Dict[str, List[float]] = {}
    for name, mem, cpu_sec in _raw_processes(sample):
        name = name.removesuffix(".exe")
        if name in ("System Idle Process", "Idle"):
            continue
        g = groups.setdefault(name, [0, 0, 0.0])
        g[0] += 1
        g[1] += mem
        g[2] += cpu_sec / sample / ncpu * 100
    rows = [(k, int(v[0]), int(v[1]), v[2]) for k, v in groups.items()]
    return sorted(rows, key=lambda r: -r[2])


def startup_items() -> List[Tuple[str, str]]:
    """(tên, nguồn) các app tự chạy cùng Windows, bỏ qua mục đã tắt trong Task Manager."""
    if not IS_WIN:
        return []
    out: List[Tuple[str, str]] = []
    approved = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved"
    run_keys = [
        (winreg.HKEY_CURRENT_USER, r"Software\Microsoft\Windows\CurrentVersion\Run", "Run"),
        (winreg.HKEY_LOCAL_MACHINE, r"Software\Microsoft\Windows\CurrentVersion\Run", "Run"),
        (winreg.HKEY_LOCAL_MACHINE, r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run", "Run32"),
    ]
    for hive, path, kind in run_keys:
        disabled = _disabled_startup(hive, approved + "\\" + kind)
        for name, _ in _reg_values(hive, path):
            if name not in disabled:
                out.append((name, "Registry"))
    folders = [
        os.path.join(os.environ.get("APPDATA", ""), r"Microsoft\Windows\Start Menu\Programs\Startup"),
        os.path.join(os.environ.get("PROGRAMDATA", ""), r"Microsoft\Windows\Start Menu\Programs\Startup"),
    ]
    disabled = _disabled_startup(winreg.HKEY_CURRENT_USER, approved + r"\StartupFolder") | \
        _disabled_startup(winreg.HKEY_LOCAL_MACHINE, approved + r"\StartupFolder")
    for f in folders:
        try:
            for n in os.listdir(f):
                if n.lower() != "desktop.ini" and n not in disabled:
                    out.append((os.path.splitext(n)[0], "Startup"))
        except OSError:
            pass
    return out


def _reg_values(hive, path) -> List[Tuple[str, object]]:
    try:
        k = winreg.OpenKey(hive, path)
    except OSError:
        return []
    vals = []
    i = 0
    while True:
        try:
            n, v, _ = winreg.EnumValue(k, i)
        except OSError:
            break
        vals.append((n, v))
        i += 1
    return vals


def _disabled_startup(hive, path) -> set:
    return {n for n, v in _reg_values(hive, path) if isinstance(v, bytes) and v and v[0] & 1}


def health(procs: List[Tuple[str, int, int, float]], startups: List[Tuple[str, str]]) -> List[Finding]:
    f: List[Finding] = []
    drive = system_drive()
    du = shutil.disk_usage(drive)
    pct = du.free / du.total * 100
    if pct < 10:
        f.append(Finding("bad", f"Ổ {drive[:2]} gần đầy: còn {du.free / GB:.0f} GB ({pct:.0f}%)",
                         "Dưới 10% trống Windows chậm rõ (pagefile, cập nhật, cache). Xem tab Dung lượng."))
    elif pct < 20:
        f.append(Finding("warn", f"Ổ {drive[:2]} còn {du.free / GB:.0f} GB ({pct:.0f}%)", "Nên giữ ≥ 20% trống."))
    else:
        f.append(Finding("ok", f"Ổ {drive[:2]} còn {du.free / GB:.0f} GB ({pct:.0f}%)"))

    vm = psutil.virtual_memory()
    by_mem = sorted(procs, key=lambda r: -r[2])[:3]
    hogs = ", ".join(f"{n} {m / GB:.1f} GB" for n, _, m, _ in by_mem)
    lvl = "bad" if vm.percent >= 85 else "warn" if vm.percent >= 70 else "ok"
    f.append(Finding(lvl, f"RAM dùng {vm.percent:.0f}% ({vm.used / GB:.1f}/{vm.total / GB:.0f} GB)", f"Ăn nhiều: {hogs}"))

    cpu = sum(p[3] for p in procs)
    top = max(procs, key=lambda r: r[3], default=None)
    if top and cpu >= 50:
        f.append(Finding("bad" if cpu >= 80 else "warn", f"CPU đang bận {cpu:.0f}%", f"Nặng nhất: {top[0]} {top[3]:.0f}%"))

    n = len(startups)
    if n > 8:
        f.append(Finding("warn" if n <= 15 else "bad", f"{n} app tự chạy cùng Windows",
                         "Tắt bớt để khởi động nhanh và đỡ RAM."))

    up_days = (time.time() - psutil.boot_time()) / 86400
    if up_days >= 7:
        f.append(Finding("warn", f"Máy chưa khởi động lại {up_days:.0f} ngày", "Restart để giải phóng RAM rò rỉ."))
    return f


# ================== APP LÂU KHÔNG DÙNG ==================

@dataclass
class InstalledApp:
    name: str
    size: int
    location: str
    uninstall: str
    installed: Optional[float]
    last_used: Optional[float]


_KNOWN_FOLDERS = {
    "{6D809377-6AF0-444B-8957-A3773F02200E}": os.environ.get("ProgramW6432", os.environ.get("ProgramFiles", "")),
    "{7C5A40EF-A0FB-4BFC-874A-C0F2E0B9FA8E}": os.environ.get("ProgramFiles(x86)", ""),
    "{F38BF404-1D43-42F2-9305-67DE0B28FC23}": os.environ.get("WINDIR", ""),
    "{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}": os.path.join(os.environ.get("WINDIR", ""), "System32"),
}
_VER_RE = re.compile(r"[\s\-_]*\(?v?\d+(\.\d+)+[\w\.\-]*\)?|\s*\((x64|x86|64-bit|32-bit)\)", re.I)
_NOISE_RE = re.compile(r"redistributable|runtime|sdk|driver|\.net|update|hotfix|visual c\+\+|webview|"
                       r"vc_redist|directx|framework|bootstrapper|targeting pack|host", re.I)


def _norm_name(s: str) -> str:
    return _VER_RE.sub("", s).strip().lower()


def _user_assist() -> List[Tuple[str, float]]:
    """(tên/đường dẫn đã giải mã, lần mở cuối) từ lịch sử Explorer."""
    out = []
    base = r"Software\Microsoft\Windows\CurrentVersion\Explorer\UserAssist"
    try:
        root = winreg.OpenKey(winreg.HKEY_CURRENT_USER, base)
        n_sub = winreg.QueryInfoKey(root)[0]
    except OSError:
        return out
    for i in range(n_sub):
        for name, data in _reg_values(root, winreg.EnumKey(root, i) + r"\Count"):
            if not isinstance(data, bytes) or len(data) < 68:
                continue
            ft = struct.unpack_from("<Q", data, 60)[0]
            if not ft:
                continue
            path = codecs.decode(name, "rot13")
            for guid, real in _KNOWN_FOLDERS.items():
                if path.startswith(guid) and real:
                    path = real + path[len(guid):]
            out.append((path.lower(), ft / 1e7 - 11644473600))
    return out


def installed_apps() -> List[InstalledApp]:
    if not IS_WIN:
        return []
    keys = [
        (winreg.HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"),
        (winreg.HKEY_LOCAL_MACHINE, r"SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall"),
        (winreg.HKEY_CURRENT_USER, r"SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall"),
    ]
    ua = _user_assist()
    ua_names = [(os.path.basename(p), t) for p, t in ua]
    apps: Dict[str, InstalledApp] = {}
    for hive, path in keys:
        try:
            root = winreg.OpenKey(hive, path)
            n_sub = winreg.QueryInfoKey(root)[0]
        except OSError:
            continue
        for i in range(n_sub):
            try:
                k = winreg.OpenKey(root, winreg.EnumKey(root, i))
            except OSError:
                continue
            v = dict(_reg_values(k, ""))
            name = v.get("DisplayName")
            un = v.get("UninstallString")
            if not name or not un or v.get("SystemComponent") == 1 or v.get("ParentKeyName") or _NOISE_RE.search(name):
                continue
            loc = str(v.get("InstallLocation") or "").strip('" ').rstrip("\\").lower()
            icon = str(v.get("DisplayIcon") or "").split(",")[0].strip('" ').lower()
            exe = os.path.basename(icon) if icon.endswith(".exe") else ""
            nm = _norm_name(name)
            last = None
            for p, t in ua:
                if (len(loc) > 3 and p.startswith(loc + "\\")) or (exe and p.endswith("\\" + exe)):
                    last = max(last or 0, t)
            for base, t in ua_names:
                if base.endswith(".lnk") and _norm_name(base[:-4]) == nm:
                    last = max(last or 0, t)
            size = int(v.get("EstimatedSize") or 0) * 1024
            inst = _parse_install_date(v.get("InstallDate"))
            prev = apps.get(name)
            if prev is None or size > prev.size:
                apps[name] = InstalledApp(name, size, loc, str(un), inst, last)
    return list(apps.values())


def _parse_install_date(s) -> Optional[float]:
    try:
        return time.mktime(time.strptime(str(s), "%Y%m%d"))
    except (ValueError, TypeError, OverflowError):
        return None


def unused_apps(apps: List[InstalledApp], days: int = 60) -> List[InstalledApp]:
    """App mở lần cuối > days ngày, hoặc không thấy mở và cài > days ngày. Lớn trước."""
    cutoff = time.time() - days * 86400
    out = [a for a in apps if (a.last_used and a.last_used < cutoff) or
           (not a.last_used and a.installed and a.installed < cutoff)]
    return sorted(out, key=lambda a: -a.size)


def _selfcheck_delete():
    import tempfile
    tmp = tempfile.mkdtemp(prefix="kleaner-test-")
    repo, loose = os.path.join(tmp, "repo"), os.path.join(tmp, "loose")
    for d in [".git", "node_modules", "target", "src"]:
        os.makedirs(os.path.join(repo, d))
    os.makedirs(os.path.join(loose, "node_modules"))
    for f, n in [("package.json", 10), ("Cargo.toml", 10), ("node_modules/a.js", 3000), ("target/CACHEDIR.TAG", 10),
                 ("target/big.bin", 5000), ("src/main.rs", 500), ("../loose/node_modules/b.js", 100)]:
        with open(os.path.join(repo, f), "wb") as fh:
            fh.write(b"x" * n)
    nm, tg = os.path.join(repo, "node_modules"), os.path.join(repo, "target")
    assert can_delete(nm) and can_delete(tg)
    assert not can_delete(os.path.join(loose, "node_modules")), "ngoài repo git không được xoá"
    assert not can_delete(os.path.join(repo, "src")) and not can_delete(repo)
    tree = scan_disk(tmp, keep_min=0)
    before = tree.sizes[tmp]
    sugg = {sg.path for sg in suggestions(tree) if sg.deletable}
    assert sugg == {nm, tg}, sugg
    done, failed = delete_paths([nm, tg, os.path.join(tg, "big.bin")])
    assert set(done) == {nm, tg} and not failed and os.path.exists(os.path.join(repo, "src", "main.rs"))
    for p in done:
        forget(tree, p)
    assert tree.sizes[tmp] == before - 3000 - 5010 and nm not in tree.sizes
    shutil.rmtree(tmp)
    print("selfcheck xoá: ok")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    apps = installed_apps()
    assert apps, "không đọc được danh sách app"
    for a in unused_apps(apps)[:15]:
        lu = time.strftime("%d/%m/%Y", time.localtime(a.last_used)) if a.last_used else "chưa thấy mở"
        print(f"{a.size / GB:6.2f} GB  {lu:>12}  {a.name}")
    procs = top_processes()
    for x in health(procs, startup_items()):
        print(x.level, x.title, "|", x.detail)
    t = time.time()
    tree = scan_disk(os.path.join(os.path.expanduser("~"), "AppData"))
    assert tree.sizes and tree.scanned > 0
    print(f"AppData {tree.scanned / GB:.1f} GB trong {time.time() - t:.1f}s")
    for sg in suggestions(tree)[:10]:
        print(f"  {sg.size / GB:6.2f} GB  {'x' if sg.deletable else ' '} {sg.path}  -> {sg.rule.text}")
    _selfcheck_delete()

