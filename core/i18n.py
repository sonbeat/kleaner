# Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
"""Đa ngôn ngữ phía Python. Chuỗi gốc viết tiếng Việt ngay trong code, bản tiếng Anh tra trong core/i18n_en.py.

    tr("Đang quét: {name}", name=...)   # khoá là chuỗi tiếng Việt, {biến} theo str.format

Chuỗi tạo lúc import (tên luật, ghi chú luật) thì dịch lúc gửi ra giao diện, không dịch lúc định nghĩa.
Tên nhóm (group) KHÔNG dịch ở Python: giao diện dùng nó làm khoá màu/icon rồi tự dịch.
"""

from .i18n_en import EN

LANG = "vi"


def set_lang(lang: str) -> str:
    global LANG
    LANG = "en" if lang == "en" else "vi"
    return LANG


def tr(s: str, **kw) -> str:
    out = EN.get(s, s) if LANG == "en" else s
    return out.format(**kw) if kw else out
