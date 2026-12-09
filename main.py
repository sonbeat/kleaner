"""
Kleaner — Trình Dọn Rác Máy Tính An Toàn Cho Windows
Entry point ứng dụng
"""

import sys
import os

# Đảm bảo đường dẫn import tương đối hoạt động tốt
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))

from ui.app import KleanerApp


def main():
    try:
        app = KleanerApp()
        app.mainloop()
    except KeyboardInterrupt:
        print("\nỨng dụng đã đóng.")
        sys.exit(0)


if __name__ == "__main__":
    main()

