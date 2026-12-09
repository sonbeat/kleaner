"""Ứng dụng lâu không dùng và Tình trạng ổ cứng."""

import sys
from dataclasses import asdict

from core import apps, health
from core.common import is_admin


class SystemApi:
    def apps_list(self):
        self._apps = apps.unused_apps(apps.installed_apps())[:80]
        return [{"i": i, "name": a.name, "size": a.size, "last": a.last_used} for i, a in enumerate(self._apps)]

    def apps_uninstall(self, i):
        a = self._apps[i]
        try:
            return {"ok": True, "msg": apps.uninstall(a), "reload": sys.platform == "darwin"}
        except Exception as e:
            return {"ok": False, "msg": f"Không gỡ được {a.name}: {e}"}

    def health(self):
        out = []
        for d in health.disks():
            level, issues = d.verdict()
            out.append({**asdict(d), "pct": d.health_pct, "smart": d.has_smart, "level": level, "issues": issues})
        return {"disks": out, "vols": [{"root": r, "total": t, "free": f} for r, t, f in health.volumes()],
                "os": sys.platform, "admin": is_admin()}
