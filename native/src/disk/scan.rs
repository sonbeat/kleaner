// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::path::Path;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering::Relaxed};

pub const SEP: char = std::path::MAIN_SEPARATOR;
pub const KEEP_MIN: u64 = 50 << 20;
const TOP_FILES: usize = 400;
#[cfg(windows)]
const SKIP_ATTR: u32 = 0x400 | 0x1000 | 0x40000 | 0x400000;

/// Tiến độ quét, 0..1000 (‰)
pub static PROGRESS: AtomicU32 = AtomicU32::new(0);

pub type Progress<'a> = &'a (dyn Fn(&str, u64) + Sync);

#[derive(Default, Serialize, Deserialize)]
pub struct DiskTree {
    pub root: String,
    pub sizes: HashMap<String, u64>,
    pub kids: HashMap<String, Vec<String>>,
    pub files_here: HashMap<String, u64>,
    pub big_files: Vec<(u64, String, i64)>,
    pub used: u64,
    pub scanned: u64,
}

pub fn dirname(p: &str) -> String {
    Path::new(p).parent().map(|x| x.to_string_lossy().into_owned()).unwrap_or_else(|| p.to_string())
}

pub fn basename(p: &str) -> String {
    Path::new(p.trim_end_matches(['\\', '/'])).file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_default()
}

pub fn under(p: &str, d: &str) -> bool {
    p.len() > d.len() && p.starts_with(d) && p[d.len()..].starts_with(SEP)
}

pub fn attrs(md: &std::fs::Metadata) -> u32 {
    #[cfg(windows)]
    {
        std::os::windows::fs::MetadataExt::file_attributes(md)
    }
    #[cfg(not(windows))]
    {
        let _ = md;
        0
    }
}

pub fn mtime(md: &std::fs::Metadata) -> i64 {
    md.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map_or(0, |d| d.as_secs() as i64)
}

struct Walk<'a> {
    root: &'a str,
    keep_min: u64,
    stop: &'a AtomicBool,
    progress: Progress<'a>,
    count: AtomicU64,
    bytes: AtomicU64,
    hint: u64,
    floor: AtomicU64,
    heap: Mutex<BinaryHeap<Reverse<(u64, String, i64)>>>,
    out: Mutex<DiskTree>,
    #[cfg(unix)]
    links: Mutex<std::collections::HashSet<(u64, u64)>>,
}

impl Walk<'_> {
    fn offer(&self, sz: u64, path: &Path, m: i64) {
        let f = self.floor.load(Relaxed);
        if f > 0 && sz <= f {
            return;
        }
        let mut h = self.heap.lock().unwrap();
        if h.len() < TOP_FILES {
            h.push(Reverse((sz, path.to_string_lossy().into_owned(), m)));
        } else if h.peek().is_some_and(|x| sz > x.0.0) {
            h.pop();
            h.push(Reverse((sz, path.to_string_lossy().into_owned(), m)));
        }
        if h.len() == TOP_FILES {
            self.floor.store(h.peek().map_or(0, |x| x.0.0), Relaxed);
        }
    }

    fn walk(&self, path: &Path) -> u64 {
        let mut own = 0;
        let mut dirs = Vec::new();
        let ps = path.to_string_lossy();
        if let Ok(rd) = std::fs::read_dir(path) {
            for e in rd.flatten() {
                if self.stop.load(Relaxed) {
                    break;
                }
                let Ok(md) = e.metadata() else { continue };
                let ft = md.file_type();
                if ft.is_symlink() {
                    continue;
                }
                if ft.is_dir() {
                    if attrs(&md) & 0x400 == 0 {
                        dirs.push(e.path());
                    }
                    continue;
                }
                #[cfg(windows)]
                if attrs(&md) & SKIP_ATTR != 0 {
                    continue;
                }
                #[cfg(unix)]
                {
                    use std::os::unix::fs::MetadataExt;
                    if md.nlink() > 1 && !self.links.lock().unwrap().insert((md.dev(), md.ino())) {
                        continue;
                    }
                }
                let sz = crate::util::disk_bytes(&md);
                own += sz;
                self.bytes.fetch_add(sz, Relaxed);
                self.offer(sz, &e.path(), mtime(&md));
                let c = self.count.fetch_add(1, Relaxed) + 1;
                if c % 5000 == 0 {
                    if self.hint > 0 {
                        PROGRESS.store((self.bytes.load(Relaxed).saturating_mul(1000) / self.hint).min(990) as u32, Relaxed);
                    }
                    (self.progress)(&ps, c);
                }
            }
        }
        let mut subs: Vec<(String, u64)> = dirs
            .into_par_iter()
            .filter(|_| !self.stop.load(Relaxed))
            .map(|d| {
                let s = self.walk(&d);
                (d.to_string_lossy().into_owned(), s)
            })
            .collect();
        let total = own + subs.iter().map(|x| x.1).sum::<u64>();
        subs.retain(|x| x.1 >= self.keep_min);
        subs.sort_by(|a, b| b.1.cmp(&a.1));
        if total >= self.keep_min || ps == self.root || !subs.is_empty() {
            let mut t = self.out.lock().unwrap();
            if total >= self.keep_min || ps == self.root {
                t.sizes.insert(ps.to_string(), total);
                t.files_here.insert(ps.to_string(), own);
            }
            if !subs.is_empty() {
                t.kids.insert(ps.to_string(), subs.into_iter().map(|x| x.0).collect());
            }
        }
        total
    }
}

// ponytail: song song tối đa 8 luồng, ổ HDD nên dùng Tăng tốc (MFT)
pub fn scan_disk(root: &str, progress: Progress, stop: &AtomicBool) -> DiskTree {
    scan_with(root, progress, stop, KEEP_MIN)
}

pub fn scan_with(root: &str, progress: Progress, stop: &AtomicBool, keep_min: u64) -> DiskTree {
    let w = Walk {
        root,
        keep_min,
        stop,
        progress,
        count: AtomicU64::new(0),
        bytes: AtomicU64::new(0),
        hint: disk_usage(root).map_or(0, |u| u.1),
        floor: AtomicU64::new(0),
        heap: Mutex::new(BinaryHeap::new()),
        out: Mutex::new(DiskTree { root: root.to_string(), ..Default::default() }),
        #[cfg(unix)]
        links: Mutex::new(Default::default()),
    };
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).min(8);
    let scanned = match rayon::ThreadPoolBuilder::new().num_threads(threads).stack_size(64 << 20).build() {
        Ok(pool) => pool.install(|| w.walk(Path::new(root))),
        Err(_) => w.walk(Path::new(root)),
    };
    let mut t = w.out.into_inner().unwrap();
    t.scanned = scanned;
    t.used = disk_usage(root).map_or(scanned, |u| u.1);
    let mut big: Vec<_> = w.heap.into_inner().unwrap().into_iter().map(|x| x.0).collect();
    big.sort_by(|a, b| b.cmp(a));
    t.big_files = big;
    t
}

pub fn system_drive() -> String {
    if cfg!(windows) {
        std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into()) + "\\"
    } else {
        "/".into()
    }
}

#[cfg(windows)]
pub fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}

#[cfg(windows)]
pub fn fs_name(root: &str) -> Option<String> {
    use windows_sys::Win32::Storage::FileSystem::GetVolumeInformationW;
    let mut fs = [0u16; 32];
    let r = wide(root);
    let (s, n) = (std::ptr::null_mut(), std::ptr::null_mut());
    let ok = unsafe { GetVolumeInformationW(r.as_ptr(), s, 0, n, n, n, fs.as_mut_ptr(), 32) };
    (ok != 0).then(|| String::from_utf16_lossy(&fs[..fs.iter().position(|&c| c == 0).unwrap_or(0)]))
}

/// Ổ quay NTFS (HDD): Windows báo có độ trễ tìm kiếm
#[cfg(windows)]
pub fn is_hdd(root: &str) -> bool {
    use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
    use windows_sys::Win32::System::IO::DeviceIoControl;
    use windows_sys::Win32::System::Ioctl::*;
    let Ok(f) = std::fs::OpenOptions::new().access_mode(0).open(format!("\\\\.\\{}", &root[..2])) else { return false };
    let q = STORAGE_PROPERTY_QUERY { PropertyId: StorageDeviceSeekPenaltyProperty, QueryType: PropertyStandardQuery, AdditionalParameters: [0] };
    let mut d = DEVICE_SEEK_PENALTY_DESCRIPTOR::default();
    let mut n = 0u32;
    let (qp, dp) = (&q as *const _ as *const core::ffi::c_void, &mut d as *mut _ as *mut core::ffi::c_void);
    let ok = unsafe { DeviceIoControl(f.as_raw_handle() as _, IOCTL_STORAGE_QUERY_PROPERTY, qp, size_of_val(&q) as u32, dp, size_of_val(&d) as u32, &mut n, std::ptr::null_mut()) };
    ok != 0 && d.IncursSeekPenalty != 0 && fs_name(root).as_deref() == Some("NTFS")
}

#[cfg(not(windows))]
pub fn is_hdd(_: &str) -> bool {
    false
}

pub fn drives() -> Vec<String> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetLogicalDrives};
        let mask = unsafe { GetLogicalDrives() };
        (0..26u8)
            .filter(|i| mask >> i & 1 == 1)
            .map(|i| format!("{}:\\", (b'A' + i) as char))
            .filter(|r| unsafe { GetDriveTypeW(wide(r).as_ptr()) } == 3)
            .filter(|r| fs_name(r).is_some_and(|f| ["NTFS", "ReFS", "exFAT"].contains(&f.as_str())))
            .collect()
    }
    #[cfg(not(windows))]
    vec![crate::util::home().to_string_lossy().into_owned()]
}

/// (tổng, đã dùng, trống) như shutil.disk_usage
pub fn disk_usage(p: &str) -> Option<(u64, u64, u64)> {
    #[cfg(windows)]
    {
        use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
        let (mut a, mut t, mut f) = (0u64, 0u64, 0u64);
        let ok = unsafe { GetDiskFreeSpaceExW(wide(p).as_ptr(), &mut a, &mut t, &mut f) };
        (ok != 0).then_some((t, t.saturating_sub(f), f))
    }
    #[cfg(unix)]
    {
        let c = std::ffi::CString::new(p).ok()?;
        let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
        if unsafe { libc::statvfs(c.as_ptr(), &mut s) } != 0 {
            return None;
        }
        let k = s.f_frsize as u64;
        Some((s.f_blocks as u64 * k, (s.f_blocks - s.f_bfree) as u64 * k, s.f_bavail as u64 * k))
    }
}

pub fn local_date(ts: i64) -> String {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::Foundation::{FILETIME, SYSTEMTIME};
        use windows_sys::Win32::Storage::FileSystem::FileTimeToLocalFileTime;
        use windows_sys::Win32::System::Time::FileTimeToSystemTime;
        let v = ((ts.max(0) + 11_644_473_600) as u64) * 10_000_000;
        let ft = FILETIME { dwLowDateTime: v as u32, dwHighDateTime: (v >> 32) as u32 };
        let mut lft: FILETIME = std::mem::zeroed();
        let mut st: SYSTEMTIME = std::mem::zeroed();
        FileTimeToLocalFileTime(&ft, &mut lft);
        FileTimeToSystemTime(&lft, &mut st);
        format!("{:02}/{:02}/{}", st.wDay, st.wMonth, st.wYear)
    }
    #[cfg(unix)]
    unsafe {
        let t: libc::time_t = ts as _;
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&t, &mut tm);
        format!("{:02}/{:02}/{}", tm.tm_mday, tm.tm_mon + 1, tm.tm_year + 1900)
    }
}

pub fn short(p: &str) -> String {
    let h = crate::util::home().to_string_lossy().into_owned();
    let n = h.len();
    if !h.is_empty() && p.len() >= n && p.is_char_boundary(n) && p[..n].to_lowercase() == h.to_lowercase() {
        format!("~{}", &p[n..])
    } else {
        p.to_string()
    }
}

/// Cập nhật cây sau khi xoá path: bỏ nhánh, trừ dung lượng các thư mục cha
pub fn forget(t: &mut DiskTree, path: &str) {
    let is_file = !t.sizes.contains_key(path);
    let size = t
        .sizes
        .get(path)
        .copied()
        .filter(|&s| s > 0)
        .or_else(|| t.big_files.iter().find(|f| f.1 == path).map(|f| f.0))
        .unwrap_or(0);
    let gone = |k: &String| k == path || under(k, path);
    t.sizes.retain(|k, _| !gone(k));
    t.kids.retain(|k, _| !gone(k));
    t.files_here.retain(|k, _| !gone(k));
    t.big_files.retain(|f| !gone(&f.1));
    for v in t.kids.values_mut() {
        v.retain(|x| x != path);
    }
    if is_file {
        if let Some(x) = t.files_here.get_mut(&dirname(path)) {
            *x = x.saturating_sub(size);
        }
    }
    let mut d = path.to_string();
    while d != t.root {
        let nd = dirname(&d);
        if nd == d {
            break;
        }
        d = nd;
        if let Some(x) = t.sizes.get_mut(&d) {
            *x = x.saturating_sub(size);
        }
    }
    t.scanned = t.scanned.saturating_sub(size);
    t.used = t.used.saturating_sub(size);
}
