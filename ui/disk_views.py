"""Cách hiển thị kết quả quét: gợi ý theo nhóm, cây thư mục, file lớn nhất."""

import os
import time
import customtkinter as ctk
from collections import Counter
from typing import Dict, List

from core import disk_rules as dr
from core.common import format_size
from .theme import COLORS
from .widgets import btn, clear, font, open_path, short

MAX_ROWS = 80
GROUP_ROWS = 30


class DiskViews:
    """Mixin cho DiskPanel: cần disk_list, path_lbl, status, tree, sugg, selected, row_vars."""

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
        lbl = ctk.CTkLabel(row, text=short(name), font=font(12), anchor="w", height=18,
                           text_color=COLORS["fg"] if on_click or deletable else COLORS["fg_muted"])
        lbl.grid(row=0, column=2, sticky="ew", pady=(4, 0) if note else 4)
        clickable = [row, lbl, bar]
        if note:
            n = ctk.CTkLabel(row, text=note if deletable or not path else "Chỉ gợi ý: " + note, font=font(11),
                             anchor="w", height=16, text_color="#fbbf24" if deletable else COLORS["fg_dim"])
            n.grid(row=1, column=2, sticky="ew", pady=(0, 4))
            clickable.append(n)
        ctk.CTkLabel(row, text=format_size(size), font=font(12, True), text_color=COLORS["accent"], width=80,
                     anchor="e").grid(row=0, column=3, rowspan=2, padx=(4, 8))
        if action:
            btn(row, action[0], action[1], width=56).grid(row=0, column=4, rowspan=2, padx=(0, 6))
        if on_click:
            for w in clickable:
                w.bind("<Button-1>", lambda _e: on_click())
                w.configure(cursor="hand2")

    def _begin_view(self, view, label: str):
        self.view = view
        self.row_vars = {}
        clear(self.disk_list)
        self.path_lbl.configure(text=label)

    def _group_header(self, r: int, group: str, total: int, items: List[dr.Suggestion]):
        row = ctk.CTkFrame(self.disk_list, fg_color="transparent")
        row.grid(row=r, column=0, sticky="ew", padx=2, pady=(10 if r else 2, 2))
        dele = [sg for sg in items if sg.deletable]
        text = f"{group}  ·  {format_size(total)}"
        if not dele:
            ctk.CTkLabel(row, text=text, font=font(12, True), text_color=COLORS["fg_muted"]).pack(side="left", padx=10)
            return
        var = ctk.BooleanVar(value=all(sg.path in self.selected for sg in dele))

        def toggle():
            for sg in dele:
                self._set(sg.path, sg.size, var.get())
            self._update_sel()
        ctk.CTkCheckBox(row, text=text, variable=var, font=font(12, True), text_color=COLORS["fg"],
                        checkbox_width=16, checkbox_height=16, corner_radius=8, border_width=2,
                        border_color="#525252", fg_color=COLORS["accent"], hover_color=COLORS["accent_hover"],
                        checkmark_color=COLORS["on_accent"], command=toggle).pack(side="left", padx=10)

    def _render_suggestions(self):
        if not self.tree:
            self.status.configure(text="Quét sâu trước đã.")
            return
        can = sum(sg.size for sg in self.sugg if sg.deletable)
        self._begin_view(self._render_suggestions, f"Gợi ý trên {self.tree.root}: xoá được tới {format_size(can)}")
        groups: Dict[str, List[dr.Suggestion]] = {}
        for sg in self.sugg:
            groups.setdefault(sg.rule.group, []).append(sg)
        if not self.sugg:
            ctk.CTkLabel(self.disk_list, text="Không còn gì để gợi ý.", font=font(12),
                         text_color=COLORS["fg_muted"]).grid(row=0, column=0, sticky="w", padx=10, pady=10)
        r = 0
        for g in dr.GROUP_ORDER:
            items = groups.get(g, [])[:GROUP_ROWS]
            if not items:
                continue
            self._group_header(r, g, sum(sg.size for sg in groups[g]), items)
            r += 1
            for sg in items:
                self._row(r, sg.path, sg.size, items[0].size, sg.rule.text, path=sg.path, deletable=sg.deletable,
                          action=("Mở", lambda p=sg.path, f=sg.is_file: open_path(p, select=f)))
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
            self._row(r, ("▸ " if has_kids else "   ") + name, t.sizes[kid], total, dr.hint(kid),
                      on_click=(lambda k=kid: self._render_dir(k)) if has_kids else None,
                      action=("Mở", lambda k=kid: open_path(k)), path=kid, deletable=dr.can_delete(kid, manual=True))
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
            note = dr.hint(path) or "sửa " + time.strftime("%d/%m/%Y", time.localtime(mtime))
            if sizes[size] > 1:
                note = "Có thể trùng (cùng dung lượng)  ·  " + note
            self._row(r, path, size, top, note, action=("Mở", lambda p=path: open_path(p, select=True)),
                      path=path, deletable=dr.can_delete(path, manual=True))
