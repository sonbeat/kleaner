"""Dọn chuyên sâu (gợi ý xoá) và Cây thư mục (xoá thủ công), dùng chung một lần quét."""

import os
import sys
import time
import shutil
import threading
import customtkinter as ctk
from typing import Dict, List, Optional

from core import disk_rules as dr, disk_scan as ds, mft
from core.common import format_size, is_admin, relaunch_as_admin
from .disk_views import DiskViews
from .theme import COLORS
from .widgets import ConfirmDialog, arm, btn, clear, font, list_frame, open_path, short


class DiskPanel(DiskViews, ctk.CTkFrame):
    def __init__(self, parent):
        super().__init__(parent, fg_color=COLORS["bg"], corner_radius=0)
        self.tree: Optional[ds.DiskTree] = None
        self.cur = ""
        self.scanning = self.cancel_scan = False
        self.mode = "deep"
        self.sel: Dict[str, Dict[str, int]] = {"deep": {}, "tree": {}}
        self.grid_columnconfigure(0, weight=1)
        self.grid_rowconfigure(0, weight=1)
        page = ctk.CTkFrame(self, fg_color="transparent")
        page.grid(row=0, column=0, sticky="nsew", padx=14, pady=(12, 0))
        page.grid_columnconfigure(0, weight=1)
        page.grid_rowconfigure(1, weight=1)
        self.status = ctk.CTkLabel(self, text="", font=font(11), text_color=COLORS["fg_muted"], anchor="w")
        self.status.grid(row=1, column=0, sticky="ew", padx=14, pady=(0, 8))
        self._build(page)

    def set_mode(self, mode: str):
        self.mode = mode
        tree = mode == "tree"
        self.view_btns.pack(side="left") if tree else self.view_btns.pack_forget()
        for w in (self.up_btn, self.open_btn):
            w.grid() if tree else w.grid_remove()
        self._refresh()

    def _refresh(self):
        self.selected = self.sel[self.mode]
        if self.tree:
            self._render_suggestions() if self.mode == "deep" else self._render_dir(self.cur or self.tree.root)
        self._update_sel()

    def _ui(self, fn):
        try:
            self.after(0, fn)
        except Exception:
            pass

    def _build(self, page):
        top = ctk.CTkFrame(page, fg_color="transparent")
        top.grid(row=0, column=0, sticky="ew", pady=(0, 6))
        self.drive_map = {}
        for d in ds.drives():
            try:
                u = shutil.disk_usage(d)
                self.drive_map[f"{d}  ·  trống {format_size(u.free)} / {format_size(u.total)}"] = d
            except OSError:
                pass
        labels = list(self.drive_map)
        sysd = next((k for k, v in self.drive_map.items() if v == ds.system_drive()), labels[0])
        self.drive_pick = ctk.CTkOptionMenu(
            top, values=labels, width=240, height=28, corner_radius=5, font=font(11, True),
            dropdown_font=font(11), fg_color=COLORS["surface"], button_color=COLORS["field_hi"],
            button_hover_color=COLORS["line_hover"], text_color=COLORS["fg"],
            dropdown_fg_color=COLORS["surface"], dropdown_hover_color=COLORS["field_hi"],
            dropdown_text_color=COLORS["fg"])
        self.drive_pick.set(sysd)
        self.drive_pick.pack(side="left")
        self.scan_btn = btn(top, "Bắt đầu phân tích", self._start_disk_scan, primary=True, width=140)
        self.scan_btn.pack(side="left", padx=6)
        if sys.platform == "win32":
            self.fast_var = ctk.BooleanVar(value=is_admin())
            ctk.CTkCheckBox(top, text="Tăng tốc (quyền admin)", variable=self.fast_var, command=self._toggle_fast,
                            font=font(11, True), text_color=COLORS["fg_muted"], checkbox_width=16, checkbox_height=16,
                            corner_radius=8, border_width=2, border_color="#525252", fg_color=COLORS["accent"],
                            hover_color=COLORS["accent_hover"], checkmark_color=COLORS["on_accent"]).pack(side="left", padx=(4, 10))
        self.view_btns = ctk.CTkFrame(top, fg_color="transparent")
        btn(self.view_btns, "Thư mục", lambda: self.tree and self._render_dir(self.cur or self.tree.root),
             width=80).pack(side="left")
        btn(self.view_btns, "File lớn nhất", self._render_big_files, width=100).pack(side="left", padx=6)

        nav = ctk.CTkFrame(page, fg_color="transparent")
        nav.grid(row=2, column=0, sticky="ew", pady=(6, 0))
        nav.grid_columnconfigure(1, weight=1)
        self.up_btn = btn(nav, "← Lên", self._go_up, width=64)
        self.up_btn.grid(row=0, column=0)
        self.path_lbl = ctk.CTkLabel(nav, text="Chọn ổ rồi bấm Bắt đầu phân tích (1–5 phút, bật Tăng tốc còn khoảng 20 giây).", font=font(11),
                                     text_color=COLORS["fg_muted"], anchor="w")
        self.path_lbl.grid(row=0, column=1, sticky="ew", padx=8)
        self.open_btn = btn(nav, "Mở thư mục", lambda: self.cur and open_path(self.cur), width=96)
        self.open_btn.grid(row=0, column=2)

        bar = ctk.CTkFrame(page, fg_color=COLORS["surface"], corner_radius=6, border_width=1, border_color=COLORS["line"])
        bar.grid(row=3, column=0, sticky="ew", pady=(6, 0))
        bar.grid_columnconfigure(0, weight=1)
        self.sel_lbl = ctk.CTkLabel(bar, text="", font=font(12, True), text_color=COLORS["fg"], anchor="w")
        self.sel_lbl.grid(row=0, column=0, sticky="ew", padx=12, pady=8)
        btn(bar, "Bỏ chọn", self._clear_selection, width=80).grid(row=0, column=1, padx=6)
        self.del_btn = btn(bar, "Xoá đã chọn", self._confirm_delete, danger=True, width=130)
        self.del_btn.grid(row=0, column=2, padx=(0, 8))

        self.disk_list = list_frame(page)
        self.selected = self.sel[self.mode]
        self.row_vars: Dict[str, ctk.BooleanVar] = {}
        self.sugg: List[dr.Suggestion] = []
        self.view = lambda: None
        self._update_sel()

    def _start_disk_scan(self):
        if self.scanning:
            self.cancel_scan = True
            return
        root = self.drive_map[self.drive_pick.get()]
        self.tree, self.cur = None, ""
        self.drive_pick.configure(state="disabled")
        self.scanning, self.cancel_scan = True, False
        self.scan_btn.configure(text="Dừng")
        clear(self.disk_list)
        t0 = time.time()

        fast = getattr(self, "fast_var", None) is not None and self.fast_var.get() and mft.supported(root)
        unit = "bản ghi MFT" if fast else "tệp"

        def progress(path, n):
            self._ui(lambda: self.status.configure(text=f"Đang quét {n:,} {unit} · {int(time.time() - t0)}s · {path[:90]}"))

        def work():
            stop = lambda: self.cancel_scan
            try:
                tree = mft.scan_mft(root, progress, stop) if fast else ds.scan_disk(root, progress, stop)
            except InterruptedError:
                return self._ui(self._scan_stopped)
            except OSError:
                tree = ds.scan_disk(root, progress, stop)
            sugg = dr.suggestions(tree)
            self._ui(lambda: self._disk_done(tree, sugg, time.time() - t0))
        threading.Thread(target=work, daemon=True).start()

    def _toggle_fast(self):
        if not self.fast_var.get() or is_admin():
            return
        if relaunch_as_admin():
            self.winfo_toplevel().destroy()
        else:
            self.fast_var.set(False)
            self.status.configure(text="Chưa được cấp quyền admin, vẫn quét cách thường.")

    def _scan_stopped(self):
        self.scanning = False
        self.scan_btn.configure(text="Bắt đầu phân tích")
        self.drive_pick.configure(state="normal")
        self.status.configure(text="Đã dừng.")

    def _disk_done(self, tree: ds.DiskTree, sugg: List[dr.Suggestion], secs: float):
        self.scanning = False
        self.scan_btn.configure(text="Phân tích lại")
        self.drive_pick.configure(state="normal")
        self.tree, self.sugg, self.cur = tree, sugg, tree.root
        self.sel = {"deep": {sg.path: sg.size for sg in sugg if sg.deletable and sg.rule.default}, "tree": {}}
        word = "Đã dừng" if self.cancel_scan else "Xong"
        self.status.configure(text=f"{word} trong {secs:.0f}s · đọc được {format_size(tree.scanned)} / đã dùng {format_size(tree.used)}")
        self._refresh()

    # ---- chọn & xoá ----
    def _update_sel(self):
        eff = ds.top_level(list(self.selected))
        size = sum(self.selected[p] for p in eff)
        self.sel_lbl.configure(text=f"Đã chọn {len(eff)} mục · {format_size(size)}" if eff else "Tích vào mục muốn xoá")
        arm(self.del_btn, bool(eff))
        self.del_btn.configure(text=f"Xoá {format_size(size)}" if eff else "Xoá đã chọn")

    def _set(self, path: str, size: int, on: bool):
        if on:
            self.selected[path] = size
        else:
            self.selected.pop(path, None)
        if path in self.row_vars:
            self.row_vars[path].set(on)

    def _clear_selection(self):
        for p in list(self.selected):
            self._set(p, 0, False)
        self._update_sel()

    def _confirm_delete(self):
        eff = ds.top_level(list(self.selected))
        if not eff:
            return
        size = sum(self.selected[p] for p in eff)
        lines = "\n".join("• " + short(p, 64) for p in eff[:8])
        if len(eff) > 8:
            lines += f"\n… và {len(eff) - 8} mục khác"
        ConfirmDialog(self, f"Xoá vĩnh viễn {format_size(size)}?",
                      f"{len(eff)} mục, KHÔNG vào Thùng rác, không khôi phục được:\n{lines}",
                      "Xoá vĩnh viễn", lambda: self._delete(eff), require="xoa")

    def _delete(self, paths: List[str]):
        arm(self.del_btn, False)
        self.scan_btn.configure(state="disabled")

        def progress(i, p):
            self._ui(lambda: self.status.configure(text=f"Đang xoá {i + 1}/{len(paths)}: {short(p, 80)}"))

        def work():
            done, failed = dr.delete_paths(paths, progress, self.mode == "tree")
            self._ui(lambda: self._delete_done(done, failed))
        threading.Thread(target=work, daemon=True).start()

    def _delete_done(self, done: List[str], failed: List[str]):
        self.scan_btn.configure(state="normal")
        freed = sum(self.selected.get(p, 0) for p in done)
        for p in done:
            ds.forget(self.tree, p)
        gone = lambda p: p in failed or any(p == d or p.startswith(d + os.sep) for d in done)
        self.sel = {m: {p: s for p, s in sel.items() if not gone(p)} for m, sel in self.sel.items()}
        self.selected = self.sel[self.mode]
        self.sugg = dr.suggestions(self.tree)
        msg = f"Đã xoá {len(done)} mục, giải phóng {format_size(freed)}."
        if failed:
            msg += f" Còn sót {len(failed)} mục (đang mở/bị khoá): {short(failed[0], 50)}"
        self.status.configure(text=msg)
        self.view()
        self._update_sel()
