"""
Core Engine: Scanner and Cleaner (Targeted & Ultra-fast)
Chịu trách nhiệm quét tìm và xóa dọn rác với nhiều lớp bảo vệ:
- Luôn kiểm tra qua safety validator trước khi chạm vào bất kỳ file hay thư mục nào.
- Bỏ qua mọi tệp tin đang bị khóa bởi hệ điều hành hoặc ứng dụng khác (In-use).
- Hỗ trợ xóa các thư mục phiên bản cũ (is_dir=True), bộ cài cập nhật thừa, Thùng rác, Docker.
"""

import os
import sys
import re
import shutil
import stat
import fnmatch
import ctypes
import subprocess
import json
from typing import List, Dict, Callable, Optional, Tuple
from .safety import is_safe_target, assert_safe_to_delete, SecurityViolationError
from .rules import CleanRule, CleanItem, RULES

IS_WIN = sys.platform == "win32"
_NO_WINDOW = {"creationflags": subprocess.CREATE_NO_WINDOW} if IS_WIN else {}

if IS_WIN:
    from ctypes import wintypes

    class SHQUERYRBINFO(ctypes.Structure):
        _fields_ = [
            ('cbSize', wintypes.DWORD),
            ('i64Size', ctypes.c_int64),
            ('i64NumItems', ctypes.c_int64),
        ]

    SHERB_FLAGS = 0x00000001 | 0x00000002 | 0x00000004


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


def _parse_size_str(s: str) -> int:
    s = s.strip()
    m = re.search(r'([\d\.]+)\s*([a-zA-Z]+)', s)
    if not m:
        return 0
    val, unit = float(m.group(1)), m.group(2).upper()
    units = {'B': 1, 'KB': 1024, 'MB': 1024**2, 'GB': 1024**3, 'TB': 1024**4}
    for k, mult in units.items():
        if unit.startswith(k):
            return int(val * mult)
    return int(val)


def _on_rmtree_error(func, path, exc_info):
    """Gỡ bỏ thuộc tính Read-Only nếu gặp khi xóa thư mục phiên bản cũ."""
    try:
        os.chmod(path, stat.S_IWRITE)
        func(path)
    except Exception:
        pass


def get_docker_scan_info() -> Tuple[int, int, List[Tuple[str, int]]]:
    """Lấy thông tin rác Docker có thể dọn dẹp được."""
    try:
        out = subprocess.check_output(
            ['docker', 'system', 'df', '--format', '{{json .}}'],
            text=True,
            timeout=3,
            stderr=subprocess.DEVNULL,
            **_NO_WINDOW
        )
        items = []
        total_size = 0
        total_count = 0

        for line in out.strip().splitlines():
            if not line:
                continue
            d = json.loads(line)
            t = d.get('Type', '')
            sz_str = d.get('Size', '0B')
            reclaim_str = d.get('Reclaimable', '0B')
            reclaim_pure = reclaim_str.split('(')[0].strip()
            reclaim_b = _parse_size_str(reclaim_pure)
            count = int(d.get('TotalCount', 0))

            if reclaim_b > 0 or (count > 0 and t != 'Images'):
                total_size += reclaim_b
                total_count += count
                items.append((f"Docker {t} [Đang chiếm: {sz_str} | Có thể dọn: {reclaim_str}]", reclaim_b))

        return total_size, total_count, items
    except Exception:
        return 0, 0, []


class CategoryScanResult:
    def __init__(self, rule: CleanRule):
        self.rule = rule
        self.total_size: int = 0
        self.file_count: int = 0
        self.items: List[CleanItem] = []
        self.custom_allowed_bases: List[str] = []
        self.selected: bool = rule.default_selected
        self.error_message: Optional[str] = None

    @property
    def formatted_size(self) -> str:
        return format_size(self.total_size)


class Scanner:
    def __init__(self, rules: Optional[List[CleanRule]] = None):
        self.rules = rules or RULES
        self.is_cancelled = False

    def cancel(self):
        self.is_cancelled = True

    def scan(
        self,
        progress_cb: Optional[Callable[[str, str], None]] = None,
        category_done_cb: Optional[Callable[[CategoryScanResult], None]] = None
    ) -> List[CategoryScanResult]:
        self.is_cancelled = False
        results: List[CategoryScanResult] = []

        for rule in self.rules:
            if self.is_cancelled:
                break

            cat_result = CategoryScanResult(rule)

            if rule.is_special and rule.id == "recycle_bin":
                try:
                    if progress_cb:
                        progress_cb(rule.name, "Đang truy vấn Windows Recycle Bin...")
                    rbinfo = SHQUERYRBINFO()
                    rbinfo.cbSize = ctypes.sizeof(SHQUERYRBINFO)
                    res = ctypes.windll.shell32.SHQueryRecycleBinW(None, ctypes.byref(rbinfo))
                    if res == 0:
                        cat_result.total_size = max(0, rbinfo.i64Size)
                        cat_result.file_count = max(0, rbinfo.i64NumItems)
                    else:
                        cat_result.error_message = f"Không thể lấy thông tin Thùng rác (mã {res})"
                except Exception as e:
                    cat_result.error_message = str(e)

            elif rule.is_special and rule.id == "docker_cache":
                if progress_cb:
                    progress_cb(rule.name, "Đang kiểm tra Docker daemon...")
                total_sz, count, docker_items = get_docker_scan_info()
                cat_result.total_size = total_sz
                cat_result.file_count = count
                for name, sz in docker_items:
                    cat_result.items.append(CleanItem(
                        path=name,
                        size=sz,
                        category_id=rule.id,
                        display_name=name
                    ))

            elif rule.custom_scanner is not None:
                if progress_cb:
                    progress_cb(rule.name, "Đang dò tìm phiên bản cũ & gói cài đặt thừa...")
                try:
                    found_items, allowed_bases = rule.custom_scanner()
                    valid_items: List[CleanItem] = []
                    for it in found_items:
                        if is_safe_target(it.path, allowed_bases):
                            valid_items.append(it)
                    cat_result.items = valid_items
                    cat_result.custom_allowed_bases = allowed_bases
                    cat_result.total_size = sum(i.size for i in valid_items)
                    cat_result.file_count = len(valid_items)
                except Exception as e:
                    cat_result.error_message = str(e)

            else:
                bases = rule.get_bases()
                for base in bases:
                    if self.is_cancelled:
                        break
                    if not os.path.exists(base):
                        continue

                    self._scan_directory(
                        base_root=base,
                        current_dir=base,
                        rule=rule,
                        cat_result=cat_result,
                        progress_cb=progress_cb
                    )

            results.append(cat_result)
            if category_done_cb:
                category_done_cb(cat_result)

        return results

    def _scan_directory(
        self,
        base_root: str,
        current_dir: str,
        rule: CleanRule,
        cat_result: CategoryScanResult,
        progress_cb: Optional[Callable[[str, str], None]]
    ):
        if self.is_cancelled:
            return

        try:
            with os.scandir(current_dir) as entries:
                for entry in entries:
                    if self.is_cancelled:
                        break

                    entry_path = entry.path

                    if not is_safe_target(entry_path, [base_root]):
                        continue

                    try:
                        if entry.is_file(follow_symlinks=False):
                            filename = entry.name
                            if rule.file_patterns:
                                matched = any(fnmatch.fnmatch(filename.lower(), p.lower()) for p in rule.file_patterns)
                                if not matched:
                                    continue

                            try:
                                size = entry.stat(follow_symlinks=False).st_size
                            except (OSError, PermissionError):
                                size = 0

                            cat_result.total_size += size
                            cat_result.file_count += 1
                            cat_result.items.append(CleanItem(
                                path=entry_path,
                                size=size,
                                category_id=rule.id,
                                is_dir=False
                            ))

                            if progress_cb and cat_result.file_count % 40 == 0:
                                progress_cb(rule.name, entry_path)

                        elif entry.is_dir(follow_symlinks=False):
                            self._scan_directory(base_root, entry_path, rule, cat_result, progress_cb)
                    except (PermissionError, OSError):
                        continue

        except (PermissionError, OSError):
            pass


class Cleaner:
    def __init__(self):
        self.is_cancelled = False

    def cancel(self):
        self.is_cancelled = True

    def clean(
        self,
        results: List[CategoryScanResult],
        progress_cb: Optional[Callable[[int, int, str], None]] = None,
        file_done_cb: Optional[Callable[[str, int, bool, str], None]] = None
    ) -> Dict:
        self.is_cancelled = False
        summary = {
            "freed_bytes": 0,
            "deleted_files": 0,
            "skipped_files": 0,
            "recycle_bin_emptied": False,
            "docker_cleaned": False
        }

        total_items = 0
        categories_to_clean: List[CategoryScanResult] = []
        clean_recycle_bin = False
        clean_docker = False

        for res in results:
            if not res.selected:
                continue
            if res.rule.id == "recycle_bin" and IS_WIN:
                clean_recycle_bin = True
            elif res.rule.id == "docker_cache":
                clean_docker = True
            else:
                categories_to_clean.append(res)
                total_items += len(res.items)

        current_step = 0

        # 1. Xóa các tệp / thư mục phiên bản cũ trong từng danh mục
        for cat in categories_to_clean:
            if self.is_cancelled:
                break

            bases = cat.custom_allowed_bases if cat.rule.custom_scanner else cat.rule.get_bases()

            for item in cat.items:
                if self.is_cancelled:
                    break

                current_step += 1
                if progress_cb:
                    progress_cb(current_step, total_items, item.path)

                try:
                    assert_safe_to_delete(item.path, bases)

                    if os.path.exists(item.path):
                        if item.is_dir and os.path.isdir(item.path):
                            shutil.rmtree(item.path, onerror=_on_rmtree_error)
                            if os.path.exists(item.path):
                                summary["skipped_files"] += 1
                                if file_done_cb:
                                    file_done_cb(item.path, item.size, False, "Một số tệp bên trong đang mở")
                                continue
                        else:
                            try:
                                os.chmod(item.path, stat.S_IWRITE)
                            except Exception:
                                pass
                            os.remove(item.path)

                        summary["freed_bytes"] += item.size
                        summary["deleted_files"] += 1
                        if file_done_cb:
                            file_done_cb(item.path, item.size, True, "")
                    else:
                        summary["freed_bytes"] += item.size
                        summary["deleted_files"] += 1

                except (PermissionError, OSError) as e:
                    summary["skipped_files"] += 1
                    if file_done_cb:
                        file_done_cb(item.path, item.size, False, f"Đang được sử dụng: {e}")
                except SecurityViolationError as e:
                    summary["skipped_files"] += 1
                    if file_done_cb:
                        file_done_cb(item.path, item.size, False, f"Bảo mật chặn: {e}")

            # Dọn thư mục con rỗng đối với quy tắc quét thư mục thông thường
            if not cat.rule.custom_scanner:
                for base in bases:
                    self._remove_empty_subdirs(base, bases)

        # 2. Xóa Thùng rác nếu được chọn
        if clean_recycle_bin and not self.is_cancelled:
            if progress_cb:
                progress_cb(current_step, total_items, "Đang dọn dẹp Thùng rác (Recycle Bin)...")
            try:
                res = ctypes.windll.shell32.SHEmptyRecycleBinW(None, None, SHERB_FLAGS)
                if res == 0:
                    summary["recycle_bin_emptied"] = True
                    for r in results:
                        if r.rule.id == "recycle_bin":
                            summary["freed_bytes"] += r.total_size
                            summary["deleted_files"] += r.file_count
                            break
            except Exception:
                pass

        # 3. Dọn Docker nếu được chọn
        if clean_docker and not self.is_cancelled:
            if progress_cb:
                progress_cb(current_step, total_items, "Đang dọn dẹp Docker (Containers tắt & Volume mồ côi)...")
            try:
                subprocess.run(
                    ['docker', 'system', 'prune', '--volumes', '-f'],
                    stdout=subprocess.DEVNULL,
                    stderr=subprocess.DEVNULL,
                    timeout=30,
                    **_NO_WINDOW
                )
                summary["docker_cleaned"] = True
                for r in results:
                    if r.rule.id == "docker_cache":
                        summary["freed_bytes"] += r.total_size
                        summary["deleted_files"] += r.file_count
                        break
            except Exception:
                pass

        return summary

    def _remove_empty_subdirs(self, current_dir: str, bases: List[str]):
        if not os.path.exists(current_dir) or not os.path.isdir(current_dir):
            return

        try:
            for entry in os.scandir(current_dir):
                if entry.is_dir(follow_symlinks=False):
                    self._remove_empty_subdirs(entry.path, bases)

            if current_dir not in bases and is_safe_target(current_dir, bases):
                try:
                    os.rmdir(current_dir)
                except OSError:
                    pass
        except (PermissionError, OSError):
            pass
