"""
Category Card Item Widget — Compact Single-Row KICK Studio Edition
Mỗi mục chỉ 1 dòng gọn gàng: Checkbox + Tên danh mục | Dung lượng + Nút Chi tiết.
"""

import customtkinter as ctk
from typing import Callable
from core.cleaner import CategoryScanResult
from .details_modal import DetailsModal
from .theme import COLORS


class CategoryItemWidget(ctk.CTkFrame):
    def __init__(
        self,
        parent,
        result: CategoryScanResult,
        on_toggle: Callable[[CategoryScanResult, bool], None]
    ):
        super().__init__(
            parent,
            fg_color=COLORS["surface"],
            corner_radius=6,
            border_width=1,
            border_color=COLORS["line"],
            height=38
        )
        self.result = result
        self.on_toggle = on_toggle

        self.grid_columnconfigure(0, weight=1)

        self.check_var = ctk.BooleanVar(value=result.selected)

        # Left: Checkbox + Name on a single row
        self.checkbox = ctk.CTkCheckBox(
            self,
            text=result.rule.name,
            variable=self.check_var,
            font=ctk.CTkFont(family="Segoe UI", size=12, weight="bold"),
            text_color=COLORS["fg"],
            fg_color=COLORS["accent"],
            hover_color=COLORS["accent_hover"],
            checkmark_color=COLORS["on_accent"],
            border_color="#525252",
            border_width=2,
            checkbox_width=16,
            checkbox_height=16,
            corner_radius=4,
            command=self._on_check_changed
        )
        self.checkbox.grid(row=0, column=0, sticky="w", padx=(12, 8), pady=7)

        # Right: Size + Details button
        right_frame = ctk.CTkFrame(self, fg_color="transparent")
        right_frame.grid(row=0, column=1, padx=(0, 10), pady=5, sticky="e")

        self.size_badge = ctk.CTkLabel(
            right_frame,
            text=self._get_size_text(),
            font=ctk.CTkFont(family="Segoe UI", size=12, weight="bold"),
            text_color=COLORS["accent"] if self.result.total_size > 0 else COLORS["fg_dim"]
        )
        self.size_badge.pack(side="left", padx=(0, 10))

        self.details_btn = ctk.CTkButton(
            right_frame,
            text="Chi tiết",
            width=60,
            height=24,
            corner_radius=5,
            font=ctk.CTkFont(family="Segoe UI", size=11, weight="bold"),
            fg_color=COLORS["surface"],
            hover_color=COLORS["field_hi"],
            border_width=1,
            border_color=COLORS["line"],
            text_color=COLORS["fg"],
            text_color_disabled="#3d3d3d",
            command=self._open_details
        )
        self.details_btn.pack(side="left")

        for w in (self, right_frame, self.size_badge):
            w.bind("<Enter>", self._on_enter)
            w.bind("<Leave>", self._on_leave)

        self._update_button_state()
        self._update_border_visual()

    def _on_enter(self, _event=None):
        self.configure(border_color=COLORS["accent"])

    def _on_leave(self, _event=None):
        self._update_border_visual()

    def _update_border_visual(self):
        if self.result.selected and self.result.total_size > 0:
            self.configure(border_color="#383366")
        else:
            self.configure(border_color=COLORS["line"])

    def _get_size_text(self) -> str:
        if self.result.total_size == 0 and self.result.file_count == 0:
            return "0 B"
        return f"{self.result.formatted_size} ({self.result.file_count:,})"

    def _update_button_state(self):
        if self.result.file_count == 0 or len(self.result.items) == 0:
            self.details_btn.configure(state="disabled", border_color="#202020")
        else:
            self.details_btn.configure(state="normal", border_color=COLORS["line"])

    def _on_check_changed(self):
        val = self.check_var.get()
        self.result.selected = val
        self._update_border_visual()
        if self.on_toggle:
            self.on_toggle(self.result, val)

    def set_checked(self, checked: bool):
        self.check_var.set(checked)
        self.result.selected = checked
        self._update_border_visual()

    def update_data(self, result: CategoryScanResult):
        self.result = result
        self.check_var.set(result.selected)
        self.size_badge.configure(
            text=self._get_size_text(),
            text_color=COLORS["accent"] if self.result.total_size > 0 else COLORS["fg_dim"]
        )
        self._update_button_state()
        self._update_border_visual()

    def _open_details(self):
        if self.result.items:
            DetailsModal(self.winfo_toplevel(), self.result.rule.name, self.result.items)
