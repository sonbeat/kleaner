"""
Cửa sổ chính Kleaner: thanh bên: Dọn nhanh · Dọn chuyên sâu · Cây thư mục · Ứng dụng.
"""

import os
import sys
import threading
import subprocess
import customtkinter as ctk
from typing import List, Dict
from core.rules import RULES
from core.cleaner import Scanner, Cleaner, CategoryScanResult, format_size
from .category_item import CategoryItemWidget
from .confirm_modal import ConfirmModal
from .analyze_panel import AnalyzePanel
from .theme import COLORS, GROUP_BADGES


def _get_resource_path(filename: str) -> str:
    if getattr(sys, 'frozen', False):
        base_dir = getattr(sys, '_MEIPASS', os.path.dirname(sys.executable))
    else:
        base_dir = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
    return os.path.join(base_dir, filename)


class KleanerApp(ctk.CTk):
    def __init__(self):
        super().__init__()

        self.title("Kleaner")
        self.geometry("960x680")
        self.minsize(820, 540)
        ctk.set_appearance_mode("Dark")
        self.configure(fg_color=COLORS["bg"])

        self._load_branding()

        self.scanner = Scanner()
        self.cleaner = Cleaner()
        self.category_results: List[CategoryScanResult] = [CategoryScanResult(r) for r in RULES]
        self.item_widgets: Dict[str, CategoryItemWidget] = {}
        self.is_working = False

        self._build_ui()
        self._update_metrics()

        self.after(200, self.start_scan)

    def _load_branding(self):
        try:
            icon_file = _get_resource_path("icon.ico")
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
        for i, name in enumerate(["Dọn nhanh", "Dọn chuyên sâu", "Cây thư mục", "Ứng dụng"]):
            b = ctk.CTkButton(side, text=name, anchor="w", height=36, corner_radius=6, width=146,
                              font=ctk.CTkFont(family="Segoe UI", size=12, weight="bold"),
                              hover_color=COLORS["field_hi"], command=lambda n=name: self._show_mode(n))
            b.grid(row=i, column=0, padx=12, pady=(12 if i == 0 else 2, 2))
            self.nav_btns[name] = b
        self.analyze_panel = None

    def _show_mode(self, name: str):
        for n, b in self.nav_btns.items():
            on = n == name
            b.configure(fg_color=COLORS["field_hi"] if on else "transparent",
                        text_color=COLORS["accent"] if on else COLORS["fg_muted"])
        if name != "Dọn nhanh":
            if self.analyze_panel is None:
                self.analyze_panel = AnalyzePanel(self)
            self.analyze_panel.set_mode({"Dọn chuyên sâu": "deep", "Cây thư mục": "tree"}.get(name, "apps"))
            self.clean_page.grid_remove()
            self.analyze_panel.grid(row=0, column=2, sticky="nsew")
        else:
            if self.analyze_panel is not None:
                self.analyze_panel.grid_remove()
            self.clean_page.grid(row=0, column=2, sticky="nsew")

    def _build_ui(self):
        self.grid_columnconfigure(2, weight=1)
        self.grid_rowconfigure(0, weight=1)
        self._build_sidebar()

        page = self.clean_page = ctk.CTkFrame(self, fg_color=COLORS["bg"], corner_radius=0)
        page.grid_columnconfigure(0, weight=1)
        page.grid_rowconfigure(2, weight=1)

        # ================== 1. COMPACT HEADER BAR ==================
        header_wrap = ctk.CTkFrame(page, fg_color=COLORS["bg"], corner_radius=0)
        header_wrap.grid(row=0, column=0, sticky="ew")
        header_wrap.grid_columnconfigure(0, weight=1)

        header_bar = ctk.CTkFrame(header_wrap, fg_color="transparent")
        header_bar.grid(row=0, column=0, sticky="ew", padx=14, pady=9)

        # Right: quick filter buttons + Docker VHDX button
        right_header = ctk.CTkFrame(header_bar, fg_color="transparent")
        right_header.pack(side="right")

        for btn_text, cmd in [
            ("Mặc định", self._reset_to_default_selection),
            ("Tất cả", lambda: self._bulk_toggle(True)),
            ("Bỏ chọn", lambda: self._bulk_toggle(False)),
        ]:
            b = ctk.CTkButton(
                right_header,
                text=btn_text,
                font=ctk.CTkFont(family="Segoe UI", size=11, weight="bold"),
                height=26,
                width=68,
                corner_radius=5,
                fg_color=COLORS["surface"],
                hover_color=COLORS["field_hi"],
                border_width=1,
                border_color=COLORS["line"],
                text_color=COLORS["fg_muted"],
                command=cmd
            )
            b.pack(side="left", padx=(0, 5))

        docker_compact_btn = ctk.CTkButton(
            right_header,
            text="Docker VHDX",
            font=ctk.CTkFont(family="Segoe UI", size=11, weight="bold"),
            fg_color=COLORS["surface"],
            hover_color=COLORS["field_hi"],
            border_width=1,
            border_color=COLORS["line"],
            text_color=COLORS["fg_muted"],
            height=26,
            width=92,
            corner_radius=5,
            command=self._launch_compact_docker
        )
        docker_compact_btn.pack(side="left")

        header_line = ctk.CTkFrame(header_wrap, fg_color=COLORS["line"], height=1)
        header_line.grid(row=1, column=0, sticky="ew")

        # ================== 2. COMPACT ACTION & SUMMARY BAR ==================
        top_bar = ctk.CTkFrame(
            page,
            fg_color=COLORS["surface"],
            corner_radius=6,
            border_width=1,
            border_color=COLORS["line"]
        )
        top_bar.grid(row=1, column=0, sticky="ew", padx=14, pady=(10, 6))

        top_bar_inner = ctk.CTkFrame(top_bar, fg_color="transparent")
        top_bar_inner.pack(fill="x", padx=12, pady=8)

        btn_group = ctk.CTkFrame(top_bar_inner, fg_color="transparent")
        btn_group.pack(side="left")

        self.scan_btn = ctk.CTkButton(
            btn_group,
            text="Quét Nhanh",
            font=ctk.CTkFont(family="Segoe UI", size=12, weight="bold"),
            fg_color=COLORS["accent"],
            hover_color=COLORS["accent_hover"],
            text_color=COLORS["on_accent"],
            text_color_disabled="#525252",
            height=32,
            width=115,
            corner_radius=5,
            command=self.start_scan
        )
        self.scan_btn.pack(side="left", padx=(0, 6))

        self.clean_btn = ctk.CTkButton(
            btn_group,
            text="Dọn Dẹp",
            font=ctk.CTkFont(family="Segoe UI", size=12, weight="bold"),
            fg_color=COLORS["danger"],
            hover_color=COLORS["danger_hover"],
            text_color="#ffffff",
            text_color_disabled="#6e6e6e",
            height=32,
            width=165,
            corner_radius=5,
            state="disabled",
            command=self.confirm_and_clean
        )
        self.clean_btn.pack(side="left", padx=(0, 6))

        self.cancel_btn = ctk.CTkButton(
            btn_group,
            text="Dừng",
            font=ctk.CTkFont(family="Segoe UI", size=11, weight="bold"),
            fg_color=COLORS["surface"],
            hover_color=COLORS["field_hi"],
            border_width=1,
            border_color=COLORS["line"],
            text_color=COLORS["fg_muted"],
            text_color_disabled="#404040",
            height=32,
            width=58,
            corner_radius=5,
            state="disabled",
            command=self.cancel_operation
        )
        self.cancel_btn.pack(side="left")

        # Right Metrics
        metrics_box = ctk.CTkFrame(top_bar_inner, fg_color="transparent")
        metrics_box.pack(side="right")

        self.selected_size_lbl = ctk.CTkLabel(
            metrics_box,
            text="0 B",
            font=ctk.CTkFont(family="Segoe UI", size=18, weight="bold"),
            text_color=COLORS["accent"],
            anchor="e"
        )
        self.selected_size_lbl.pack(side="right")

        self.metrics_lbl = ctk.CTkLabel(
            metrics_box,
            text="Đã chọn: ",
            font=ctk.CTkFont(family="Segoe UI", size=11),
            text_color=COLORS["fg_muted"],
            anchor="e"
        )
        self.metrics_lbl.pack(side="right", padx=(0, 4))

        # ================== 3. MAIN SCROLLABLE LIST ==================
        self.scroll_categories = ctk.CTkScrollableFrame(
            page,
            fg_color=COLORS["bg"],
            corner_radius=0,
            border_width=0,
            scrollbar_button_color="#232323",
            scrollbar_button_hover_color="#3f3f46"
        )
        self.scroll_categories.grid(row=2, column=0, sticky="nsew", padx=8, pady=(0, 4))
        self.scroll_categories.grid_columnconfigure(0, weight=1)

        self._populate_category_cards()

        # ================== 4. FOOTER STATUS BAR ==================
        footer = ctk.CTkFrame(page, fg_color=COLORS["surface"], corner_radius=0)
        footer.grid(row=3, column=0, sticky="ew")
        footer.grid_columnconfigure(0, weight=1)

        footer_line = ctk.CTkFrame(footer, fg_color=COLORS["line"], height=1)
        footer_line.grid(row=0, column=0, sticky="ew")

        self.progress_bar = ctk.CTkProgressBar(
            footer,
            height=2,
            corner_radius=0,
            fg_color="#1f1f1f",
            progress_color=COLORS["accent"]
        )
        self.progress_bar.grid(row=1, column=0, sticky="ew")
        self.progress_bar.set(0)

        self.status_lbl = ctk.CTkLabel(
            footer,
            text="Sẵn sàng.",
            font=ctk.CTkFont(family="Segoe UI", size=11),
            text_color=COLORS["fg_muted"],
            anchor="w"
        )
        self.status_lbl.grid(row=2, column=0, sticky="ew", padx=14, pady=5)
        self._show_mode("Dọn nhanh")

    def _populate_category_cards(self):
        groups: Dict[str, List[CategoryScanResult]] = {}
        for r in self.category_results:
            groups.setdefault(r.rule.group, []).append(r)

        row_idx = 0
        for group_name, items in groups.items():
            badge_cfg = GROUP_BADGES.get(group_name, {
                "bg": COLORS["accent"],
                "fg": COLORS["on_accent"],
                "tag": "CLEANUP",
            })

            group_frame = ctk.CTkFrame(self.scroll_categories, fg_color="transparent")
            group_frame.grid(row=row_idx, column=0, sticky="ew", padx=4, pady=(8 if row_idx > 0 else 2, 3))

            tag_pill = ctk.CTkLabel(
                group_frame,
                text=badge_cfg["tag"],
                font=ctk.CTkFont(family="Segoe UI", size=9, weight="bold"),
                fg_color=badge_cfg["bg"],
                text_color=badge_cfg["fg"],
                corner_radius=4,
                padx=6,
                pady=0
            )
            tag_pill.pack(side="left", padx=(0, 6))

            group_lbl = ctk.CTkLabel(
                group_frame,
                text=group_name,
                font=ctk.CTkFont(family="Segoe UI", size=12, weight="bold"),
                text_color=COLORS["fg_muted"]
            )
            group_lbl.pack(side="left")
            row_idx += 1

            for item in items:
                card = CategoryItemWidget(
                    self.scroll_categories,
                    item,
                    on_toggle=self._on_category_toggled
                )
                card.grid(row=row_idx, column=0, sticky="ew", padx=4, pady=2)
                self.item_widgets[item.rule.id] = card
                row_idx += 1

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
        total_found_bytes = sum(r.total_size for r in self.category_results)
        selected_bytes = sum(r.total_size for r in self.category_results if r.selected)
        selected_files = sum(r.file_count for r in self.category_results if r.selected)

        self.selected_size_lbl.configure(text=format_size(selected_bytes))
        self.metrics_lbl.configure(
            text=f"Tổng: {format_size(total_found_bytes)}  ·  Đã chọn ({selected_files:,}):"
        )

        if selected_bytes > 0 or selected_files > 0:
            if not self.is_working:
                self.clean_btn.configure(
                    state="normal",
                    text=f"Dọn Dẹp ({format_size(selected_bytes)})"
                )
        else:
            self.clean_btn.configure(
                state="disabled",
                text="Dọn Dẹp"
            )

    # ================== SCAN LOGIC ==================
    def start_scan(self):
        if self.is_working:
            return

        self.is_working = True
        self.scan_btn.configure(state="disabled")
        self.clean_btn.configure(state="disabled")
        self.cancel_btn.configure(state="normal")
        self.progress_bar.set(0)
        self.status_lbl.configure(text="Đang quét...")

        threading.Thread(target=self._run_scan_thread, daemon=True).start()

    def _run_scan_thread(self):
        total_rules = len(RULES)
        done_count = 0

        def progress_cb(rule_name: str, _current_path: str):
            self.after(0, lambda: self.status_lbl.configure(
                text=f"Đang quét: {rule_name}"
            ))

        def category_done_cb(cat_result: CategoryScanResult):
            nonlocal done_count
            done_count += 1
            ratio = done_count / total_rules if total_rules else 1.0
            self.after(0, lambda r=cat_result, p=ratio: self._on_single_category_scanned(r, p))

        new_results = self.scanner.scan(progress_cb=progress_cb, category_done_cb=category_done_cb)
        self.after(0, lambda: self._on_scan_completed(new_results))

    def _on_single_category_scanned(self, cat_result: CategoryScanResult, progress_ratio: float):
        self.progress_bar.set(progress_ratio)
        for idx, r in enumerate(self.category_results):
            if r.rule.id == cat_result.rule.id:
                cat_result.selected = r.selected
                self.category_results[idx] = cat_result
                if cat_result.rule.id in self.item_widgets:
                    self.item_widgets[cat_result.rule.id].update_data(cat_result)
                break
        self._update_metrics()

    def _on_scan_completed(self, _results: List[CategoryScanResult]):
        self.is_working = False
        self.scan_btn.configure(state="normal")
        self.cancel_btn.configure(state="disabled")

        total_bytes = sum(r.total_size for r in self.category_results)
        total_files = sum(r.file_count for r in self.category_results)

        if self.scanner.is_cancelled:
            self.status_lbl.configure(text="Đã dừng quét.")
        else:
            self.progress_bar.set(1.0)
            self.status_lbl.configure(
                text=f"Hoàn tất  ·  Tìm thấy {format_size(total_bytes)} ({total_files:,} mục)"
            )

        self._update_metrics()

    # ================== CLEAN LOGIC ==================
    def confirm_and_clean(self):
        selected = [r for r in self.category_results if r.selected and (r.total_size > 0 or r.file_count > 0)]
        if not selected:
            return

        ConfirmModal(self, selected, on_confirmed=self._start_clean)

    def _start_clean(self):
        if self.is_working:
            return

        self.is_working = True
        self.scan_btn.configure(state="disabled")
        self.clean_btn.configure(state="disabled")
        self.cancel_btn.configure(state="normal")
        self.progress_bar.set(0)
        self.status_lbl.configure(text="Đang dọn dẹp...")

        threading.Thread(target=self._run_clean_thread, daemon=True).start()

    def _run_clean_thread(self):
        def progress_cb(current: int, total: int, current_path: str):
            ratio = (current / total) if total > 0 else 0
            disp = os.path.basename(current_path) or current_path
            self.after(0, lambda: self._update_clean_progress(ratio, current, total, disp))

        summary = self.cleaner.clean(self.category_results, progress_cb=progress_cb)
        self.after(0, lambda: self._on_clean_completed(summary))

    def _update_clean_progress(self, ratio: float, current: int, total: int, path: str):
        self.progress_bar.set(ratio)
        self.status_lbl.configure(text=f"Đang xóa ({current:,}/{total:,}): {path}")

    def _on_clean_completed(self, summary: Dict):
        self.is_working = False
        self.scan_btn.configure(state="normal")
        self.cancel_btn.configure(state="disabled")
        self.progress_bar.set(1.0)

        freed_str = format_size(summary["freed_bytes"])
        deleted_cnt = summary["deleted_files"]
        skipped_cnt = summary["skipped_files"]

        msg = f"Đã giải phóng {freed_str} ({deleted_cnt:,} mục)."
        if skipped_cnt > 0:
            msg += f" Bỏ qua {skipped_cnt:,} mục đang chạy."

        self.status_lbl.configure(text=msg)
        self._show_finish_dialog(freed_str, deleted_cnt, skipped_cnt)
        self.start_scan()

    def _show_finish_dialog(self, freed_str: str, deleted_cnt: int, skipped_cnt: int):
        dlg = ctk.CTkToplevel(self)
        dlg.title("Hoàn tất")
        dlg.geometry("360x190")
        dlg.resizable(False, False)
        dlg.configure(fg_color=COLORS["bg"])
        dlg.transient(self)
        dlg.grab_set()

        card = ctk.CTkFrame(
            dlg,
            fg_color=COLORS["surface"],
            corner_radius=8,
            border_width=1,
            border_color=COLORS["line"]
        )
        card.pack(fill="both", expand=True, padx=14, pady=14)

        title_lbl = ctk.CTkLabel(
            card,
            text=f"Đã giải phóng {freed_str}",
            font=ctk.CTkFont(family="Segoe UI", size=18, weight="bold"),
            text_color=COLORS["accent"]
        )
        title_lbl.pack(pady=(18, 4))

        detail_lbl = ctk.CTkLabel(
            card,
            text=f"Đã xóa: {deleted_cnt:,} mục  ·  Bỏ qua: {skipped_cnt:,} mục",
            font=ctk.CTkFont(family="Segoe UI", size=12),
            text_color=COLORS["fg_muted"]
        )
        detail_lbl.pack(pady=4)

        ok_btn = ctk.CTkButton(
            card,
            text="Đóng",
            width=100,
            height=30,
            corner_radius=5,
            fg_color=COLORS["accent"],
            hover_color=COLORS["accent_hover"],
            text_color=COLORS["on_accent"],
            font=ctk.CTkFont(family="Segoe UI", size=12, weight="bold"),
            command=dlg.destroy
        )
        ok_btn.pack(pady=(12, 14))

    def _launch_compact_docker(self):
        script = _get_resource_path("compact_docker.bat")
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
