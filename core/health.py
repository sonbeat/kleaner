"""Tình trạng ổ cứng (SMART qua Windows Storage) và dung lượng trống từng ổ.
Nhiệt độ, độ mòn, giờ chạy, lỗi đọc/ghi chỉ đọc được khi có quyền admin."""

import json
import shutil
import subprocess
from dataclasses import dataclass
from typing import List, Optional, Tuple

from .common import IS_WIN, NO_WINDOW
from .disk_scan import drives

_PS = r"""
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$d = Get-PhysicalDisk | ForEach-Object {
  $r = $null; try { $r = $_ | Get-StorageReliabilityCounter -ErrorAction Stop } catch {}
  [pscustomobject]@{ name=$_.FriendlyName; media=[string]$_.MediaType; bus=[string]$_.BusType; size=$_.Size;
    health=[string]$_.HealthStatus; temp=$r.Temperature; temp_max=$r.TemperatureMax; wear=$r.Wear;
    hours=$r.PowerOnHours; read_err=$r.ReadErrorsTotal; write_err=$r.WriteErrorsTotal }
}
ConvertTo-Json @($d) -Compress
"""

HEALTH_VI = {"Healthy": "Tốt", "Warning": "Cảnh báo", "Unhealthy": "Hỏng"}


@dataclass
class Disk:
    name: str
    media: str
    bus: str
    size: int
    health: str
    temp: Optional[int] = None
    temp_max: Optional[int] = None
    wear: Optional[int] = None
    hours: Optional[int] = None
    read_err: Optional[int] = None
    write_err: Optional[int] = None

    @property
    def health_pct(self) -> Optional[int]:
        """Như CrystalDiskInfo: 100 - Percentage Used (SSD/NVMe)."""
        return None if self.wear is None else max(0, 100 - self.wear)

    @property
    def has_smart(self) -> bool:
        return self.temp is not None or self.wear is not None or self.hours is not None

    def verdict(self) -> Tuple[str, List[str]]:
        """("ok" | "warn" | "bad", các vấn đề)."""
        issues = []
        if self.health and self.health != "Healthy":
            issues.append(f"Windows báo: {HEALTH_VI.get(self.health, self.health)}")
        if self.wear is not None and self.wear >= 80:
            issues.append(f"sức khoẻ còn {self.health_pct}%, nên sao lưu và tính thay ổ")
        if self.temp is not None and self.temp >= 70:
            issues.append(f"nóng {self.temp}°C")
        if (self.read_err or 0) + (self.write_err or 0) > 0:
            issues.append(f"{(self.read_err or 0) + (self.write_err or 0)} lỗi đọc/ghi")
        bad = self.health == "Unhealthy" or (self.wear or 0) >= 90
        return ("bad" if bad else "warn" if issues else "ok"), issues


def disks() -> List[Disk]:
    if not IS_WIN:
        return []
    try:
        out = subprocess.run(["powershell", "-NoProfile", "-Command", _PS], capture_output=True, timeout=30,
                             **NO_WINDOW).stdout.decode("utf-8", "replace").strip()
        return [Disk(**{k: v for k, v in d.items() if k in Disk.__dataclass_fields__}) for d in json.loads(out or "[]")]
    except (OSError, ValueError, subprocess.SubprocessError):
        return []


def volumes() -> List[Tuple[str, int, int]]:
    """(ổ, tổng, trống)."""
    out = []
    for d in drives():
        try:
            u = shutil.disk_usage(d)
            out.append((d, u.total, u.free))
        except OSError:
            pass
    return out


if __name__ == "__main__":
    import sys
    sys.stdout.reconfigure(encoding="utf-8")
    for d in disks():
        print(d, d.verdict())
    print(volumes())
    assert Disk("x", "SSD", "NVMe", 1, "Healthy", wear=95).verdict()[0] == "bad"
    assert Disk("x", "SSD", "NVMe", 1, "Healthy", temp=40, wear=2).verdict() == ("ok", [])
    assert Disk("x", "SSD", "NVMe", 1, "Healthy", wear=3).health_pct == 97
    assert Disk("x", "HDD", "SATA", 1, "Healthy", read_err=3).verdict()[0] == "warn"
    print("selfcheck tình trạng: ok")
