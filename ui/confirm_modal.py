"""
Confirmation Modal for Kleaner — Compact KICK Studio Edition
"""

import customtkinter as ctk
from typing import List, Callable
from core.common import format_size
from core.scanner import CategoryScanResult
from .theme import COLORS


class ConfirmModal(ctk.CTkToplevel):
    def __init__(
        self,
        parent,
        selected_categories: List[CategoryScanResult],
        on_confirmed: Callable[[], None]
    ):
        super().__init__(parent)
        self.title("Xác nhận dọn dẹp")
        self.geometry("460x340")
        self.resizable(False, False)
        self.configure(fg_color=COLORS["bg"])

        self.transient(parent)
        self.grab_set()

        self.on_confirmed = on_confirmed

        total_bytes = sum(c.total_size for c in selected_categories)
        total_files = sum(c.file_count for c in selected_categories)

        self.grid_columnconfigure(0, weight=1)
        self.grid_rowconfigure(1, weight=1)

        # Header + Summary on one row
        top_box = ctk.CTkFrame(
            self,
            fg_color=COLORS["surface"],
            corner_radius=6,
            border_width=1,
            border_color=COLORS["line"]
        )
        top_box.grid(row=0, column=0, padx=16, pady=(16, 8), sticky="ew")

        stat_row = ctk.CTkFrame(top_box, fg_color="transparent")
        stat_row.pack(fill="x", padx=14, pady=10)

        size_val = ctk.CTkLabel(
            stat_row,
            text=format_size(total_bytes),
            font=ctk.CTkFont(family="Segoe UI", size=18, weight="bold"),
            text_color=COLORS["accent"]
        )
        size_val.pack(side="left")

        count_val = ctk.CTkLabel(
            stat_row,
            text=f"({total_files:,} mục đã chọn)",
            font=ctk.CTkFont(family="Segoe UI", size=12),
            text_color=COLORS["fg_muted"]
        )
        count_val.pack(side="left", padx=(8, 0))

        # Selected Categories List
        cat_scroll = ctk.CTkScrollableFrame(
            self,
            fg_color=COLORS["surface"],
            corner_radius=6,
            border_width=1,
            border_color=COLORS["line"],
            scrollbar_button_color="#2b2b2b",
            scrollbar_button_hover_color="#3f3f46"
        )
        cat_scroll.grid(row=1, column=0, padx=16, pady=(0, 10), sticky="nsew")

        for c in selected_categories:
            row = ctk.CTkFrame(cat_scroll, fg_color="transparent")
            row.pack(fill="x", pady=2, padx=4)

            name_l = ctk.CTkLabel(
                row,
                text=c.rule.name,
                font=ctk.CTkFont(family="Segoe UI", size=12),
                text_color=COLORS["fg"],
                anchor="w"
            )
            name_l.pack(side="left")

            sz_l = ctk.CTkLabel(
                row,
                text=c.formatted_size,
                font=ctk.CTkFont(family="Segoe UI", size=12, weight="bold"),
                text_color=COLORS["accent"],
                anchor="e"
            )
            sz_l.pack(side="right")

        # Footer Buttons
        btn_frame = ctk.CTkFrame(self, fg_color="transparent")
        btn_frame.grid(row=2, column=0, padx=16, pady=(0, 16), sticky="ew")
        btn_frame.grid_columnconfigure(0, weight=1)

        cancel_btn = ctk.CTkButton(
            btn_frame,
            text="Hủy",
            width=90,
            height=32,
            corner_radius=5,
            fg_color=COLORS["surface"],
            hover_color=COLORS["field_hi"],
            border_width=1,
            border_color=COLORS["line"],
            text_color=COLORS["fg_muted"],
            font=ctk.CTkFont(family="Segoe UI", size=12, weight="bold"),
            command=self.destroy
        )
        cancel_btn.grid(row=0, column=1, padx=(0, 8))

        confirm_btn = ctk.CTkButton(
            btn_frame,
            text="Xác nhận Xóa",
            width=125,
            height=32,
            corner_radius=5,
            fg_color=COLORS["danger"],
            hover_color=COLORS["danger_hover"],
            text_color="#ffffff",
            font=ctk.CTkFont(family="Segoe UI", size=12, weight="bold"),
            command=self._confirm
        )
        confirm_btn.grid(row=0, column=2)

    def _confirm(self):
        self.destroy()
        if self.on_confirmed:
            self.on_confirmed()
