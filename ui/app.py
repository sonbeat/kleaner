"""Cửa sổ chính Kleaner: thanh bên Dọn nhanh · Dọn chuyên sâu · Cây thư mục · Ứng dụng · Tình trạng."""

import os
import sys
import customtkinter as ctk
from typing import Dict

from .apps_panel import AppsPanel
from .disk_panel import DiskPanel
from .health_panel import HealthPanel
from .quick_clean import QuickCleanPage
from .theme import COLORS
from .widgets import font, resource_path

MODES = ["Dọn nhanh", "Dọn chuyên sâu", "Cây thư mục", "Ứng dụng", "Tình trạng"]
PAGES = {"Dọn nhanh": QuickCleanPage, "Dọn chuyên sâu": DiskPanel, "Ứng dụng": AppsPanel, "Tình trạng": HealthPanel}
START = {"--fast": "Dọn chuyên sâu", "--health": "Tình trạng"}


class KleanerApp(ctk.CTk):
    def __init__(self):
        super().__init__()
        self.title("Kleaner")
        self.geometry("960x680")
        self.minsize(820, 540)
        ctk.set_appearance_mode("Dark")
        self.configure(fg_color=COLORS["bg"])
        self._load_branding()
        self.grid_columnconfigure(2, weight=1)
        self.grid_rowconfigure(0, weight=1)
        self.pages: Dict[str, ctk.CTkFrame] = {}
        self._build_sidebar()
        self.show_mode(next((m for a, m in START.items() if a in sys.argv), "Dọn nhanh"))

    def _load_branding(self):
        try:
            icon_file = resource_path("icon.ico")
            if os.path.exists(icon_file):
                self.iconbitmap(icon_file, default=icon_file)
                ctk.CTkToplevel._windows_set_titlebar_icon = lambda _self: None  # cửa sổ con dùng icon mặc định ở trên
        except Exception:
            pass

    def _build_sidebar(self):
        side = ctk.CTkFrame(self, fg_color=COLORS["surface"], corner_radius=0, width=170)
        side.grid(row=0, column=0, sticky="ns")
        side.grid_propagate(False)
        ctk.CTkFrame(self, fg_color=COLORS["line"], width=1, corner_radius=0).grid(row=0, column=1, sticky="ns")
        self.nav_btns: Dict[str, ctk.CTkButton] = {}
        for i, name in enumerate(MODES):
            b = ctk.CTkButton(side, text=name, anchor="w", height=36, corner_radius=6, width=146, font=font(12, True),
                              hover_color=COLORS["field_hi"], command=lambda n=name: self.show_mode(n))
            b.grid(row=i, column=0, padx=12, pady=(12 if i == 0 else 2, 2))
            self.nav_btns[name] = b

    def page(self, name: str) -> ctk.CTkFrame:
        key = "Dọn chuyên sâu" if name == "Cây thư mục" else name
        if key not in self.pages:
            self.pages[key] = PAGES[key](self)
        return self.pages[key]

    def show_mode(self, name: str):
        for n, b in self.nav_btns.items():
            on = n == name
            b.configure(fg_color=COLORS["field_hi"] if on else "transparent",
                        text_color=COLORS["accent"] if on else COLORS["fg_muted"])
        page = self.page(name)
        if isinstance(page, DiskPanel):
            page.set_mode("tree" if name == "Cây thư mục" else "deep")
        for p in self.pages.values():
            if p is not page:
                p.grid_remove()
        page.grid(row=0, column=2, sticky="nsew")
