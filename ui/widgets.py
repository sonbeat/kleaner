"""Component dùng chung: font, nút, đường dẫn, hộp thoại xác nhận."""

import os
import sys
import time
import subprocess
import customtkinter as ctk
from typing import Optional

from .theme import COLORS

FONT = "Segoe UI"


def resource_path(filename: str) -> str:
    base = getattr(sys, "_MEIPASS", os.path.dirname(sys.executable)) if getattr(sys, "frozen", False) \
        else os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    return os.path.join(base, filename)


def font(size=12, bold=False):
    return ctk.CTkFont(family=FONT, size=size, weight="bold" if bold else "normal")


def btn(parent, text, command, primary=False, danger=False, width=80, height=28, size=11):
    if danger:
        colors = dict(fg_color=COLORS["danger"], hover_color=COLORS["danger_hover"], text_color="#ffffff")
    elif primary:
        colors = dict(fg_color=COLORS["accent"], hover_color=COLORS["accent_hover"], text_color=COLORS["on_accent"])
    else:
        colors = dict(fg_color=COLORS["surface"], hover_color=COLORS["field_hi"], text_color=COLORS["fg_muted"],
                      border_width=1, border_color=COLORS["line"])
    return ctk.CTkButton(parent, text=text, command=command, width=width, height=height, corner_radius=5,
                         font=font(size, True), text_color_disabled=COLORS["fg_dim"], **colors)


def arm(b, on: bool):
    """Nút đỏ: bật thì đỏ, tắt thì xám cho dễ nhìn."""
    b.configure(state="normal" if on else "disabled", fg_color=COLORS["danger"] if on else COLORS["field_hi"])


def list_frame(parent, row=1):
    sf = ctk.CTkScrollableFrame(parent, fg_color=COLORS["surface"], corner_radius=6, border_width=1,
                                border_color=COLORS["line"], scrollbar_button_color="#2b2b2b",
                                scrollbar_button_hover_color="#3f3f46")
    sf.grid(row=row, column=0, sticky="nsew")
    sf.grid_columnconfigure(0, weight=1)
    return sf


def clear(frame):
    for w in frame.winfo_children():
        w.destroy()


def open_path(path: str, select: bool = False):
    if sys.platform == "win32":
        if select:
            subprocess.Popen(["explorer", "/select,", os.path.normpath(path)])
        else:
            os.startfile(path)
    else:
        subprocess.Popen(["open", "-R", path] if select else ["open", path])


def short(p: str, n: int = 78) -> str:
    home = os.path.expanduser("~")
    if p.lower().startswith(home.lower()):
        p = "~" + p[len(home):]
    return p if len(p) <= n else "…" + p[-(n - 1):]


def days_ago(ts: Optional[float]) -> str:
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
        self.transient(parent.winfo_toplevel())
        self.grab_set()
        card = ctk.CTkFrame(self, fg_color=COLORS["surface"], corner_radius=8, border_width=1,
                            border_color=COLORS["line"])
        card.pack(fill="both", expand=True, padx=14, pady=14)
        ctk.CTkLabel(card, text="⚠  " + title, font=font(14, True), text_color=COLORS["danger"]).pack(
            anchor="w", padx=16, pady=(14, 4))
        ctk.CTkLabel(card, text=message, font=font(12), text_color=COLORS["fg_muted"], wraplength=420,
                     justify="left").pack(anchor="w", padx=16)
        row = ctk.CTkFrame(card, fg_color="transparent")
        ok = btn(row, ok_text, lambda: (self.destroy(), on_ok()), danger=True, width=120)
        if require:
            ctk.CTkLabel(card, text=f"Gõ \"{require}\" để xác nhận", font=font(11), text_color=COLORS["fg_muted"]).pack(
                anchor="w", padx=16, pady=(10, 2))
            entry = ctk.CTkEntry(card, height=32, corner_radius=5, fg_color=COLORS["bg"], border_color=COLORS["line"],
                                 text_color=COLORS["fg"], font=font(12))
            entry.pack(fill="x", padx=16)
            arm(ok, False)
            entry.bind("<KeyRelease>", lambda _e: arm(ok, entry.get().strip().lower() in (require, "xoá")))
            entry.focus_set()
        row.pack(side="bottom", fill="x", padx=16, pady=12)
        ok.pack(side="right")
        btn(row, "Huỷ", self.destroy).pack(side="right", padx=6)
