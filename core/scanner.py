"""Quét Dọn nhanh: theo từng luật, đo dung lượng, kiểm tra an toàn."""

import os
import re
import json
import ctypes
import fnmatch
import subprocess
from typing import Callable, List, Optional, Tuple

from .common import IS_WIN, NO_WINDOW, CleanItem, CleanRule, format_size
from .safety import is_safe_target
from .duplicates import find_duplicates
from .rules import RULES

if IS_WIN:
    from .common import SHQUERYRBINFO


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


def get_docker_scan_info() -> Tuple[int, int, List[Tuple[str, int]]]:
    """Lấy thông tin rác Docker có thể dọn dẹp được."""
    try:
        out = subprocess.check_output(
            ['docker', 'system', 'df', '--format', '{{json .}}'],
            text=True,
            timeout=3,
            stderr=subprocess.DEVNULL,
            **NO_WINDOW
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

            elif rule.is_special and rule.id == "duplicates":
                if progress_cb:
                    progress_cb(rule.name, "Đang tìm file trùng...")
                try:
                    cat_result.items = find_duplicates()
                    cat_result.total_size = sum(i.size for i in cat_result.items)
                    cat_result.file_count = len(cat_result.items)
                except Exception as e:
                    cat_result.error_message = str(e)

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
