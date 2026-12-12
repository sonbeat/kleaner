// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
use crate::util::{tr, trf};
use serde::{Deserialize, Serialize};

#[cfg(windows)]
const PS: &str = r#"
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$d = Get-PhysicalDisk | ForEach-Object {
  $r = $null; try { $r = $_ | Get-StorageReliabilityCounter -ErrorAction Stop } catch {}
  [pscustomobject]@{ name=$_.FriendlyName; serial=[string]$_.SerialNumber; media=[string]$_.MediaType; bus=[string]$_.BusType; size=$_.Size;
    health=[string]$_.HealthStatus; temp=$r.Temperature; temp_max=$r.TemperatureMax; wear=$r.Wear;
    hours=$r.PowerOnHours; read_err=$r.ReadErrorsTotal; write_err=$r.WriteErrorsTotal }
}
ConvertTo-Json @($d) -Compress
"#;

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(default)]
pub struct Disk {
    pub name: Option<String>,
    pub serial: Option<String>,
    pub media: Option<String>,
    pub bus: Option<String>,
    pub size: Option<u64>,
    pub health: Option<String>,
    pub temp: Option<i64>,
    pub temp_max: Option<i64>,
    pub wear: Option<i64>,
    pub hours: Option<i64>,
    pub read_err: Option<i64>,
    pub write_err: Option<i64>,
}

#[derive(Debug, PartialEq)]
pub enum Level {
    Ok,
    Warn,
    Bad,
    Unknown,
}

impl Disk {
    pub fn health(&self) -> &str {
        self.health.as_deref().unwrap_or("")
    }

    /// 100 - Percentage Used
    pub fn health_pct(&self) -> Option<i64> {
        self.wear.map(|w| (100 - w).max(0))
    }

    pub fn has_smart(&self) -> bool {
        self.temp.is_some() || self.wear.is_some() || self.hours.is_some()
    }

    pub fn errors(&self) -> i64 {
        self.read_err.unwrap_or(0) + self.write_err.unwrap_or(0)
    }

    pub fn key(&self) -> String {
        let s = self.serial.as_deref().map(str::trim).filter(|s| !s.is_empty());
        s.or(self.name.as_deref()).unwrap_or("").to_string()
    }

    /// ok: lần người dùng bấm Bỏ qua, chỉ báo lại khi nặng hơn
    pub fn verdict(&self, ok: &Disk) -> (Level, Vec<String>) {
        let h = self.health();
        let mut issues = Vec::new();
        let mut bad = false;
        if !h.is_empty() && h != "Healthy" && ok.health() != h {
            bad = h == "Unhealthy";
            let vi = match h {
                "Warning" => "Cảnh báo",
                "Unhealthy" => "Hỏng",
                x => x,
            };
            issues.push(trf("Windows báo: {state}", &[("state", &tr(vi))]));
        }
        if self.wear.is_some_and(|w| w >= 80) && ok.wear < self.wear {
            bad |= self.wear >= Some(90);
            issues.push(trf("sức khoẻ còn {pct}%, nên sao lưu và tính thay ổ", &[("pct", &self.health_pct().unwrap_or(0))]));
        }
        if let Some(t) = self.temp.filter(|t| *t >= 70 && !ok.temp.is_some_and(|x| x >= 70)) {
            issues.push(trf("nóng {temp}°C", &[("temp", &t)]));
        }
        if self.errors() > ok.errors() {
            issues.push(trf("{n} lỗi đọc/ghi", &[("n", &self.errors())]));
        }
        if h.is_empty() && issues.is_empty() {
            return (Level::Unknown, issues);
        }
        (if bad { Level::Bad } else if !issues.is_empty() { Level::Warn } else { Level::Ok }, issues)
    }
}

#[cfg(any(windows, test))]
pub fn parse(json: &str) -> Vec<Disk> {
    serde_json::from_str(json.trim()).unwrap_or_default()
}

#[cfg(windows)]
pub fn disks() -> Vec<Disk> {
    use std::os::windows::process::CommandExt;
    let mut c = std::process::Command::new("powershell");
    c.args(["-NoProfile", "-Command", PS]).creation_flags(0x0800_0000);
    run(c, 30).map(|o| parse(&String::from_utf8_lossy(&o))).unwrap_or_default()
}

/// stdout, quá hạn thì huỷ
#[cfg(windows)]
fn run(mut c: std::process::Command, secs: u64) -> Option<Vec<u8>> {
    use std::io::Read;
    use std::process::Stdio;
    let mut ch = c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
    let mut out = ch.stdout.take()?;
    let reader = std::thread::spawn(move || {
        let mut v = Vec::new();
        let _ = out.read_to_end(&mut v);
        v
    });
    let t = std::time::Instant::now();
    while ch.try_wait().ok()?.is_none() {
        if t.elapsed().as_secs() >= secs {
            let _ = ch.kill();
            return None;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    reader.join().ok()
}

#[cfg(target_os = "macos")]
fn diskutil_root() -> Option<plist::Dictionary> {
    let o = std::process::Command::new("diskutil").args(["info", "-plist", "/"]).output().ok()?;
    plist::Value::from_reader(std::io::Cursor::new(o.stdout)).ok()?.into_dictionary()
}

#[cfg(target_os = "macos")]
pub fn disks() -> Vec<Disk> {
    let Some(i) = diskutil_root() else { return vec![] };
    let s = |k: &str| i.get(k).and_then(|v| v.as_string()).unwrap_or("").to_string();
    let n = |k: &str| i.get(k).and_then(|v| v.as_unsigned_integer()).filter(|x| *x > 0);
    let name = Some(s("MediaName")).filter(|x| !x.is_empty()).unwrap_or_else(|| tr("Ổ hệ thống"));
    let ssd = i.get("SolidState").and_then(|v| v.as_boolean()).unwrap_or(false);
    let health = match s("SMARTStatus").as_str() {
        "Verified" => "Healthy",
        "Failing" => "Unhealthy",
        _ => "",
    };
    vec![Disk {
        name: Some(name),
        media: Some(if ssd { "SSD" } else { "HDD" }.into()),
        bus: Some(s("BusProtocol")),
        size: Some(n("TotalSize").or(n("Size")).unwrap_or(0)),
        health: Some(health.into()),
        ..Default::default()
    }]
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn disks() -> Vec<Disk> {
    vec![]
}

pub struct Vol {
    pub root: String,
    pub total: u64,
    pub free: u64,
}

#[cfg(windows)]
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

/// Bỏ ổ ảo FAT32 (GDrive)
#[cfg(windows)]
pub fn drives() -> Vec<String> {
    use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW};
    let mask = unsafe { GetLogicalDrives() };
    let mut out = Vec::new();
    for i in 0..26u8 {
        let r = format!("{}:\\", (b'A' + i) as char);
        let w = wide(&r);
        let mut fs = [0u16; 32];
        let ok = mask >> i & 1 == 1
            && unsafe { GetDriveTypeW(w.as_ptr()) } == 3
            && unsafe {
                GetVolumeInformationW(w.as_ptr(), std::ptr::null_mut(), 0, std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), fs.as_mut_ptr(), 32)
            } != 0;
        let name = String::from_utf16_lossy(&fs[..fs.iter().position(|c| *c == 0).unwrap_or(32)]);
        if ok && ["NTFS", "ReFS", "exFAT"].contains(&name.as_str()) {
            out.push(r);
        }
    }
    out
}

#[cfg(windows)]
pub fn volumes() -> Vec<Vol> {
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    drives()
        .into_iter()
        .filter_map(|root| {
            let (mut avail, mut total, mut free) = (0u64, 0u64, 0u64);
            let ok = unsafe { GetDiskFreeSpaceExW(wide(&root).as_ptr(), &mut avail, &mut total, &mut free) } != 0;
            ok.then_some(Vol { root, total, free })
        })
        .collect()
}

/// Ổ chứa thư mục nhà
#[cfg(target_os = "macos")]
pub fn volumes() -> Vec<Vol> {
    let home = std::ffi::CString::new(crate::util::home().to_string_lossy().as_bytes()).unwrap_or_default();
    let mut st: libc::statvfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statvfs(home.as_ptr(), &mut st) } != 0 {
        return vec![];
    }
    let root = diskutil_root()
        .and_then(|i| i.get("VolumeName").and_then(|v| v.as_string()).map(str::to_string))
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "Macintosh HD".into());
    let f = st.f_frsize as u64;
    vec![Vol { root, total: st.f_blocks as u64 * f, free: st.f_bavail as u64 * f }]
}

#[cfg(not(any(windows, target_os = "macos")))]
pub fn volumes() -> Vec<Vol> {
    vec![]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(health: &str) -> Disk {
        Disk { health: Some(health.into()), ..Default::default() }
    }

    #[test]
    fn ignore() {
        let hot = Disk { read_err: Some(3), temp: Some(75), ..d("Warning") };
        assert_eq!(hot.verdict(&Disk::default()).0, Level::Warn);
        assert_eq!(hot.verdict(&hot), (Level::Ok, vec![]));
        assert_eq!(Disk { read_err: Some(5), temp: Some(80), ..hot.clone() }.verdict(&hot).1.len(), 1);
        assert_eq!(d("Unhealthy").verdict(&hot).0, Level::Bad);
        let worn = Disk { wear: Some(85), ..d("Healthy") };
        assert_eq!(Disk { wear: Some(92), ..worn.clone() }.verdict(&worn).0, Level::Bad);
        assert_eq!(Disk { serial: Some(" ".into()), name: Some("A".into()), ..worn }.key(), "A");
    }

    #[test]
    fn verdict() {
        let v = |x: Disk| x.verdict(&Disk::default());
        assert_eq!(v(Disk { wear: Some(95), ..d("Healthy") }).0, Level::Bad);
        let ok = v(Disk { temp: Some(40), wear: Some(2), ..d("Healthy") });
        assert!(ok.0 == Level::Ok && ok.1.is_empty());
        assert_eq!(Disk { wear: Some(3), ..d("Healthy") }.health_pct(), Some(97));
        assert_eq!(v(Disk { read_err: Some(3), ..d("Healthy") }).0, Level::Warn);
        assert_eq!(v(d("")).0, Level::Unknown);
        assert_eq!(v(d("Unhealthy")).0, Level::Bad);
        let p = parse(r#"[{"name":"Samsung","media":"SSD","bus":"NVMe","size":512110190592,"health":"Healthy","temp":null,"temp_max":null,"wear":null,"hours":null,"read_err":null,"write_err":null}]"#);
        assert!(p.len() == 1 && !p[0].has_smart() && p[0].size == Some(512110190592));
    }
}
