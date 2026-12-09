"""Ứng dụng lâu không dùng và Tình trạng ổ cứng."""

import sys
from dataclasses import asdict

from core import apps, health
from core.icons import icon_url
from core.common import is_admin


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
            return {"ok": False, "msg": f"Không gỡ được {a.name}: {e}"}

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
