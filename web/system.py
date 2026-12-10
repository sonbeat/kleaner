# Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
"""Ứng dụng, Tình trạng ổ cứng, Docker, cập nhật."""

import os
import sys
from dataclasses import asdict

from core import apps, health, update
from core.icons import icon_url
from core.common import is_admin, open_path, IS_WIN
from core.i18n import tr

DOCKER_VHDX = os.path.expandvars(r"%LOCALAPPDATA%\Docker\wsl\disk\docker_data.vhdx")


class SystemApi:
    def apps_list(self):
        self._apps = apps.unused_apps(apps.installed_apps())[:80]
        return [{"i": i, "name": a.name, "size": a.size, "last": a.last_used} for i, a in enumerate(self._apps)]

    def app_icons(self):
        return [icon_url(a.icon or a.location, a.location) for a in self._apps]

    def apps_uninstall(self, i):
        a = self._apps[i]
        try:
            return {"ok": True, "msg": apps.uninstall(a), "reload": sys.platform == "darwin"}
        except Exception as e:
            return {"ok": False, "msg": tr("Không gỡ được {name}: {err}", name=a.name, err=e)}

    def health(self):
        admin = is_admin()
        m = self._elev.call({"cmd": "health"}) if not admin and self._elev.ready else {}
        disks = [health.Disk(**d) for d in m["disks"]] if m.get("t") == "done" else health.disks()
        out = []
        for d in disks:
            level, issues = d.verdict()
            out.append({**asdict(d), "pct": d.health_pct, "smart": d.has_smart, "level": level, "issues": issues})
        return {"disks": out, "vols": [{"root": r, "total": t, "free": f} for r, t, f in health.volumes()],
                "os": sys.platform, "admin": admin or m.get("t") == "done"}

    def open_license(self):
        base = getattr(sys, "_MEIPASS", None)
        p = os.path.join(base, "notices", "LICENSE.txt") if base else \
            os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "LICENSE")
        open_path(p)

    def docker(self):
        return IS_WIN and os.path.exists(DOCKER_VHDX)

    def docker_compact(self):
        base = getattr(sys, "_MEIPASS", os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
        os.startfile(os.path.join(base, "compact_docker.bat"))

    def update_check(self):
        """None = đang mới nhất; {"error": True} = không kiểm tra được; còn lại là bản mới (seen: đã bấm Để sau)."""
        try:
            self._upd = update.latest(strict=True)
        except OSError:
            return {"error": True}
        u = self._upd
        return u and {"version": u["version"], "notes": u["notes"], "page": u["page"],
                      "seen": self._pref("update_seen", None, "") == u["version"]}

    def update_dismiss(self, version):
        """Bấm "Để sau": bản này không tự hiện modal nữa, tới bản sau mới hiện."""
        self._pref("update_seen", str(version), None)

    def update_install(self):
        try:
            path = update.download(self._upd, lambda r: self._emit({"t": "update", "ratio": r}, 0.2))
        except OSError as e:
            return str(e)
        self._elev.close()
        update.install_on_exit(path)
        self._win.destroy()
