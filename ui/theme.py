"""
Theme & Styling for Kleaner — KICK Studio Dark UI Edition
Lấy cảm hứng trực tiếp từ hệ thống thiết kế kick-dark-ui của KICK Studio:
- Background: #131313
- Surface / Field: #161616
- Field Hover / Hi: #232323
- Border / Line: #2b2b2b
- Accent: #7c6dff (Chữ đen #000000 trên nền Accent)
- Foreground: #fefefe / Muted: #9a9a9a / Dim: #6e6e6e
"""

COLORS = {
    "bg": "#131313",
    "surface": "#161616",
    "surface_alt": "#1a1a1a",
    "field_hi": "#232323",
    "line": "#2b2b2b",
    "line_hover": "#3f3f46",
    "accent": "#7c6dff",
    "accent_hover": "#6a5af0",
    "on_accent": "#000000",
    "fg": "#fefefe",
    "fg_muted": "#9a9a9a",
    "fg_dim": "#6e6e6e",
    "danger": "#ef4444",
    "danger_hover": "#dc2626",
    "success": "#34d399",
}

GROUP_BADGES = {
    "File trùng": {
        "bg": "#f59e0b",
        "fg": "#000000",
        "tag": "DUPLICATES",
    },
    "Bản cập nhật & Bộ cài cũ": {
        "bg": "#7c6dff",
        "fg": "#000000",
        "tag": "UPDATES & VERSIONS",
    },
    "Zalo": {
        "bg": "#0068ff",
        "fg": "#ffffff",
        "tag": "ZALO",
    },
    "Trình duyệt": {
        "bg": "#38bdf8",
        "fg": "#000000",
        "tag": "BROWSER CACHE",
    },
    "Hệ thống Windows": {
        "bg": "#ec4899",
        "fg": "#000000",
        "tag": "WINDOWS SYSTEM",
    },
    "Hệ thống macOS": {
        "bg": "#ec4899",
        "fg": "#000000",
        "tag": "MACOS SYSTEM",
    },
    "Lập trình & AI": {
        "bg": "#fbbf24",
        "fg": "#000000",
        "tag": "DEV & AI CACHE",
    },
}
