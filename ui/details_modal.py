"""
Details Modal for Kleaner — Compact KICK Studio Edition
"""

import customtkinter as ctk
from typing import List
from core.rules import CleanItem
from core.cleaner import format_size
from .theme import COLORS


class DetailsModal(ctk.CTkToplevel):
    def __init__(self, parent, category_name: str, items: List[CleanItem]):
        super().__init__(parent)
        self.title(category_name)
        self.geometry("680x460")
        self.minsize(560, 360)
        self.configure(fg_color=COLORS["bg"])

        self.transient(parent)
        self.grab_set()

        self.all_items = sorted(items, key=lambda x: x.size, reverse=True)
        self.filtered_items = self.all_items

        self.grid_columnconfigure(0, weight=1)
        self.grid_rowconfigure(1, weight=1)

        # Top Search Bar
        search_frame = ctk.CTkFrame(self, fg_color="transparent")
        search_frame.grid(row=0, column=0, padx=14, pady=(12, 8), sticky="ew")
        search_frame.grid_columnconfigure(0, weight=1)

        self.search_entry = ctk.CTkEntry(
            search_frame,
            placeholder_text="Tìm kiếm...",
            height=32,
            corner_radius=5,
            fg_color=COLORS["surface"],
            border_color=COLORS["line"],
            border_width=1,
            text_color=COLORS["fg"],
            placeholder_text_color=COLORS["fg_dim"],
            font=ctk.CTkFont(family="Segoe UI", size=12)
        )
        self.search_entry.grid(row=0, column=0, sticky="ew", padx=(0, 6))
        self.search_entry.bind("<KeyRelease>", self._on_search)

        clear_btn = ctk.CTkButton(
            search_frame,
            text="Xóa lọc",
            width=68,
            height=32,
            corner_radius=5,
            fg_color=COLORS["surface"],
            hover_color=COLORS["field_hi"],
            border_width=1,
            border_color=COLORS["line"],
            text_color=COLORS["fg_muted"],
            font=ctk.CTkFont(family="Segoe UI", size=11),
            command=self._clear_search
        )
        clear_btn.grid(row=0, column=1)

        # Scrollable List
        self.scroll_frame = ctk.CTkScrollableFrame(
            self,
            fg_color=COLORS["surface"],
            corner_radius=6,
            border_width=1,
            border_color=COLORS["line"],
            scrollbar_button_color="#2b2b2b",
            scrollbar_button_hover_color="#3f3f46"
        )
        self.scroll_frame.grid(row=1, column=0, padx=14, pady=0, sticky="nsew")
        self.scroll_frame.grid_columnconfigure(0, weight=1)

        # Footer
        footer_frame = ctk.CTkFrame(self, fg_color="transparent")
        footer_frame.grid(row=2, column=0, padx=14, pady=10, sticky="ew")
        footer_frame.grid_columnconfigure(0, weight=1)

        self.count_label = ctk.CTkLabel(
            footer_frame,
            text="",
            font=ctk.CTkFont(family="Segoe UI", size=11),
            text_color=COLORS["fg_muted"]
        )
        self.count_label.grid(row=0, column=0, sticky="w")

        close_btn = ctk.CTkButton(
            footer_frame,
            text="Đóng",
            width=84,
            height=30,
            corner_radius=5,
            fg_color=COLORS["accent"],
            hover_color=COLORS["accent_hover"],
            text_color=COLORS["on_accent"],
            font=ctk.CTkFont(family="Segoe UI", size=12, weight="bold"),
            command=self.destroy
        )
        close_btn.grid(row=0, column=1, sticky="e")

        self._populate_list()

    def _on_search(self, _event=None):
        query = self.search_entry.get().strip().lower()
        if not query:
            self.filtered_items = self.all_items
        else:
            self.filtered_items = [
                item for item in self.all_items
                if query in item.path.lower() or query in item.display_name.lower()
            ]
        self._populate_list()

    def _clear_search(self):
        self.search_entry.delete(0, "end")
        self.filtered_items = self.all_items
        self._populate_list()

    def _populate_list(self):
        for widget in self.scroll_frame.winfo_children():
            widget.destroy()

        display_limit = 200
        shown_items = self.filtered_items[:display_limit]

        for idx, item in enumerate(shown_items):
            bg = "#161616" if idx % 2 == 0 else "#1b1b1b"
            row_frame = ctk.CTkFrame(self.scroll_frame, fg_color=bg, corner_radius=4)
            row_frame.grid(row=idx, column=0, sticky="ew", padx=2, pady=1)
            row_frame.grid_columnconfigure(0, weight=1)

            title_txt = item.display_name if item.display_name and item.display_name != item.path else item.path

            name_lbl = ctk.CTkLabel(
                row_frame,
                text=title_txt,
                font=ctk.CTkFont(family="Segoe UI", size=11),
                anchor="w",
                text_color=COLORS["fg"]
            )
            name_lbl.grid(row=0, column=0, sticky="w", padx=8, pady=4)

            size_lbl = ctk.CTkLabel(
                row_frame,
                text=format_size(item.size),
                font=ctk.CTkFont(family="Segoe UI", size=11, weight="bold"),
                text_color=COLORS["accent"]
            )
            size_lbl.grid(row=0, column=1, sticky="e", padx=8, pady=4)

        self.count_label.configure(
            text=f"{min(len(self.filtered_items), display_limit):,} / {len(self.filtered_items):,} mục"
        )
