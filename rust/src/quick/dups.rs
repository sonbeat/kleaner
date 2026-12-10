// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
//! File trùng: cùng dung lượng → cùng mẫu băm → cùng SHA-256. Chỉ xoá bản lộn xộn
//! (ngay trong Downloads/Desktop, hoặc tên "x (1)", "x - Copy"); trước khi xoá so lại từng byte.
use super::rules::{Item, base_name, file_key};
use super::safety::norm;
use crate::util::{IS_WIN, home, trf};
use regex::Regex;
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::fs::{self, File};
use std::hash::Hash;
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::time::UNIX_EPOCH;

pub const MIN_SIZE: u64 = 1024 * 1024;
const PERSONAL: [&str; 7] = ["Desktop", "Documents", "Downloads", "Pictures", "Music", "Videos", "Movies"];
const SKIP_DIRS: [&str; 7] = ["node_modules", "target", "venv", "__pycache__", "site-packages", "build", "dist"];
const SKIP_ATTR: u32 = 0x400 | 0x1000 | 0x40000 | 0x400000;
const SAMPLE: u64 = 64 * 1024;
const TEMP_EXT: [&str; 6] = [".tmp", ".temp", ".part", ".partial", ".crdownload", ".download"];
const SEP: char = if IS_WIN { '\\' } else { '/' };
static COPY_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(\s*\(\d+\)|\s*-\s*(copy|bản sao)(\s*\(\d+\))?)$").unwrap());

pub fn bases() -> Vec<PathBuf> {
    PERSONAL.iter().map(|d| home().join(d)).filter(|p| p.is_dir()).collect()
}

pub fn in_bases(path: &str, bases: &[PathBuf]) -> bool {
    let n = norm(path);
    bases.iter().any(|b| n.starts_with(&format!("{}{SEP}", norm(&b.to_string_lossy()))))
}

#[cfg(windows)]
fn attrs(m: &fs::Metadata) -> u32 {
    std::os::windows::fs::MetadataExt::file_attributes(m)
}

#[cfg(not(windows))]
fn attrs(_: &fs::Metadata) -> u32 {
    0
}

fn mtime(m: &fs::Metadata) -> f64 {
    m.modified().ok().and_then(|t| t.duration_since(UNIX_EPOCH).ok()).map_or(0.0, |d| d.as_secs_f64())
}

fn walk(base: &Path, out: &mut Vec<(u64, String, f64)>) {
    let mut stack = vec![base.to_path_buf()];
    while let Some(d) = stack.pop() {
        let Ok(rd) = fs::read_dir(&d) else { continue };
        let entries: Vec<_> = rd.flatten().collect();
        if entries.iter().any(|e| e.file_name() == ".git") {
            continue; // repo code: file trùng là bình thường
        }
        for e in entries {
            let Ok(m) = e.metadata() else { continue };
            if attrs(&m) & SKIP_ATTR != 0 {
                continue;
            }
            let name = e.file_name().to_string_lossy().into_owned();
            if m.is_dir() {
                if !SKIP_DIRS.contains(&name.as_str()) && !name.starts_with('.') {
                    stack.push(e.path());
                }
            } else if m.len() >= MIN_SIZE && !TEMP_EXT.iter().any(|x| name.to_lowercase().ends_with(x)) {
                out.push((m.len(), e.path().to_string_lossy().into_owned(), mtime(&m)));
            }
        }
    }
}

fn loose(path: &str) -> bool {
    let d = norm(Path::new(path).parent().map(|p| p.to_string_lossy()).unwrap_or_default().as_ref());
    let h = home();
    [h.join("Downloads"), h.join("Desktop")].iter().any(|x| norm(&x.to_string_lossy()) == d)
}

fn is_copy(path: &str) -> bool {
    let stem = Path::new(base_name(path)).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    COPY_RE.is_match(&stem)
}

fn sample(path: &str, size: u64) -> io::Result<Vec<u8>> {
    let mut f = File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = Vec::with_capacity(SAMPLE as usize);
    for off in [0, size / 2, size.saturating_sub(SAMPLE)] {
        f.seek(SeekFrom::Start(off))?;
        buf.clear();
        (&mut f).take(SAMPLE).read_to_end(&mut buf)?;
        h.update(&buf);
    }
    Ok(h.finalize().to_vec())
}

fn sha(path: &str) -> io::Result<Vec<u8>> {
    let mut f = File::open(path)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            return Ok(h.finalize().to_vec());
        }
        h.update(&buf[..n]);
    }
}

type Cand = (f64, usize, String);

fn split<K: Hash + Eq>(group: Vec<Cand>, key: impl Fn(&str) -> io::Result<K>) -> Vec<Vec<Cand>> {
    let mut out: HashMap<K, Vec<Cand>> = HashMap::new();
    for t in group {
        if let Ok(k) = key(&t.2) {
            out.entry(k).or_default().push(t);
        }
    }
    out.into_values().filter(|g| g.len() > 1).collect()
}

pub fn find(bases: &[PathBuf]) -> Vec<Item> {
    let mut files = Vec::new();
    for b in bases {
        walk(b, &mut files);
    }
    let mut by_size: HashMap<u64, Vec<(String, f64)>> = HashMap::new();
    for (size, p, m) in files {
        by_size.entry(size).or_default().push((p, m));
    }
    let mut items = Vec::new();
    for (size, group) in by_size.into_iter().filter(|g| g.1.len() > 1) {
        let mut seen = HashSet::new();
        let cands: Vec<Cand> = group
            .into_iter()
            .filter(|(p, _)| file_key(Path::new(p)).is_some_and(|k| seen.insert(k)))
            .map(|(p, m)| (m, p.chars().count(), p))
            .collect();
        for g in split(cands, |p| sample(p, size)) {
            for mut same in split(g, sha) {
                same.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
                let paths: Vec<String> = same.into_iter().map(|t| t.2).collect();
                let mut drop: Vec<&String> = paths.iter().filter(|p| loose(p) || is_copy(p)).collect();
                let keep = match paths.iter().find(|p| !drop.contains(p)) {
                    Some(k) => k.clone(),
                    None => drop.remove(drop.iter().position(|p| !is_copy(p)).unwrap_or(0)).clone(),
                };
                for p in drop {
                    let name = trf("{path}   ← trùng {keep}", &[("path", p), ("keep", &base_name(&keep))]);
                    items.push(Item { path: p.clone(), size, is_dir: false, name, keep: keep.clone() });
                }
            }
        }
    }
    items
}

fn equal(a: &str, b: &str) -> io::Result<bool> {
    let (mut fa, mut fb) = (File::open(a)?, File::open(b)?);
    if fa.metadata()?.len() != fb.metadata()?.len() {
        return Ok(false);
    }
    let (mut ba, mut bb) = (vec![0u8; 1 << 16], vec![0u8; 1 << 16]);
    loop {
        let n = fa.read(&mut ba)?;
        if n == 0 {
            return Ok(true);
        }
        fb.read_exact(&mut bb[..n])?;
        if ba[..n] != bb[..n] {
            return Ok(false);
        }
    }
}

/// Cleaner so lại từng byte với bản giữ, khác thì bỏ qua
pub fn same(it: &Item, bases: &[PathBuf]) -> bool {
    !it.keep.is_empty()
        && it.keep != it.path
        && in_bases(&it.path, bases)
        && Path::new(&it.path).is_file()
        && Path::new(&it.keep).is_file()
        && equal(&it.path, &it.keep).unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn noise(n: usize) -> Vec<u8> {
        let mut x = std::time::SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_nanos() as u64 | 1;
        (0..n)
            .map(|_| {
                x ^= x << 13;
                x ^= x >> 7;
                x ^= x << 17;
                x as u8
            })
            .collect()
    }

    fn flip(d: &[u8], i: usize) -> Vec<u8> {
        let mut v = d.to_vec();
        v[i] ^= 0xFF;
        v
    }

    fn names(dir: &Path) -> Vec<String> {
        let mut v: Vec<String> = fs::read_dir(dir).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        v.sort();
        v
    }

    #[test]
    fn selfcheck() {
        let tmp = std::env::temp_dir().join(format!("kleaner-dup-{}", std::process::id()));
        let proj = tmp.join("proj");
        fs::create_dir_all(&proj).unwrap();
        let data = noise(2 * MIN_SIZE as usize);
        let rev: Vec<u8> = data.iter().rev().copied().collect();
        let w = |n: &str, d: &[u8]| fs::write(proj.join(n), d).unwrap();
        w("a.bin", &data);
        w("a (1).bin", &data);
        w("b - Copy.bin", &data);
        w("diff.bin", &flip(&data, data.len() - 1));
        w("mid (1).bin", &flip(&data, 200_000));
        w("c.wav", &rev);
        w("c (2).wav", &rev);
        let bases = vec![tmp.clone()];
        let found = find(&bases);
        let mut got: Vec<&str> = found.iter().map(|i| base_name(&i.path)).collect();
        got.sort();
        assert_eq!(got, ["a (1).bin", "b - Copy.bin", "c (2).wav"]);
        w("c (2).wav", &flip(&rev, rev.len() - 1));
        let (mut del, mut skip) = (0, 0);
        for it in &found {
            if same(it, &bases) && fs::remove_file(&it.path).is_ok() {
                del += 1;
            } else {
                skip += 1;
            }
        }
        assert_eq!(names(&proj), ["a.bin", "c (2).wav", "c.wav", "diff.bin", "mid (1).bin"]);
        assert_eq!((del, skip), (2, 1));
        assert!(is_copy("x - Bản sao (2).mp4") && is_copy("x (3).zip") && !is_copy("x.zip"));
        fs::remove_dir_all(&tmp).unwrap();
    }
}
