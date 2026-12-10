// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
use super::paths::env;
use super::safety::join;
use crate::util::{self, Ask, IS_WIN, tr, trf};
use crate::{AppWindow, Work};
use slint::{ComponentHandle, Timer, TimerMode};
use regex::Regex;
use serde_json::Value;
use std::io::{self, Read};
use std::process::{Command, Stdio};
use std::sync::LazyLock;
use std::time::{Duration, Instant};

pub struct Down;
pub type Info = (u64, u64, Vec<(String, u64)>);

static SIZE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"([\d\.]+)\s*([a-zA-Z]+)").unwrap());

/// Docker dùng đơn vị thập phân; None khi số hỏng
fn parse_size(s: &str) -> Option<u64> {
    let Some(m) = SIZE.captures(s.trim()) else { return Some(0) };
    let val: f64 = m[1].parse().ok()?;
    let unit = m[2].to_uppercase();
    for (k, mult) in [("B", 1.0), ("KB", 1e3), ("MB", 1e6), ("GB", 1e9), ("TB", 1e12)] {
        if unit.starts_with(k) {
            return Some((val * mult) as u64);
        }
    }
    Some(val as u64)
}

#[cfg(target_os = "macos")]
fn mac_path() -> String {
    let mut p: Vec<String> = std::env::var("PATH").unwrap_or_else(|_| "/usr/bin:/bin:/usr/sbin:/sbin".into()).split(':').map(String::from).collect();
    let docker = crate::util::home().join(".docker/bin").to_string_lossy().into_owned();
    for x in ["/usr/local/bin".to_string(), "/opt/homebrew/bin".into(), docker, "/Applications/Docker.app/Contents/Resources/bin".into()] {
        if !p.contains(&x) {
            p.push(x);
        }
    }
    p.join(":")
}

/// Chạy docker, quá giờ thì kill; Err(NotFound) khi chưa cài
fn run(args: &[&str], secs: u64) -> io::Result<(bool, String)> {
    let mut c = Command::new("docker");
    c.args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000);
    #[cfg(target_os = "macos")]
    c.env("PATH", mac_path());
    let mut ch = c.spawn()?;
    let mut out = ch.stdout.take();
    let reader = std::thread::spawn(move || {
        let mut s = String::new();
        if let Some(o) = out.as_mut() {
            let _ = o.read_to_string(&mut s);
        }
        s
    });
    let end = Instant::now() + Duration::from_secs(secs);
    loop {
        if let Some(st) = ch.try_wait()? {
            return Ok((st.success(), reader.join().unwrap_or_default()));
        }
        if Instant::now() > end {
            let _ = ch.kill();
            return Err(io::Error::new(io::ErrorKind::TimedOut, "docker timeout"));
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn parse(out: &str) -> Option<Info> {
    let (mut total, mut count, mut items) = (0, 0, Vec::new());
    for line in out.trim().lines().filter(|l| !l.is_empty()) {
        let d: Value = serde_json::from_str(line).ok()?;
        let get = |k: &str, def: &str| d.get(k).and_then(Value::as_str).unwrap_or(def).to_string();
        let (t, size, reclaim) = (get("Type", ""), get("Size", "0B"), get("Reclaimable", "0B"));
        let reclaim_b = parse_size(reclaim.split('(').next().unwrap_or("").trim())?;
        let n: u64 = match d.get("TotalCount") {
            None => 0,
            Some(Value::String(s)) => s.trim().parse().ok()?,
            Some(v) => v.as_u64()?,
        };
        if reclaim_b > 0 || (n > 0 && t != "Images") {
            total += reclaim_b;
            count += n;
            let name = trf("Docker {type} [Đang chiếm: {size} | Có thể dọn: {reclaim}]", &[("type", &t), ("size", &size), ("reclaim", &reclaim)]);
            items.push((name, reclaim_b));
        }
    }
    Some((total, count, items))
}

/// Rác Docker dọn được. Chưa cài: rỗng; cài mà chưa chạy: Down
pub fn info() -> Result<Info, Down> {
    match run(&["system", "df", "--format", "{{json .}}"], 20) {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok((0, 0, Vec::new())),
        Ok((true, out)) => Ok(parse(&out).unwrap_or((0, 0, Vec::new()))),
        _ => Err(Down),
    }
}

/// Volume có tên (thường là DB) không xoá; build cache không dùng thì xoá hết. Trả số byte giảm
pub fn prune() -> Option<u64> {
    let before = info().ok()?.0;
    for args in [&["system", "prune", "--volumes", "-f"][..], &["builder", "prune", "-af"]] {
        run(args, 900).ok()?;
    }
    Some(before.saturating_sub(info().ok()?.0))
}

fn vhdx() -> String {
    join(&env("LOCALAPPDATA"), &["Docker", "wsl", "disk", "docker_data.vhdx"])
}

pub fn has_vhdx() -> bool {
    IS_WIN && std::path::Path::new(&vhdx()).exists()
}

pub fn ask_compact(ui: &AppWindow, then: impl FnOnce() + 'static) {
    let ask = Ask {
        title: tr("Thu nhỏ ổ ảo Docker?"),
        body: tr("Docker Desktop và WSL sẽ bị tắt trong lúc thu nhỏ. Có thể mất khoảng 3-5 phút."),
        ok: tr("Thu nhỏ"),
        ..Default::default()
    };
    let w = ui.as_weak();
    util::confirm(ui, ask, move |ok| {
        if let (true, Some(ui)) = (ok, w.upgrade()) {
            compact(&ui);
        }
        then();
    });
}

fn vhdx_len() -> u64 {
    std::fs::metadata(vhdx()).map(|m| m.len()).unwrap_or(0)
}

/// Chạy ngầm, xin quyền admin qua UAC, đợi xong; false khi từ chối hoặc lỗi
#[cfg(windows)]
fn run_compact() -> bool {
    use std::os::windows::process::CommandExt;
    let ps1 = std::env::temp_dir().join("kleaner_compact_docker.ps1");
    if std::fs::write(&ps1, include_str!("compact_docker.ps1")).is_err() {
        return false;
    }
    let file = ps1.to_string_lossy().replace('\'', "''");
    let cmd = format!(
        "Start-Process -FilePath powershell -ArgumentList '-NoProfile','-ExecutionPolicy','Bypass','-WindowStyle','Hidden','-File','\"{file}\"' -Verb RunAs -WindowStyle Hidden -Wait"
    );
    Command::new("powershell")
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &cmd])
        .creation_flags(0x0800_0000)
        .status()
        .is_ok_and(|s| s.success())
}

#[cfg(not(windows))]
fn run_compact() -> bool {
    false
}

thread_local!(static TICK: std::cell::RefCell<Option<Timer>> = const { std::cell::RefCell::new(None) });

pub fn compact(ui: &AppWindow) {
    let before = vhdx_len();
    util::work_start(ui, before, false, || {});
    let g = ui.global::<Work>();
    g.set_spin(true);
    util::work_step(ui, 0.001, tr("Đang thu nhỏ ổ ảo Docker, có thể mất khoảng 3-5 phút..."));
    let w = ui.as_weak();
    let t = Timer::default();
    t.start(TimerMode::Repeated, Duration::from_secs(1), {
        let w = w.clone();
        move || {
            if let Some(ui) = w.upgrade() {
                let g = ui.global::<Work>();
                let r = g.get_ratio();
                g.set_ratio((r + 0.003).min(0.95));
            }
        }
    });
    TICK.with(|c| *c.borrow_mut() = Some(t));
    util::bg(run_compact, move |ok| {
        TICK.with(|c| c.borrow_mut().take());
        let Some(ui) = w.upgrade() else { return };
        ui.global::<Work>().set_ratio(1.0);
        let note = if ok { tr("Đã thu nhỏ ổ ảo Docker") } else { tr("Không thu nhỏ được: chưa cấp quyền hoặc Docker đang bận") };
        let freed = before.saturating_sub(vhdx_len());
        Timer::single_shot(Duration::from_millis(700), move || {
            if let Some(ui) = w.upgrade() {
                util::work_done(&ui, freed, note);
            }
        });
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        assert_eq!(parse_size("1.5GB"), Some(1_500_000_000));
        assert_eq!(parse_size("512kB"), Some(512_000));
        assert_eq!(parse_size("0B"), Some(0));
        assert_eq!(parse_size("junk"), Some(0));
        let out = "{\"Type\":\"Images\",\"TotalCount\":\"3\",\"Size\":\"2GB\",\"Reclaimable\":\"1GB (50%)\"}\n\
                   {\"Type\":\"Containers\",\"TotalCount\":\"2\",\"Size\":\"0B\",\"Reclaimable\":\"0B (0%)\"}\n\
                   {\"Type\":\"Build Cache\",\"TotalCount\":\"0\",\"Size\":\"0B\",\"Reclaimable\":\"0B\"}";
        let (total, count, items) = parse(out).unwrap();
        assert_eq!((total, count, items.len()), (1_000_000_000, 5, 2));
    }
}
