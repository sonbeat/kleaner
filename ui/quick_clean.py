"""Dọn nhanh: quét các thư mục rác định sẵn, chọn nhóm rồi dọn."""

import os
import threading
import subprocess
import customtkinter as ctk
from typing import Dict, List

from core.rules import RULES
from core.common import format_size
from core.scanner import Scanner, CategoryScanResult
from core.cleaner import Cleaner
from .category_item import CategoryItemWidget
from .confirm_modal import ConfirmModal
from .theme import COLORS, GROUP_BADGES
from .widgets import arm, btn, font, resource_path


class QuickCleanPage(ctk.CTkFrame):
    def __init__(self, parent):
        super().__init__(parent, fg_color=COLORS["bg"], corner_radius=0)
        self.scanner = Scanner()
        self.cleaner = Cleaner()
        self.category_results: List[CategoryScanResult] = [CategoryScanResult(r) for r in RULES]
        self.item_widgets: Dict[str, CategoryItemWidget] = {}
        self.is_working = False

        self.grid_columnconfigure(0, weight=1)
        self.grid_rowconfigure(2, weight=1)
        self._build_header()
        self._build_actions()
        self.scroll_categories = ctk.CTkScrollableFrame(
            self, fg_color=COLORS["bg"], corner_radius=0, border_width=0,
            scrollbar_button_color="#232323", scrollbar_button_hover_color="#3f3f46")
        self.scroll_categories.grid(row=2, column=0, sticky="nsew", padx=8, pady=(0, 4))
        self.scroll_categories.grid_columnconfigure(0, weight=1)
        self._populate_category_cards()
        self._build_footer()
        self._update_metrics()
        self.after(200, self.start_scan)

    # ================== GIAO DIỆN ==================
    def _build_header(self):
        wrap = ctk.CTkFrame(self, fg_color=COLORS["bg"], corner_radius=0)
        wrap.grid(row=0, column=0, sticky="ew")
        wrap.grid_columnconfigure(0, weight=1)
        bar = ctk.CTkFrame(wrap, fg_color="transparent")
        bar.grid(row=0, column=0, sticky="ew", padx=14, pady=9)
        self.all_var = ctk.BooleanVar(value=False)
        ctk.CTkCheckBox(bar, text="Chọn tất cả", variable=self.all_var, command=lambda: self._bulk_toggle(self.all_var.get()),
                        font=font(12, True), text_color=COLORS["fg"], checkbox_width=18, checkbox_height=18,
                        corner_radius=9, border_width=2, border_color="#525252", fg_color=COLORS["accent"],
                        hover_color=COLORS["accent_hover"], checkmark_color=COLORS["on_accent"]).pack(side="left")
        right = ctk.CTkFrame(bar, fg_color="transparent")
        right.pack(side="right")
        for text, cmd, w in [("Mặc định", self._reset_to_default_selection, 68),
                             ("Docker VHDX", self._launch_compact_docker, 92)]:
            btn(right, text, cmd, width=w, height=26).pack(side="left", padx=(5, 0))
        ctk.CTkFrame(wrap, fg_color=COLORS["line"], height=1).grid(row=1, column=0, sticky="ew")

    def _build_actions(self):
        bar = ctk.CTkFrame(self, fg_color=COLORS["surface"], corner_radius=6, border_width=1, border_color=COLORS["line"])
        bar.grid(row=1, column=0, sticky="ew", padx=14, pady=(10, 6))
        inner = ctk.CTkFrame(bar, fg_color="transparent")
        inner.pack(fill="x", padx=12, pady=8)
        self.scan_btn = btn(inner, "Quét Nhanh", self.start_scan, primary=True, width=115, height=32, size=12)
        self.scan_btn.pack(side="left", padx=(0, 6))
        self.clean_btn = btn(inner, "Dọn Dẹp", self.confirm_and_clean, danger=True, width=165, height=32, size=12)
        self.clean_btn.pack(side="left", padx=(0, 6))
        self.cancel_btn = btn(inner, "Dừng", self.cancel_operation, width=58, height=32)
        self.cancel_btn.configure(state="disabled")
        self.cancel_btn.pack(side="left")
        self.selected_size_lbl = ctk.CTkLabel(inner, text="0 B", font=font(18, True), text_color=COLORS["accent"])
        self.selected_size_lbl.pack(side="right")
        self.metrics_lbl = ctk.CTkLabel(inner, text="Đã chọn: ", font=font(11), text_color=COLORS["fg_muted"])
        self.metrics_lbl.pack(side="right", padx=(0, 4))

    def _build_footer(self):
        footer = ctk.CTkFrame(self, fg_color=COLORS["surface"], corner_radius=0)
        footer.grid(row=3, column=0, sticky="ew")
        footer.grid_columnconfigure(0, weight=1)
        ctk.CTkFrame(footer, fg_color=COLORS["line"], height=1).grid(row=0, column=0, sticky="ew")
        self.progress_bar = ctk.CTkProgressBar(footer, height=2, corner_radius=0, fg_color="#1f1f1f",
                                               progress_color=COLORS["accent"])
        self.progress_bar.grid(row=1, column=0, sticky="ew")
        self.progress_bar.set(0)
        self.status_lbl = ctk.CTkLabel(footer, text="Sẵn sàng.", font=font(11), text_color=COLORS["fg_muted"], anchor="w")
        self.status_lbl.grid(row=2, column=0, sticky="ew", padx=14, pady=5)

    def _populate_category_cards(self):
        groups: Dict[str, List[CategoryScanResult]] = {}
        for r in self.category_results:
            groups.setdefault(r.rule.group, []).append(r)
        row = 0
        for group_name, items in groups.items():
            badge = GROUP_BADGES.get(group_name, {"bg": COLORS["accent"], "fg": COLORS["on_accent"], "tag": "CLEANUP"})
            head = ctk.CTkFrame(self.scroll_categories, fg_color="transparent")
            head.grid(row=row, column=0, sticky="ew", padx=4, pady=(8 if row > 0 else 2, 3))
            ctk.CTkLabel(head, text=badge["tag"], font=font(9, True), fg_color=badge["bg"], text_color=badge["fg"],
                         corner_radius=4, padx=6, pady=0).pack(side="left", padx=(0, 6))
            ctk.CTkLabel(head, text=group_name, font=font(12, True), text_color=COLORS["fg_muted"]).pack(side="left")
            row += 1
            for item in items:
                card = CategoryItemWidget(self.scroll_categories, item, on_toggle=self._on_category_toggled)
                card.grid(row=row, column=0, sticky="ew", padx=4, pady=2)
                self.item_widgets[item.rule.id] = card
                row += 1

    # ================== CHỌN ==================
    def _on_category_toggled(self, result: CategoryScanResult, is_checked: bool):
        result.selected = is_checked
        self._update_metrics()

    def _bulk_toggle(self, checked: bool):
        for res in self.category_results:
            res.selected = checked
            if res.rule.id in self.item_widgets:
                self.item_widgets[res.rule.id].set_checked(checked)
        self._update_metrics()

    def _reset_to_default_selection(self):
        for res in self.category_results:
            res.selected = res.rule.default_selected
            if res.rule.id in self.item_widgets:
                self.item_widgets[res.rule.id].set_checked(res.rule.default_selected)
        self._update_metrics()

    def _update_metrics(self):
        total = sum(r.total_size for r in self.category_results)
        size = sum(r.total_size for r in self.category_results if r.selected)
        files = sum(r.file_count for r in self.category_results if r.selected)
        self.all_var.set(all(r.selected for r in self.category_results))
        self.selected_size_lbl.configure(text=format_size(size))
        self.metrics_lbl.configure(text=f"Tổng: {format_size(total)}  ·  Đã chọn ({files:,}):")
        if size or files:
            if not self.is_working:
                arm(self.clean_btn, True)
                self.clean_btn.configure(text=f"Dọn Dẹp ({format_size(size)})")
        else:
            arm(self.clean_btn, False)
            self.clean_btn.configure(text="Dọn Dẹp")

    def _set_working(self, on: bool, status: str = ""):
        self.is_working = on
        self.scan_btn.configure(state="disabled" if on else "normal")
        self.cancel_btn.configure(state="normal" if on else "disabled")
        if on:
            arm(self.clean_btn, False)
            self.progress_bar.set(0)
            self.status_lbl.configure(text=status)

    # ================== QUÉT ==================
    def start_scan(self):
        if self.is_working:
            return
        self._set_working(True, "Đang quét...")
        threading.Thread(target=self._run_scan_thread, daemon=True).start()

    def _run_scan_thread(self):
        total, done = len(RULES), 0

        def progress_cb(rule_name: str, _path: str):
            self.after(0, lambda: self.status_lbl.configure(text=f"Đang quét: {rule_name}"))

        def category_done_cb(cat: CategoryScanResult):
            nonlocal done
            done += 1
            self.after(0, lambda r=cat, p=done / total if total else 1.0: self._on_single_category_scanned(r, p))

        self.scanner.scan(progress_cb=progress_cb, category_done_cb=category_done_cb)
        self.after(0, self._on_scan_completed)

    def _on_single_category_scanned(self, cat: CategoryScanResult, ratio: float):
        self.progress_bar.set(ratio)
        for i, r in enumerate(self.category_results):
            if r.rule.id == cat.rule.id:
                cat.selected = r.selected
                self.category_results[i] = cat
                if cat.rule.id in self.item_widgets:
                    self.item_widgets[cat.rule.id].update_data(cat)
                break
        self._update_metrics()

    def _on_scan_completed(self):
        self._set_working(False)
        if self.scanner.is_cancelled:
            self.status_lbl.configure(text="Đã dừng quét.")
        else:
            self.progress_bar.set(1.0)
            size = sum(r.total_size for r in self.category_results)
            files = sum(r.file_count for r in self.category_results)
            self.status_lbl.configure(text=f"Hoàn tất  ·  Tìm thấy {format_size(size)} ({files:,} mục)")
        self._update_metrics()

    # ================== DỌN ==================
    def confirm_and_clean(self):
        selected = [r for r in self.category_results if r.selected and (r.total_size > 0 or r.file_count > 0)]
        if selected:
            ConfirmModal(self.winfo_toplevel(), selected, on_confirmed=self._start_clean)

    def _start_clean(self):
        if self.is_working:
            return
        self._set_working(True, "Đang dọn dẹp...")
        threading.Thread(target=self._run_clean_thread, daemon=True).start()

    def _run_clean_thread(self):
        def progress_cb(current: int, total: int, path: str):
            ratio = current / total if total > 0 else 0
            name = os.path.basename(path) or path
            self.after(0, lambda: (self.progress_bar.set(ratio),
                                   self.status_lbl.configure(text=f"Đang xóa ({current:,}/{total:,}): {name}")))

        summary = self.cleaner.clean(self.category_results, progress_cb=progress_cb)
        self.after(0, lambda: self._on_clean_completed(summary))

    def _on_clean_completed(self, summary: Dict):
        self._set_working(False)
        self.progress_bar.set(1.0)
        freed, deleted, skipped = format_size(summary["freed_bytes"]), summary["deleted_files"], summary["skipped_files"]
        msg = f"Đã giải phóng {freed} ({deleted:,} mục)."
        if skipped > 0:
            msg += f" Bỏ qua {skipped:,} mục đang chạy."
        self.status_lbl.configure(text=msg)
        self._show_finish_dialog(freed, deleted, skipped)
        self.start_scan()

    def _show_finish_dialog(self, freed: str, deleted: int, skipped: int):
        dlg = ctk.CTkToplevel(self)
        dlg.title("Hoàn tất")
        dlg.geometry("360x190")
        dlg.resizable(False, False)
        dlg.configure(fg_color=COLORS["bg"])
        dlg.transient(self.winfo_toplevel())
        dlg.grab_set()
        card = ctk.CTkFrame(dlg, fg_color=COLORS["surface"], corner_radius=8, border_width=1, border_color=COLORS["line"])
        card.pack(fill="both", expand=True, padx=14, pady=14)
        ctk.CTkLabel(card, text=f"Đã giải phóng {freed}", font=font(18, True), text_color=COLORS["accent"]).pack(pady=(18, 4))
        ctk.CTkLabel(card, text=f"Đã xóa: {deleted:,} mục  ·  Bỏ qua: {skipped:,} mục", font=font(12),
                     text_color=COLORS["fg_muted"]).pack(pady=4)
        btn(card, "Đóng", dlg.destroy, primary=True, width=100, height=30, size=12).pack(pady=(12, 14))

    def _launch_compact_docker(self):
        script = resource_path("compact_docker.bat")
        if os.path.exists(script):
            subprocess.Popen(["cmd.exe", "/c", "start", "", script], shell=True)
        else:
            self.status_lbl.configure(text="Không tìm thấy compact_docker.bat")

    def cancel_operation(self):
        if self.is_working:
            self.scanner.cancel()
            self.cleaner.cancel()
            self.status_lbl.configure(text="Đang dừng...")
            self.cancel_btn.configure(state="disabled")
