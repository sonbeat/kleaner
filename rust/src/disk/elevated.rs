// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
//! Tiến trình phụ có quyền admin: app chính giữ nguyên, chỉ hỏi UAC một lần mỗi phiên.
//! Tiến trình phụ chỉ nhận lệnh chỉ-đọc dạng JSON theo dòng (quét MFT một ổ), không nhận lệnh tuỳ ý.
use super::{mft, scan};
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

struct Conn {
    lines: BufReader<TcpStream>,
    out: TcpStream,
}

static CONN: Mutex<Option<Conn>> = Mutex::new(None);
static CANCEL: Mutex<Option<TcpStream>> = Mutex::new(None);
static READY: AtomicBool = AtomicBool::new(false);

fn send(s: &mut TcpStream, m: &Value) -> std::io::Result<()> {
    s.write_all(format!("{m}\n").as_bytes())
}

// ponytail: khoá SipHash ngẫu nhiên của std làm token, đủ cho cổng 127.0.0.1
fn token() -> String {
    use std::hash::{BuildHasher, Hasher};
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_nanos();
    (0..2u8)
        .map(|i| {
            let mut h = std::collections::hash_map::RandomState::new().build_hasher();
            h.write_u8(i);
            h.write_u128(t);
            format!("{:016x}", h.finish())
        })
        .collect()
}

fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0, |x, (p, q)| x | (p ^ q)) == 0
}

pub fn ready() -> bool {
    READY.load(Relaxed)
}

/// Mở tiến trình phụ (UAC) rồi chờ nó kết nối lại, tối đa 60 giây
pub fn start() -> bool {
    if ready() {
        return true;
    }
    let Ok(srv) = TcpListener::bind("127.0.0.1:0") else { return false };
    let (Ok(addr), Ok(())) = (srv.local_addr(), srv.set_nonblocking(true)) else { return false };
    let tok = token();
    if !crate::util::relaunch_as_admin(&format!("--helper {} {tok}", addr.port())) {
        return false;
    }
    let end = Instant::now() + Duration::from_secs(60);
    while Instant::now() < end {
        match srv.accept() {
            Ok((c, _)) => {
                let _ = c.set_nonblocking(false);
                let _ = c.set_read_timeout(Some(Duration::from_secs(10)));
                let (Ok(r), Ok(w), Ok(k)) = (c.try_clone(), c.try_clone(), c.try_clone()) else { continue };
                let mut lines = BufReader::new(r);
                let mut first = String::new();
                if lines.read_line(&mut first).is_ok() && same(first.trim(), &tok) {
                    let _ = c.set_read_timeout(None);
                    *CONN.lock().unwrap() = Some(Conn { lines, out: w });
                    *CANCEL.lock().unwrap() = Some(k);
                    READY.store(true, Relaxed);
                    return true;
                }
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => std::thread::sleep(Duration::from_millis(50)),
            Err(_) => return false,
        }
    }
    false
}

// ponytail: một lệnh một lúc, cần song song thì gắn id cho từng lệnh
pub fn call(req: &Value, progress: scan::Progress) -> Value {
    let mut g = CONN.lock().unwrap();
    if let Some(c) = g.as_mut() {
        if send(&mut c.out, req).is_ok() {
            let mut line = String::new();
            while c.lines.read_line(&mut line).is_ok_and(|n| n > 0) {
                let Ok(m) = serde_json::from_str::<Value>(&line) else { break };
                line.clear();
                if m["t"] != "progress" {
                    return m;
                }
                progress(m["path"].as_str().unwrap_or(""), m["n"].as_u64().unwrap_or(0));
            }
        }
    }
    *g = None;
    *CANCEL.lock().unwrap() = None;
    READY.store(false, Relaxed);
    json!({"t": "error"})
}

pub fn cancel() {
    if let Some(s) = CANCEL.lock().unwrap().as_mut() {
        let _ = send(s, &json!({"cmd": "cancel"}));
    }
}

pub fn close() {
    READY.store(false, Relaxed);
    if let Some(s) = CANCEL.lock().unwrap().take() {
        let _ = s.shutdown(std::net::Shutdown::Both);
    }
    if let Ok(mut g) = CONN.try_lock() {
        *g = None;
    }
}

/// Chạy trong tiến trình admin. Thoát khi app chính đóng kết nối
pub fn serve(port: u16, tok: &str) -> i32 {
    let Ok(mut sock) = TcpStream::connect(("127.0.0.1", port)) else { return 1 };
    let (Ok(r), Ok(pw)) = (sock.try_clone(), sock.try_clone()) else { return 1 };
    if sock.write_all(format!("{tok}\n").as_bytes()).is_err() {
        return 1;
    }
    let stop = Arc::new(AtomicBool::new(false));
    let (tx, rx) = std::sync::mpsc::channel::<Value>();
    let st = stop.clone();
    std::thread::spawn(move || {
        for line in BufReader::new(r).lines() {
            let Ok(m) = line.map(|l| serde_json::from_str::<Value>(&l).unwrap_or_default()) else { break };
            if m["cmd"] == "cancel" {
                st.store(true, Relaxed);
            } else if tx.send(m).is_err() {
                break;
            }
        }
        st.store(true, Relaxed);
    });
    let pw = Mutex::new((pw, Instant::now() - Duration::from_secs(1)));
    let progress = |path: &str, n: u64| {
        let mut g = pw.lock().unwrap();
        if g.1.elapsed() > Duration::from_millis(150) {
            g.1 = Instant::now();
            let _ = send(&mut g.0, &json!({"t": "progress", "path": path, "n": n}));
        }
    };
    while let Ok(m) = rx.recv() {
        stop.store(false, Relaxed);
        let root = m["root"].as_str().unwrap_or("");
        let out = if m["cmd"] == "scan" && scan::drives().iter().any(|d| d == root) && mft::supported(root) {
            match mft::scan_mft(root, &progress, &stop) {
                Ok(t) => json!({"t": "done", "tree": t}),
                Err(e) if e.kind() == std::io::ErrorKind::Interrupted => json!({"t": "stopped"}),
                Err(_) => json!({"t": "error"}),
            }
        } else {
            json!({"t": "error"})
        };
        if send(&mut sock, &out).is_err() {
            break;
        }
    }
    0
}
