# Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
"""Ghi ../notices/THIRD_PARTY_NOTICES.txt: liệt kê các crate Rust đóng vào bản build, kèm giấy phép và tác giả.
Chạy từ thư mục native/: python3 packaging/notices.py"""
import json
import os
import subprocess

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
meta = json.loads(subprocess.run(["cargo", "metadata", "--format-version", "1", "--manifest-path",
                                  os.path.join(HERE, "..", "Cargo.toml")], capture_output=True, text=True,
                                 check=True).stdout)
root_id = meta["resolve"]["root"]
pkgs = sorted((p for p in meta["packages"] if p["id"] != root_id), key=lambda p: p["name"].lower())
lines = ["THÀNH PHẦN BÊN THỨ BA / THIRD-PARTY NOTICES (Rust crates)", "",
         "Kleaner dùng các crate mã nguồn mở dưới đây. Mỗi crate theo giấy phép ghi bên cạnh.",
         "Kleaner includes the open-source crates below, each under the license shown.", ""]
for p in pkgs:
    lic = p.get("license") or p.get("license_file") or "Không rõ giấy phép"
    who = ", ".join(p.get("authors") or []) or "-"
    lines.append(f"{p['name']} {p['version']}  |  {lic}  |  {who}")
os.makedirs(os.path.join(ROOT, "notices"), exist_ok=True)
with open(os.path.join(ROOT, "notices", "THIRD_PARTY_NOTICES.txt"), "w", encoding="utf-8-sig", newline="\r\n") as f:
    f.write("\r\n".join(lines) + "\r\n")
import shutil
shutil.copyfile(os.path.join(ROOT, "LICENSE"), os.path.join(ROOT, "notices", "LICENSE.txt"))  # installer.iss cần file này
print(f"notices: {len(pkgs)} crate")
