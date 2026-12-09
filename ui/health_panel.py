"""Tình trạng: sức khoẻ từng ổ cứng (SMART) và dung lượng trống từng ổ."""

import sys
import threading
import customtkinter as ctk
from typing import List, Tuple

from core import health
from core.common import format_size, is_admin, relaunch_as_admin
from .theme import COLORS
from .widgets import btn, clear, font

LEVEL = {"ok": ("Tốt", COLORS["success"]), "warn": ("Cảnh báo", "#fbbf24"), "bad": ("Nên thay ổ", COLORS["danger"]),
         "unknown": ("Không rõ", COLORS["fg_dim"])}
LOW_FREE = 0.10


class HealthPanel(ctk.CTkFrame):
    def __init__(self, parent):
        super().__init__(parent, fg_color=COLORS["bg"], corner_radius=0)
        self.grid_columnconfigure(0, weight=1)
        self.grid_rowconfigure(0, weight=1)
        self.body = ctk.CTkScrollableFrame(self, fg_color="transparent", scrollbar_button_color="#2b2b2b",
                                           scrollbar_button_hover_color="#3f3f46")
        self.body.grid(row=0, column=0, sticky="nsew", padx=8, pady=8)
        self.body.grid_columnconfigure(0, weight=1)
        self.load()

    def load(self):
        clear(self.body)
        ctk.CTkLabel(self.body, text="Đang đọc tình trạng ổ cứng...", font=font(12),
                     text_color=COLORS["fg_muted"]).grid(row=0, column=0, sticky="w", padx=6, pady=6)

        def work():
            d, v = health.disks(), health.volumes()
            try:
                self.after(0, lambda: self._render(d, v))
            except Exception:
                pass
        threading.Thread(target=work, daemon=True).start()

    def _section(self, r: int, text: str, action=None):
        row = ctk.CTkFrame(self.body, fg_color="transparent")
        row.grid(row=r, column=0, sticky="ew", padx=6, pady=(12 if r else 4, 4))
        ctk.CTkLabel(row, text=text, font=font(13, True), text_color=COLORS["fg"]).pack(side="left")
        if action:
            btn(row, action[0], action[1], width=80).pack(side="right")

    def _render(self, disks: List[health.Disk], vols: List[Tuple[str, int, int]]):
        clear(self.body)
        self._section(0, "Ổ cứng", ("Làm mới", self.load))
        r = 1
        if not disks:
            ctk.CTkLabel(self.body, text="Không đọc được thông tin ổ cứng.", font=font(12),
                         text_color=COLORS["fg_muted"]).grid(row=r, column=0, sticky="w", padx=6)
            r += 1
        for d in disks:
            self._disk_card(r, d)
            r += 1
        self._section(r, "Dung lượng")
        for i, (root, total, free) in enumerate(vols):
            self._volume(r + 1 + i, root, total, free)

    def _card(self, r: int) -> ctk.CTkFrame:
        card = ctk.CTkFrame(self.body, fg_color=COLORS["surface"], corner_radius=6, border_width=1,
                            border_color=COLORS["line"])
        card.grid(row=r, column=0, sticky="ew", padx=6, pady=3)
        card.grid_columnconfigure(0, weight=1)
        return card

    def _disk_card(self, r: int, d: health.Disk):
        level, issues = d.verdict()
        text, color = LEVEL[level]
        card = self._card(r)
        ctk.CTkLabel(card, text=d.name, font=font(13, True), text_color=COLORS["fg"], anchor="w").grid(
            row=0, column=0, sticky="w", padx=12, pady=(10, 0))
        badge = f"{text} {d.health_pct}%" if d.health_pct is not None else text
        ctk.CTkLabel(card, text=badge, font=font(12, True), fg_color=color, text_color="#000000", corner_radius=4,
                     padx=10).grid(row=0, column=1, padx=12, pady=(10, 0))
        kind = f"{d.media if d.media not in ('', 'Unspecified') else 'Không rõ loại'} · {d.bus} · {format_size(d.size)}"
        ctk.CTkLabel(card, text=kind, font=font(11), text_color=COLORS["fg_muted"], anchor="w").grid(
            row=1, column=0, sticky="w", padx=12)
        if d.has_smart:
            parts = []
            if d.temp is not None:
                parts.append(f"Nhiệt độ {d.temp}°C" + (f" (cao nhất {d.temp_max}°C)" if d.temp_max else ""))
            if d.health_pct is not None:
                parts.append(f"Sức khoẻ {d.health_pct}% (đã dùng {d.wear}% tuổi thọ)")
            if d.hours is not None:
                parts.append(f"{d.hours:,} giờ chạy".replace(",", "."))
            parts.append(f"{(d.read_err or 0) + (d.write_err or 0)} lỗi đọc/ghi")
            ctk.CTkLabel(card, text="  ·  ".join(parts), font=font(12), text_color=COLORS["fg"], anchor="w").grid(
                row=2, column=0, columnspan=2, sticky="w", padx=12, pady=(4, 0))
        elif sys.platform != "win32":
            ctk.CTkLabel(card, text="macOS chỉ cho biết ổ còn tốt hay đang hỏng (SMART Verified/Failing).", font=font(11),
                         text_color=COLORS["fg_dim"], anchor="w").grid(row=2, column=0, sticky="w", padx=12, pady=(4, 0))
        elif is_admin():
            ctk.CTkLabel(card, text="Ổ này không cung cấp % sức khoẻ, nhiệt độ.", font=font(11),
                         text_color=COLORS["fg_dim"], anchor="w").grid(row=2, column=0, sticky="w", padx=12, pady=(4, 0))
        else:
            ctk.CTkLabel(card, text="% sức khoẻ, nhiệt độ, lỗi đọc/ghi cần quyền admin.", font=font(11),
                         text_color=COLORS["fg_dim"], anchor="w").grid(row=2, column=0, sticky="w", padx=12, pady=(4, 0))
            btn(card, "Cấp quyền admin", self._elevate, width=120).grid(row=2, column=1, padx=12, pady=(4, 0))
        if issues:
            ctk.CTkLabel(card, text="⚠  " + "; ".join(issues), font=font(11, True), text_color=color, anchor="w").grid(
                row=3, column=0, columnspan=2, sticky="w", padx=12, pady=(4, 0))
        ctk.CTkFrame(card, height=8, fg_color="transparent").grid(row=4, column=0)

    def _volume(self, r: int, root: str, total: int, free: int):
        low = free < total * LOW_FREE
        card = self._card(r)
        card.grid_columnconfigure(1, weight=1)
        card.grid_columnconfigure(0, weight=0)
        ctk.CTkLabel(card, text=root, font=font(12, True), text_color=COLORS["fg"], width=40, anchor="w").grid(
            row=0, column=0, padx=(12, 6), pady=10)
        bar = ctk.CTkProgressBar(card, height=8, corner_radius=4, fg_color="#232323",
                                 progress_color=COLORS["danger"] if low else COLORS["accent"])
        bar.set((total - free) / total if total else 0)
        bar.grid(row=0, column=1, sticky="ew", padx=6)
        note = f"trống {format_size(free)} / {format_size(total)}" + (f"  ·  chỉ còn {free * 100 // total}%, nên dọn" if low else "")
        ctk.CTkLabel(card, text=note, font=font(11, low), text_color=COLORS["danger"] if low else COLORS["fg_muted"],
                     anchor="e").grid(row=0, column=2, padx=12)

    def _elevate(self):
        if relaunch_as_admin("--health"):
            self.winfo_toplevel().destroy()
