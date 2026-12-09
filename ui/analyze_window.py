"""
Cửa sổ Phân tích máy: Tổng quan (vì sao nặng) · Dung lượng (quét sâu) · Ứng dụng (lâu không dùng).
"""

import os
import sys
import time
import threading
import subprocess
import customtkinter as ctk
from collections import Counter
from typing import Dict, List, Optional

from core import analyzer as az
from core.cleaner import format_size
from .theme import COLORS

FONT = "Segoe UI"
LEVEL_COLOR = {"bad": COLORS["danger"], "warn": "#fbbf24", "ok": COLORS["success"]}
MAX_ROWS = 80
GROUP_ROWS = 30


def _font(size=12, bold=False):
    return ctk.CTkFont(family=FONT, size=size, weight="bold" if bold else "normal")


def _btn(parent, text, command, primary=False, danger=False, width=80):
    if danger:
        colors = dict(fg_color=COLORS["danger"], hover_color=COLORS["danger_hover"], text_color="#ffffff")
    elif primary:
        colors = dict(fg_color=COLORS["accent"], hover_color=COLORS["accent_hover"], text_color=COLORS["on_accent"])
    else:
        colors = dict(fg_color=COLORS["surface"], hover_color=COLORS["field_hi"], text_color=COLORS["fg_muted"],
                      border_width=1, border_color=COLORS["line"])
    return ctk.CTkButton(parent, text=text, command=command, width=width, height=28, corner_radius=5,
                         font=_font(11, True), **colors)


def _open_path(path: str, select: bool = False):
    if sys.platform == "win32":
        if select:
            subprocess.Popen(["explorer", "/select,", os.path.normpath(path)])
        else:
            os.startfile(path)
    else:
        subprocess.Popen(["open", "-R", path] if select else ["open", path])


def _short(p: str, n: int = 78) -> str:
    home = os.path.expanduser("~")
    if p.lower().startswith(home.lower()):
        p = "~" + p[len(home):]
    return p if len(p) <= n else "…" + p[-(n - 1):]


def _days_ago(ts: Optional[float]) -> str:
    if not ts:
        return "Chưa thấy mở"
    d = int((time.time() - ts) / 86400)
    return f"Mở lần cuối {time.strftime('%d/%m/%Y', time.localtime(ts))} ({d} ngày)"


class ConfirmDialog(ctk.CTkToplevel):
    def __init__(self, parent, title: str, message: str, ok_text: str, on_ok, require: str = ""):
        super().__init__(parent)
        self.title(title)
        self.resizable(False, False)
        self.configure(fg_color=COLORS["bg"])
        self.transient(parent)
        self.grab_set()
        card = ctk.CTkFrame(self, fg_color=COLORS["surface"], corner_radius=8, border_width=1,
                            border_color=COLORS["line"])
        card.pack(fill="both", expand=True, padx=14, pady=14)
        ctk.CTkLabel(card, text="⚠  " + title, font=_font(14, True), text_color=COLORS["danger"]).pack(
            anchor="w", padx=16, pady=(14, 4))
        ctk.CTkLabel(card, text=message, font=_font(12), text_color=COLORS["fg_muted"], wraplength=420,
                     justify="left").pack(anchor="w", padx=16)
        row = ctk.CTkFrame(card, fg_color="transparent")
        ok = _btn(row, ok_text, lambda: (self.destroy(), on_ok()), danger=True, width=120)
        if require:
            ctk.CTkLabel(card, text=f"Gõ \"{require}\" để xác nhận", font=_font(11), text_color=COLORS["fg_muted"]).pack(
                anchor="w", padx=16, pady=(10, 2))
            entry = ctk.CTkEntry(card, height=32, corner_radius=5, fg_color=COLORS["bg"], border_color=COLORS["line"],
                                 text_color=COLORS["fg"], font=_font(12))
            entry.pack(fill="x", padx=16)
            ok.configure(state="disabled")
            entry.bind("<KeyRelease>", lambda _e: ok.configure(
                state="normal" if entry.get().strip().lower() in (require, "xoá") else "disabled"))
            entry.focus_set()
        row.pack(side="bottom", fill="x", padx=16, pady=12)
        ok.pack(side="right")
        _btn(row, "Huỷ", self.destroy).pack(side="right", padx=6)


class AnalyzeWindow(ctk.CTkToplevel):
    def __init__(self, parent):
        super().__init__(parent)
        self.title("Phân tích máy")
        self.geometry("780x620")
        self.minsize(640, 480)
        self.configure(fg_color=COLORS["bg"])
        self.transient(parent)

        self.tree: Optional[az.DiskTree] = None
        self.cur: str = ""
        self.scanning = False
        self.cancel_scan = False
        self.apps_loaded = False

        self.grid_columnconfigure(0, weight=1)
        self.grid_rowconfigure(1, weight=1)

        self.tabs = ctk.CTkSegmentedButton(
            self, values=["Tổng quan", "Dung lượng", "Ứng dụng"], command=self._show_tab,
            font=_font(12, True), height=30, fg_color=COLORS["surface"],
            selected_color=COLORS["accent"], selected_hover_color=COLORS["accent_hover"],
            unselected_color=COLORS["surface"], unselected_hover_color=COLORS["field_hi"],
            text_color=COLORS["fg"])
        self.tabs.grid(row=0, column=0, sticky="w", padx=14, pady=(12, 8))

        self.pages = {name: ctk.CTkFrame(self, fg_color="transparent") for name in ("Tổng quan", "Dung lượng", "Ứng dụng")}
        for p in self.pages.values():
            p.grid_columnconfigure(0, weight=1)
            p.grid_rowconfigure(1, weight=1)

        self.status = ctk.CTkLabel(self, text="", font=_font(11), text_color=COLORS["fg_muted"], anchor="w")
        self.status.grid(row=2, column=0, sticky="ew", padx=14, pady=(0, 8))

        self._build_overview()
        self._build_disk()
        self._build_apps()
        self.tabs.set("Tổng quan")
        self._show_tab("Tổng quan")
        self.protocol("WM_DELETE_WINDOW", self._close)

    def _close(self):
        self.cancel_scan = True
        self.destroy()

    def _ui(self, fn):
        try:
            self.after(0, fn)
        except Exception:
            pass

    def _show_tab(self, name: str):
        for n, p in self.pages.items():
            if n == name:
                p.grid(row=1, column=0, sticky="nsew", padx=14)
            else:
                p.grid_remove()
        if name == "Ứng dụng" and not self.apps_loaded:
            self.apps_loaded = True
            self._load_apps()

    def _list(self, parent, row=1):
        sf = ctk.CTkScrollableFrame(parent, fg_color=COLORS["surface"], corner_radius=6, border_width=1,
                                    border_color=COLORS["line"], scrollbar_button_color="#2b2b2b",
                                    scrollbar_button_hover_color="#3f3f46")
        sf.grid(row=row, column=0, sticky="nsew")
        sf.grid_columnconfigure(0, weight=1)
        return sf

    @staticmethod
    def _clear(frame):
        for w in frame.winfo_children():
            w.destroy()

    # ================== TỔNG QUAN ==================
    def _build_overview(self):
        page = self.pages["Tổng quan"]
        top = ctk.CTkFrame(page, fg_color="transparent")
        top.grid(row=0, column=0, sticky="ew", pady=(0, 6))
        _btn(top, "Phân tích lại", self._load_overview, primary=True, width=110).pack(side="left")
        if sys.platform == "win32":
            _btn(top, "Tắt app khởi động", lambda: os.startfile("ms-settings:startupapps"), width=130).pack(
                side="left", padx=6)
            _btn(top, "Task Manager", lambda: subprocess.Popen(["taskmgr"]), width=110).pack(side="left")
        self.ov_list = self._list(page)
        self._load_overview()

    def _load_overview(self):
        self._clear(self.ov_list)
        ctk.CTkLabel(self.ov_list, text="Đang phân tích...", font=_font(12), text_color=COLORS["fg_muted"]).grid(
            row=0, column=0, sticky="w", padx=10, pady=10)

        def work():
            procs = az.top_processes()
            starts = az.startup_items()
            finds = az.health(procs, starts)
            self._ui(lambda: self._render_overview(finds, procs, starts))
        threading.Thread(target=work, daemon=True).start()

    def _section(self, parent, r, text):
        ctk.CTkLabel(parent, text=text, font=_font(12, True), text_color=COLORS["fg_muted"], anchor="w").grid(
            row=r, column=0, sticky="w", padx=10, pady=(12, 4))
        return r + 1

    def _render_overview(self, finds: List[az.Finding], procs, starts):
        lst = self.ov_list
        self._clear(lst)
        r = self._section(lst, 0, "Vì sao máy nặng")
        for f in sorted(finds, key=lambda x: ["bad", "warn", "ok"].index(x.level)):
            row = ctk.CTkFrame(lst, fg_color="transparent")
            row.grid(row=r, column=0, sticky="ew", padx=10, pady=2)
            ctk.CTkLabel(row, text="●", text_color=LEVEL_COLOR[f.level], font=_font(14)).pack(side="left", padx=(0, 8))
            ctk.CTkLabel(row, text=f.title, font=_font(12, True), text_color=COLORS["fg"]).pack(side="left")
            if f.detail:
                ctk.CTkLabel(row, text="  ·  " + f.detail, font=_font(11), text_color=COLORS["fg_muted"]).pack(side="left")
            r += 1

        r = self._section(lst, r, "Ăn RAM / CPU nhiều nhất")
        for name, n, mem, cpu in procs[:10]:
            row = ctk.CTkFrame(lst, fg_color="transparent")
            row.grid(row=r, column=0, sticky="ew", padx=10, pady=1)
            row.grid_columnconfigure(0, weight=1)
            label = f"{name}" + (f"  ×{n}" if n > 1 else "")
            ctk.CTkLabel(row, text=label, font=_font(12), text_color=COLORS["fg"], anchor="w").grid(row=0, column=0, sticky="w")
            ctk.CTkLabel(row, text=f"CPU {cpu:.0f}%", font=_font(11), text_color=COLORS["fg_muted"], width=70).grid(row=0, column=1)
            ctk.CTkLabel(row, text=format_size(mem), font=_font(12, True), text_color=COLORS["accent"], width=80,
                         anchor="e").grid(row=0, column=2)
            r += 1

        if starts:
            r = self._section(lst, r, f"Tự chạy cùng Windows ({len(starts)})")
            ctk.CTkLabel(lst, text=",  ".join(sorted({n for n, _ in starts}, key=str.lower)), font=_font(11),
                         text_color=COLORS["fg_muted"], wraplength=680, justify="left", anchor="w").grid(
                row=r, column=0, sticky="w", padx=10, pady=(0, 10))

    # ================== DUNG LƯỢNG ==================
    def _build_disk(self):
        page = self.pages["Dung lượng"]
        top = ctk.CTkFrame(page, fg_color="transparent")
        top.grid(row=0, column=0, sticky="ew", pady=(0, 6))
        drives = az.drives()
        self.drive_pick = ctk.CTkSegmentedButton(
            top, values=drives, font=_font(11, True), height=28, fg_color=COLORS["surface"],
            selected_color=COLORS["field_hi"], selected_hover_color=COLORS["line_hover"],
            unselected_color=COLORS["surface"], unselected_hover_color=COLORS["field_hi"], text_color=COLORS["fg"])
        self.drive_pick.set(az.system_drive() if az.system_drive() in drives else drives[0])
        self.drive_pick.pack(side="left")
        self.scan_btn = _btn(top, "Quét sâu", self._start_disk_scan, primary=True, width=90)
        self.scan_btn.pack(side="left", padx=6)
        _btn(top, "Gợi ý dọn", self._render_suggestions, width=90).pack(side="left")
        _btn(top, "Cây thư mục", lambda: self.tree and self._render_dir(self.tree.root), width=96).pack(side="left", padx=6)
        _btn(top, "File lớn nhất", self._render_big_files, width=100).pack(side="left")

        nav = ctk.CTkFrame(page, fg_color="transparent")
        nav.grid(row=2, column=0, sticky="ew", pady=(6, 0))
        nav.grid_columnconfigure(1, weight=1)
        _btn(nav, "← Lên", self._go_up, width=64).grid(row=0, column=0)
        self.path_lbl = ctk.CTkLabel(nav, text="Chọn ổ rồi bấm Quét sâu (1–5 phút).", font=_font(11),
                                     text_color=COLORS["fg_muted"], anchor="w")
        self.path_lbl.grid(row=0, column=1, sticky="ew", padx=8)
        _btn(nav, "Mở thư mục", lambda: self.cur and _open_path(self.cur), width=96).grid(row=0, column=2)

        bar = ctk.CTkFrame(page, fg_color=COLORS["surface"], corner_radius=6, border_width=1, border_color=COLORS["line"])
        bar.grid(row=3, column=0, sticky="ew", pady=(6, 0))
        bar.grid_columnconfigure(0, weight=1)
        self.sel_lbl = ctk.CTkLabel(bar, text="", font=_font(12, True), text_color=COLORS["fg"], anchor="w")
        self.sel_lbl.grid(row=0, column=0, sticky="ew", padx=12, pady=8)
        _btn(bar, "Bỏ chọn", self._clear_selection, width=80).grid(row=0, column=1, padx=6)
        self.del_btn = _btn(bar, "Xoá đã chọn", self._confirm_delete, danger=True, width=130)
        self.del_btn.grid(row=0, column=2, padx=(0, 8))

        self.disk_list = self._list(page)
        self.selected: Dict[str, int] = {}
        self.row_vars: Dict[str, ctk.BooleanVar] = {}
        self.sugg: List[az.Suggestion] = []
        self.view = lambda: None
        self._update_sel()

    def _start_disk_scan(self):
        if self.scanning:
            self.cancel_scan = True
            return
        root = self.drive_pick.get()
        self.scanning, self.cancel_scan = True, False
        self.scan_btn.configure(text="Dừng")
        self._clear(self.disk_list)
        t0 = time.time()

        def progress(path, n):
            self._ui(lambda: self.status.configure(text=f"Đang quét {n:,} tệp · {int(time.time() - t0)}s · {path[:90]}"))

        def work():
            tree = az.scan_disk(root, progress, lambda: self.cancel_scan)
            sugg = az.suggestions(tree)
            self._ui(lambda: self._disk_done(tree, sugg, time.time() - t0))
        threading.Thread(target=work, daemon=True).start()

    def _disk_done(self, tree: az.DiskTree, sugg: List[az.Suggestion], secs: float):
        self.scanning = False
        self.scan_btn.configure(text="Quét sâu")
        self.tree, self.sugg = tree, sugg
        self.selected = {sg.path: sg.size for sg in sugg if sg.deletable and sg.rule.default}
        word = "Đã dừng" if self.cancel_scan else "Xong"
        self.status.configure(text=f"{word} trong {secs:.0f}s · đọc được {format_size(tree.scanned)} / đã dùng {format_size(tree.used)}")
        self._render_suggestions()
        self._update_sel()

    # ---- chọn & xoá ----
    def _update_sel(self):
        eff = az.top_level(list(self.selected))
        size = sum(self.selected[p] for p in eff)
        self.sel_lbl.configure(text=f"Đã chọn {len(eff)} mục · {format_size(size)}" if eff else "Tích vào mục muốn xoá")
        self.del_btn.configure(state="normal" if eff else "disabled",
                               text=f"Xoá {format_size(size)}" if eff else "Xoá đã chọn")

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
        eff = az.top_level(list(self.selected))
        if not eff:
            return
        size = sum(self.selected[p] for p in eff)
        lines = "\n".join("• " + _short(p, 64) for p in eff[:8])
        if len(eff) > 8:
            lines += f"\n… và {len(eff) - 8} mục khác"
        ConfirmDialog(self, f"Xoá vĩnh viễn {format_size(size)}?",
                      f"{len(eff)} mục, KHÔNG vào Thùng rác, không khôi phục được:\n{lines}",
                      "Xoá vĩnh viễn", lambda: self._delete(eff), require="xoa")

    def _delete(self, paths: List[str]):
        self.del_btn.configure(state="disabled")
        self.scan_btn.configure(state="disabled")

        def progress(i, p):
            self._ui(lambda: self.status.configure(text=f"Đang xoá {i + 1}/{len(paths)}: {_short(p, 80)}"))

        def work():
            done, failed = az.delete_paths(paths, progress)
            self._ui(lambda: self._delete_done(done, failed))
        threading.Thread(target=work, daemon=True).start()

    def _delete_done(self, done: List[str], failed: List[str]):
        self.scan_btn.configure(state="normal")
        freed = sum(self.selected.get(p, 0) for p in done)
        for p in done:
            az.forget(self.tree, p)
        self.selected = {p: s for p, s in self.selected.items()
                         if not any(p == d or p.startswith(d + os.sep) for d in done) and p not in failed}
        self.sugg = az.suggestions(self.tree)
        msg = f"Đã xoá {len(done)} mục, giải phóng {format_size(freed)}."
        if failed:
            msg += f" Còn sót {len(failed)} mục (đang mở/bị khoá): {_short(failed[0], 50)}"
        self.status.configure(text=msg)
        self.view()
        self._update_sel()

    # ---- hiển thị ----
    def _row(self, r, name, size, total, note="", on_click=None, action=None, path=None, deletable=False):
        bg = "#161616" if r % 2 == 0 else "#1b1b1b"
        row = ctk.CTkFrame(self.disk_list, fg_color=bg, corner_radius=4, height=34)
        row.grid(row=r, column=0, sticky="ew", padx=2, pady=1)
        row.grid_columnconfigure(2, weight=1)
        if deletable and path:
            var = ctk.BooleanVar(value=path in self.selected)
            self.row_vars[path] = var
            ctk.CTkCheckBox(row, text="", variable=var, width=20, checkbox_width=16, checkbox_height=16,
                            corner_radius=8, border_width=2, border_color="#525252", fg_color=COLORS["accent"],
                            hover_color=COLORS["accent_hover"], checkmark_color=COLORS["on_accent"],
                            command=lambda: (self._set(path, size, var.get()), self._update_sel())).grid(
                row=0, column=0, rowspan=2, padx=(10, 0))
        else:
            ctk.CTkFrame(row, width=30, height=1, fg_color="transparent").grid(row=0, column=0, rowspan=2)
        bar = ctk.CTkProgressBar(row, width=60, height=6, corner_radius=3, fg_color="#232323",
                                 progress_color=COLORS["accent"])
        bar.set(size / total if total else 0)
        bar.grid(row=0, column=1, rowspan=2, padx=8, pady=8)
        lbl = ctk.CTkLabel(row, text=_short(name), font=_font(12), anchor="w", height=18,
                           text_color=COLORS["fg"] if on_click or deletable else COLORS["fg_muted"])
        lbl.grid(row=0, column=2, sticky="ew", pady=(4, 0) if note else 4)
        clickable = [row, lbl, bar]
        if note:
            n = ctk.CTkLabel(row, text=note if deletable or not path else "Chỉ gợi ý: " + note, font=_font(11),
                             anchor="w", height=16, text_color="#fbbf24" if deletable else COLORS["fg_dim"])
            n.grid(row=1, column=2, sticky="ew", pady=(0, 4))
            clickable.append(n)
        ctk.CTkLabel(row, text=format_size(size), font=_font(12, True), text_color=COLORS["accent"], width=80,
                     anchor="e").grid(row=0, column=3, rowspan=2, padx=(4, 8))
        if action:
            _btn(row, action[0], action[1], width=56).grid(row=0, column=4, rowspan=2, padx=(0, 6))
        if on_click:
            for w in clickable:
                w.bind("<Button-1>", lambda _e: on_click())
                w.configure(cursor="hand2")

    def _begin_view(self, view, label: str):
        self.view = view
        self.row_vars = {}
        self._clear(self.disk_list)
        self.path_lbl.configure(text=label)

    def _group_header(self, r: int, group: str, total: int, items: List[az.Suggestion]):
        row = ctk.CTkFrame(self.disk_list, fg_color="transparent")
        row.grid(row=r, column=0, sticky="ew", padx=2, pady=(10 if r else 2, 2))
        dele = [sg for sg in items if sg.deletable]
        text = f"{group}  ·  {format_size(total)}"
        if not dele:
            ctk.CTkLabel(row, text=text, font=_font(12, True), text_color=COLORS["fg_muted"]).pack(side="left", padx=10)
            return
        var = ctk.BooleanVar(value=all(sg.path in self.selected for sg in dele))

        def toggle():
            for sg in dele:
                self._set(sg.path, sg.size, var.get())
            self._update_sel()
        ctk.CTkCheckBox(row, text=text, variable=var, font=_font(12, True), text_color=COLORS["fg"],
                        checkbox_width=16, checkbox_height=16, corner_radius=8, border_width=2,
                        border_color="#525252", fg_color=COLORS["accent"], hover_color=COLORS["accent_hover"],
                        checkmark_color=COLORS["on_accent"], command=toggle).pack(side="left", padx=10)

    def _render_suggestions(self):
        if not self.tree:
            self.status.configure(text="Quét sâu trước đã.")
            return
        can = sum(sg.size for sg in self.sugg if sg.deletable)
        self.cur = self.tree.root
        self._begin_view(self._render_suggestions, f"Gợi ý trên {self.tree.root}: xoá được tới {format_size(can)}")
        groups: Dict[str, List[az.Suggestion]] = {}
        for sg in self.sugg:
            groups.setdefault(sg.rule.group, []).append(sg)
        if not self.sugg:
            ctk.CTkLabel(self.disk_list, text="Không còn gì để gợi ý.", font=_font(12),
                         text_color=COLORS["fg_muted"]).grid(row=0, column=0, sticky="w", padx=10, pady=10)
        r = 0
        for g in az.GROUP_ORDER:
            items = groups.get(g, [])[:GROUP_ROWS]
            if not items:
                continue
            self._group_header(r, g, sum(sg.size for sg in groups[g]), items)
            r += 1
            for sg in items:
                self._row(r, sg.path, sg.size, items[0].size, sg.rule.text, path=sg.path, deletable=sg.deletable,
                          on_click=(lambda p=sg.path: self._render_dir(p)) if sg.path in self.tree.kids else None,
                          action=("Mở", lambda p=sg.path, f=sg.is_file: _open_path(p, select=f)))
                r += 1

    def _go_up(self):
        if not self.tree or not self.cur or self.cur == self.tree.root:
            return
        parent = os.path.dirname(self.cur.rstrip("\\/")) or self.tree.root
        if parent not in self.tree.sizes:
            parent = self.tree.root
        self._render_dir(parent)

    def _render_dir(self, path: str):
        t = self.tree
        if path not in t.sizes:
            path = t.root
        self.cur = path
        total = t.sizes.get(path, 0)
        self._begin_view(lambda: self._render_dir(path), f"{path}   ({format_size(total)})")
        r = 0
        for kid in t.kids.get(path, [])[:MAX_ROWS]:
            name = os.path.basename(kid.rstrip("\\/")) or kid
            has_kids = kid in t.kids
            self._row(r, ("▸ " if has_kids else "   ") + name, t.sizes[kid], total, az.hint(kid),
                      on_click=(lambda k=kid: self._render_dir(k)) if has_kids else None,
                      action=("Mở", lambda k=kid: _open_path(k)), path=kid, deletable=az.can_delete(kid))
            r += 1
        own = t.files_here.get(path, 0)
        if own >= 1024 ** 2:
            self._row(r, "   (tệp nằm trực tiếp trong thư mục này)", own, total)
            r += 1
        if path == t.root and os.path.ismount(t.root) and t.used - t.scanned > 1024 ** 3:
            self._row(r, "   Không đọc được (System Volume Information, quyền admin...)", t.used - t.scanned, t.used)

    def _render_big_files(self):
        if not self.tree:
            self.status.configure(text="Quét sâu trước đã.")
            return
        self.cur = self.tree.root
        self._begin_view(self._render_big_files, f"File lớn nhất trên {self.tree.root}")
        files = self.tree.big_files[:MAX_ROWS]
        top = files[0][0] if files else 0
        sizes = Counter(s for s, _, _ in files)
        for r, (size, path, mtime) in enumerate(files):
            note = az.hint(path) or "sửa " + time.strftime("%d/%m/%Y", time.localtime(mtime))
            if sizes[size] > 1:
                note = "Có thể trùng (cùng dung lượng)  ·  " + note
            self._row(r, path, size, top, note, action=("Mở", lambda p=path: _open_path(p, select=True)),
                      path=path, deletable=az.can_delete(path))

    # ================== ỨNG DỤNG ==================
    def _build_apps(self):
        page = self.pages["Ứng dụng"]
        ctk.CTkLabel(page, text="App > 60 ngày không mở, lớn trước. \"Chưa thấy mở\" có thể là plugin hoặc công cụ dòng lệnh vẫn dùng gián tiếp.",
                     font=_font(11), text_color=COLORS["fg_muted"], anchor="w", wraplength=740, justify="left").grid(
            row=0, column=0, sticky="ew", pady=(0, 6))
        self.app_list = self._list(page)

    def _load_apps(self):
        ctk.CTkLabel(self.app_list, text="Đang đọc danh sách app...", font=_font(12),
                     text_color=COLORS["fg_muted"]).grid(row=0, column=0, sticky="w", padx=10, pady=10)

        def work():
            apps = az.unused_apps(az.installed_apps())
            self._ui(lambda: self._render_apps(apps))
        threading.Thread(target=work, daemon=True).start()

    def _render_apps(self, apps: List[az.InstalledApp]):
        self._clear(self.app_list)
        if not apps:
            msg = "Không thấy app nào lâu không dùng." if sys.platform == "win32" else "Mục này chỉ hỗ trợ Windows."
            ctk.CTkLabel(self.app_list, text=msg, font=_font(12), text_color=COLORS["fg_muted"]).grid(
                row=0, column=0, sticky="w", padx=10, pady=10)
            return
        total = sum(a.size for a in apps)
        self.status.configure(text=f"{len(apps)} app lâu không dùng · {format_size(total)}")
        for r, a in enumerate(apps[:MAX_ROWS]):
            bg = "#161616" if r % 2 == 0 else "#1b1b1b"
            row = ctk.CTkFrame(self.app_list, fg_color=bg, corner_radius=4)
            row.grid(row=r, column=0, sticky="ew", padx=2, pady=1)
            row.grid_columnconfigure(0, weight=1)
            ctk.CTkLabel(row, text=a.name, font=_font(12, True), text_color=COLORS["fg"], anchor="w").grid(
                row=0, column=0, sticky="w", padx=10, pady=(4, 0))
            ctk.CTkLabel(row, text=_days_ago(a.last_used), font=_font(11), text_color=COLORS["fg_muted"], anchor="w").grid(
                row=1, column=0, sticky="w", padx=10, pady=(0, 4))
            ctk.CTkLabel(row, text=format_size(a.size) if a.size else "—", font=_font(12, True),
                         text_color=COLORS["accent"], width=80, anchor="e").grid(row=0, column=1, rowspan=2, padx=6)
            _btn(row, "Gỡ", lambda app=a: self._confirm_uninstall(app), width=56).grid(row=0, column=2, rowspan=2, padx=(0, 8))

    def _confirm_uninstall(self, app: az.InstalledApp):
        ConfirmDialog(self, f"Gỡ {app.name}?",
                      "Kleaner sẽ mở trình gỡ cài đặt của chính app này. Làm theo hướng dẫn trong đó.",
                      "Gỡ cài đặt", lambda: self._uninstall(app))

    def _uninstall(self, app: az.InstalledApp):
        cmd = app.uninstall.strip()
        if cmd.startswith('"'):
            exe, _, args = cmd[1:].partition('"')
        else:
            i = cmd.lower().find(".exe")
            exe, args = (cmd[:i + 4], cmd[i + 4:]) if i > 0 else (cmd, "")
        try:
            os.startfile(exe, "open", args.strip())
            self.status.configure(text=f"Đã mở trình gỡ {app.name}.")
        except OSError as e:
            self.status.configure(text=f"Không mở được trình gỡ: {e}")
