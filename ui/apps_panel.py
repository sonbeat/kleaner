"""Ứng dụng: app lâu không dùng, mở trình gỡ của chính app."""

import os
import sys
import threading
import customtkinter as ctk
from typing import List

from core import apps
from core.common import format_size
from .theme import COLORS
from .widgets import ConfirmDialog, btn, clear, days_ago, font, list_frame

APP_NOTE = "App > 60 ngày không mở, lớn trước. \"Chưa thấy mở\" có thể là plugin hoặc công cụ dòng lệnh vẫn dùng gián tiếp."
MAX_ROWS = 80
MAC = sys.platform == "darwin"


class AppsPanel(ctk.CTkFrame):
    def __init__(self, parent):
        super().__init__(parent, fg_color=COLORS["bg"], corner_radius=0)
        self.grid_columnconfigure(0, weight=1)
        self.grid_rowconfigure(0, weight=1)
        page = ctk.CTkFrame(self, fg_color="transparent")
        page.grid(row=0, column=0, sticky="nsew", padx=14, pady=(12, 14))
        page.grid_columnconfigure(0, weight=1)
        page.grid_rowconfigure(1, weight=1)
        self.info = ctk.CTkLabel(page, text=APP_NOTE, font=font(11), text_color=COLORS["fg_muted"], anchor="w",
                                 wraplength=740, justify="left")
        self.info.grid(row=0, column=0, sticky="ew", pady=(0, 6))
        self.app_list = list_frame(page)
        self._load()

    def _ui(self, fn):
        try:
            self.after(0, fn)
        except Exception:
            pass

    def _load(self):
        clear(self.app_list)
        ctk.CTkLabel(self.app_list, text="Đang đọc danh sách app...", font=font(12),
                     text_color=COLORS["fg_muted"]).grid(row=0, column=0, sticky="w", padx=10, pady=10)

        def work():
            found = apps.unused_apps(apps.installed_apps())
            self._ui(lambda: self._render_apps(found))
        threading.Thread(target=work, daemon=True).start()

    def _render_apps(self, found: List[apps.InstalledApp]):
        clear(self.app_list)
        if not found:
            msg = "Không thấy app nào lâu không dùng." if sys.platform in ("win32", "darwin") else "Mục này chưa hỗ trợ hệ điều hành này."
            ctk.CTkLabel(self.app_list, text=msg, font=font(12), text_color=COLORS["fg_muted"]).grid(
                row=0, column=0, sticky="w", padx=10, pady=10)
            return
        total = sum(a.size for a in found)
        self.info.configure(text=f"{len(found)} app lâu không dùng · {format_size(total)}. {APP_NOTE}")
        for r, a in enumerate(found[:MAX_ROWS]):
            bg = "#161616" if r % 2 == 0 else "#1b1b1b"
            row = ctk.CTkFrame(self.app_list, fg_color=bg, corner_radius=4)
            row.grid(row=r, column=0, sticky="ew", padx=2, pady=1)
            row.grid_columnconfigure(0, weight=1)
            ctk.CTkLabel(row, text=a.name, font=font(12, True), text_color=COLORS["fg"], anchor="w").grid(
                row=0, column=0, sticky="w", padx=10, pady=(4, 0))
            ctk.CTkLabel(row, text=days_ago(a.last_used), font=font(11), text_color=COLORS["fg_muted"], anchor="w").grid(
                row=1, column=0, sticky="w", padx=10, pady=(0, 4))
            ctk.CTkLabel(row, text=format_size(a.size) if a.size else "—", font=font(12, True),
                         text_color=COLORS["accent"], width=80, anchor="e").grid(row=0, column=1, rowspan=2, padx=6)
            btn(row, "Gỡ", lambda app=a: self._confirm_uninstall(app), width=56).grid(row=0, column=2, rowspan=2, padx=(0, 8))

    def _confirm_uninstall(self, app: apps.InstalledApp):
        if MAC:
            msg = f"Chuyển {os.path.basename(app.location)} vào Thùng rác. Dữ liệu của app trong ~/Library vẫn giữ."
            ConfirmDialog(self, f"Gỡ {app.name}?", msg, "Chuyển vào Thùng rác", lambda: self._uninstall(app))
            return
        ConfirmDialog(self, f"Gỡ {app.name}?",
                      "Kleaner sẽ mở trình gỡ cài đặt của chính app này. Làm theo hướng dẫn trong đó.",
                      "Gỡ cài đặt", lambda: self._uninstall(app))

    def _uninstall(self, app: apps.InstalledApp):
        if MAC:
            try:
                from send2trash import send2trash
                send2trash(app.location)
                self.info.configure(text=f"Đã chuyển {app.name} vào Thùng rác.")
                self._load()
            except Exception as e:
                self.info.configure(text=f"Không gỡ được {app.name}, thử kéo vào Thùng rác trong Finder: {e}")
            return
        cmd = app.uninstall.strip()
        if cmd.startswith('"'):
            exe, _, args = cmd[1:].partition('"')
        else:
            i = cmd.lower().find(".exe")
            exe, args = (cmd[:i + 4], cmd[i + 4:]) if i > 0 else (cmd, "")
        try:
            os.startfile(exe, "open", args.strip())
            self.info.configure(text=f"Đã mở trình gỡ {app.name}.")
        except OSError as e:
            self.info.configure(text=f"Không mở được trình gỡ: {e}")
