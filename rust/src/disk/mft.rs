// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
//! Quét kiểu WizTree: đọc thẳng bảng MFT của ổ NTFS. Cần quyền admin.
use super::scan::{DiskTree, Progress};
use std::io;
use std::sync::atomic::AtomicBool;

/// Chỉ gốc ổ NTFS (C:\), không phải thư mục con
pub fn supported(root: &str) -> bool {
    #[cfg(windows)]
    {
        root.trim_end_matches('\\').len() == 2 && crate::util::is_admin() && super::scan::fs_name(&format!("{}\\", &root[..2])).as_deref() == Some("NTFS")
    }
    #[cfg(not(windows))]
    {
        let _ = root;
        false
    }
}

#[cfg(not(windows))]
pub fn scan_mft(_: &str, _: Progress, _: &AtomicBool) -> io::Result<DiskTree> {
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(windows)]
pub fn scan_mft(root: &str, progress: Progress, stop: &AtomicBool) -> io::Result<DiskTree> {
    win::scan(&format!("{}\\", &root[..2]), progress, stop, super::scan::KEEP_MIN, 400)
}

#[cfg(windows)]
mod win {
    use super::*;
    use std::collections::{BinaryHeap, HashMap};
    use std::cmp::Reverse;
    use std::fs::File;
    use std::io::{Read, Seek, SeekFrom};
    use std::sync::atomic::Ordering::Relaxed;
    use super::super::scan::BIG_MIN;

    const REF: u64 = (1 << 48) - 1;
    const ROOT: usize = 5;
    const EPOCH: i64 = 11_644_473_600;
    const CLOUD: u32 = 0x1000 | 0x400000;
    const REPARSE: u32 = 0x400;

    fn bad() -> io::Error {
        io::Error::new(io::ErrorKind::InvalidData, "MFT")
    }
    fn u16_(b: &[u8], o: usize) -> io::Result<u16> {
        b.get(o..o + 2).map(|x| u16::from_le_bytes([x[0], x[1]])).ok_or_else(bad)
    }
    fn u32_(b: &[u8], o: usize) -> io::Result<u32> {
        b.get(o..o + 4).map(|x| u32::from_le_bytes(x.try_into().unwrap())).ok_or_else(bad)
    }
    fn u64_(b: &[u8], o: usize) -> io::Result<u64> {
        b.get(o..o + 8).map(|x| u64::from_le_bytes(x.try_into().unwrap())).ok_or_else(bad)
    }
    fn byte(b: &[u8], o: usize) -> io::Result<u8> {
        b.get(o).copied().ok_or_else(bad)
    }

    fn read_full(f: &mut File, n: usize) -> io::Result<Vec<u8>> {
        let mut buf = vec![0u8; n];
        let mut got = 0;
        while got < n {
            match f.read(&mut buf[got..])? {
                0 => break,
                k => got += k,
            }
        }
        buf.truncate(got);
        Ok(buf)
    }

    fn runs(b: &[u8], mut p: usize) -> io::Result<Vec<(i64, u64)>> {
        let (mut out, mut lcn) = (Vec::new(), 0i64);
        while byte(b, p)? != 0 {
            let (nl, no) = ((b[p] & 0xF) as usize, (b[p] >> 4) as usize);
            let len = b.get(p + 1..p + 1 + nl).ok_or_else(bad)?;
            let off = b.get(p + 1 + nl..p + 1 + nl + no).ok_or_else(bad)?;
            let n = len.iter().rev().fold(0u64, |a, &x| a << 8 | x as u64);
            let mut d = off.iter().rev().fold(0i64, |a, &x| a << 8 | x as i64);
            if no > 0 && no < 8 && off[no - 1] & 0x80 != 0 {
                d -= 1 << (8 * no);
            }
            lcn += d;
            out.push((lcn, n));
            p += 1 + nl + no;
        }
        Ok(out)
    }

    fn fixup(b: &mut [u8], o: usize, rs: usize) -> io::Result<()> {
        let uo = u16_(b, o + 4)? as usize;
        for k in 1..=rs / 512 {
            let (dst, src) = (o + k * 512 - 2, o + uo + 2 * k);
            if src + 2 > b.len() || dst + 2 > b.len() {
                return Err(bad());
            }
            b.copy_within(src..src + 2, dst);
        }
        Ok(())
    }

    fn attrs(rec: &[u8], rs: usize) -> Vec<(u32, usize)> {
        let mut out = Vec::new();
        let Ok(mut a) = u16_(rec, 0x14).map(|x| x as usize) else { return out };
        while a + 8 <= rs {
            let (Ok(t), Ok(ln)) = (u32_(rec, a), u32_(rec, a + 4)) else { break };
            if t == 0xFFFF_FFFF || ln == 0 {
                break;
            }
            out.push((t, a));
            a += ln as usize;
        }
        out
    }

    fn read_rec(f: &mut File, off: u64, rs: usize, bps: u64) -> io::Result<Vec<u8>> {
        let start = off - off % bps;
        f.seek(SeekFrom::Start(start))?;
        let need = (off - start) as usize + rs;
        let data = read_full(f, need.div_ceil(bps as usize) * bps as usize)?;
        let s = (off - start) as usize;
        let mut rec = data.get(s..s + rs).ok_or_else(bad)?.to_vec();
        fixup(&mut rec, 0, rs)?;
        Ok(rec)
    }

    fn disk_off(runs: &[(i64, u64)], off: u64, cs: u64) -> io::Result<u64> {
        let (vcn, mut acc) = (off / cs, 0u64);
        for &(lcn, n) in runs {
            if vcn < acc + n {
                return Ok((lcn as u64 + vcn - acc) * cs + off % cs);
            }
            acc += n;
        }
        Err(bad())
    }

    fn flat(ext: &HashMap<u64, Vec<(i64, u64)>>) -> Vec<(i64, u64)> {
        let mut k: Vec<_> = ext.keys().copied().collect();
        k.sort();
        k.iter().flat_map(|v| ext[v].iter().copied()).collect()
    }

    /// Các đoạn của $MFT trên đĩa; MFT phân mảnh thì phần sau nằm ở bản ghi phụ
    fn mft_runs(f: &mut File, mft_off: u64, cs: u64, rs: usize, bps: u64) -> io::Result<(Vec<(i64, u64)>, usize)> {
        let rec0 = read_rec(f, mft_off, rs, bps)?;
        let mut ext = HashMap::new();
        let (mut total, mut alist) = (0usize, None);
        for (t, a) in attrs(&rec0, rs) {
            if t == 0x20 {
                alist = Some(a);
            } else if t == 0x80 && byte(&rec0, a + 8)? != 0 {
                let vcn = u64_(&rec0, a + 0x10)?;
                ext.insert(vcn, runs(&rec0, a + u16_(&rec0, a + 0x20)? as usize)?);
                if vcn == 0 {
                    total = (u64_(&rec0, a + 0x38)? / rs as u64) as usize;
                }
            }
        }
        // ponytail: attribute list không thường trú thì bỏ qua
        if let Some(al) = alist.filter(|&al| rec0.get(al + 8) == Some(&0)) {
            let mut v = al + u16_(&rec0, al + 0x14)? as usize;
            let end = v + u32_(&rec0, al + 0x10)? as usize;
            let mut seen = Vec::new();
            while v < end {
                let (t, ln) = (u32_(&rec0, v)?, u16_(&rec0, v + 4)? as usize);
                let r = u64_(&rec0, v + 0x10)? & REF;
                if t == 0x80 && r != 0 && !seen.contains(&r) {
                    seen.push(r);
                    let rec = read_rec(f, disk_off(&flat(&ext), r * rs as u64, cs)?, rs, bps)?;
                    for (t2, a2) in attrs(&rec, rs) {
                        if t2 == 0x80 && byte(&rec, a2 + 8)? != 0 {
                            ext.insert(u64_(&rec, a2 + 0x10)?, runs(&rec, a2 + u16_(&rec, a2 + 0x20)? as usize)?);
                        }
                    }
                }
                if ln == 0 {
                    break;
                }
                v += ln;
            }
        }
        Ok((flat(&ext), total))
    }

    pub struct Recs {
        pub parent: Vec<i64>,
        pub name: Vec<Option<String>>,
        pub size: Vec<u64>,
        pub mtime: Vec<u64>,
        pub attrs: Vec<u32>,
        pub isdir: Vec<bool>,
    }

    fn parse(buf: &mut [u8], o: usize, i: usize, rs: usize, r: &mut Recs) -> io::Result<()> {
        let n = r.parent.len();
        if buf.get(o..o + 4) != Some(b"FILE") {
            return Ok(());
        }
        let flags = u16_(buf, o + 0x16)?;
        if flags & 1 == 0 {
            return Ok(());
        }
        fixup(buf, o, rs)?;
        let base = (u64_(buf, o + 0x20)? & REF) as usize;
        let tgt = if base != 0 { base } else { i };
        if tgt >= n {
            return Ok(());
        }
        if base == 0 && flags & 2 != 0 {
            r.isdir[i] = true;
        }
        let mut a = o + u16_(buf, o + 0x14)? as usize;
        let end = o + (u32_(buf, o + 0x18)? as usize).min(rs);
        while a + 24 <= end {
            let (t, ln) = (u32_(buf, a)?, u32_(buf, a + 4)? as usize);
            if t > 0x80 || ln == 0 {
                break;
            }
            let (nr, nl, vlen, voff) = (byte(buf, a + 8)?, byte(buf, a + 9)?, u32_(buf, a + 0x10)?, u16_(buf, a + 0x14)? as usize);
            if t == 0x10 {
                r.mtime[tgt] = u64_(buf, a + voff + 8)?;
                r.attrs[tgt] = u32_(buf, a + voff + 32)?;
            } else if t == 0x30 && r.name[tgt].is_none() {
                let v = a + voff;
                if byte(buf, v + 0x41)? != 2 {
                    let len = byte(buf, v + 0x40)? as usize;
                    let raw = buf.get(v + 0x42..v + 0x42 + 2 * len).ok_or_else(bad)?;
                    let w: Vec<u16> = raw.chunks_exact(2).map(|c| u16::from_le_bytes([c[0], c[1]])).collect();
                    r.parent[tgt] = (u64_(buf, v)? & REF) as i64;
                    r.name[tgt] = Some(String::from_utf16_lossy(&w));
                }
            } else if t == 0x80 && nl == 0 {
                if nr == 0 {
                    r.size[tgt] += vlen as u64;
                } else if u64_(buf, a + 0x10)? == 0 {
                    r.size[tgt] += u64_(buf, a + 0x30)?;
                }
            }
            a += ln;
        }
        Ok(())
    }

    pub fn scan(root: &str, progress: Progress, stop: &AtomicBool, keep_min: u64, top: usize) -> io::Result<DiskTree> {
        let mut f = File::open(format!("\\\\.\\{}", &root[..2]))?;
        let boot = read_full(&mut f, 512)?;
        let bps = u16_(&boot, 0x0B)? as u64;
        let spc = byte(&boot, 0x0D)? as u64;
        let cs = bps * if spc <= 128 { spc } else { 1 << (256 - spc) };
        let cpr = byte(&boot, 0x40)? as i8;
        let rs = if cpr > 0 { cs as usize * cpr as usize } else { 1usize << -(cpr as i32) };
        if bps == 0 || cs == 0 || rs < 512 {
            return Err(bad());
        }
        let (runs, n) = mft_runs(&mut f, u64_(&boot, 0x30)? * cs, cs, rs, bps)?;
        let mut r = Recs {
            parent: vec![-1; n],
            name: vec![None; n],
            size: vec![0; n],
            mtime: vec![0; n],
            attrs: vec![0; n],
            isdir: vec![false; n],
        };
        let chunk = (rs as u64).max((16 << 20) / cs * cs) as usize;
        let mut idx = 0usize;
        for (lcn, cnt) in runs {
            let mut left = cnt * cs;
            f.seek(SeekFrom::Start(lcn as u64 * cs))?;
            while left > 0 && idx < n {
                if stop.load(Relaxed) {
                    return Err(io::ErrorKind::Interrupted.into());
                }
                let mut buf = read_full(&mut f, chunk.min(left as usize))?;
                if buf.is_empty() {
                    break;
                }
                left = left.saturating_sub(buf.len() as u64);
                let mut o = 0;
                while o + rs <= buf.len() {
                    let i = idx;
                    idx += 1;
                    if i >= n {
                        break;
                    }
                    let _ = parse(&mut buf, o, i, rs, &mut r);
                    o += rs;
                }
                crate::disk::scan::PROGRESS.store(((idx as u64 * 1000) / n as u64).min(990) as u32, std::sync::atomic::Ordering::Relaxed);
                progress(root, idx as u64);
            }
        }
        Ok(build(root, r, keep_min, top))
    }

    fn build(root: &str, r: Recs, keep_min: u64, top: usize) -> DiskTree {
        let n = r.parent.len();
        let mut path: Vec<Option<String>> = vec![None; n];
        if ROOT < n {
            path[ROOT] = Some(root.to_string());
        }
        let dir_path = |path: &mut Vec<Option<String>>, mut i: usize| -> Option<String> {
            let mut chain = Vec::new();
            while path[i].is_none() {
                let p = r.parent[i];
                if i < 24 || !r.isdir[i] || r.attrs[i] & REPARSE != 0 || p < 0 || p as usize >= n || r.name[i].is_none() || chain.len() > 4096 {
                    return None;
                }
                chain.push(i);
                i = p as usize;
            }
            let mut p = path[i].clone()?;
            for &j in chain.iter().rev() {
                p = std::path::Path::new(&p).join(r.name[j].as_deref()?).to_string_lossy().into_owned();
                path[j] = Some(p.clone());
            }
            Some(p)
        };
        let mut own = vec![0u64; n];
        let mut heap: BinaryHeap<Reverse<(u64, usize)>> = BinaryHeap::new();
        for i in 24..n {
            if r.isdir[i] || r.name[i].is_none() || r.attrs[i] & CLOUD != 0 {
                continue;
            }
            let pi = r.parent[i];
            if pi >= 0 && (pi as usize) < n && (path[pi as usize].is_some() || dir_path(&mut path, pi as usize).is_some()) {
                own[pi as usize] += r.size[i];
                if heap.len() < top || r.size[i] >= BIG_MIN || heap.peek().is_some_and(|x| r.size[i] > x.0.0) {
                    heap.push(Reverse((r.size[i], i)));
                    while heap.len() > top && heap.peek().is_some_and(|x| x.0.0 < BIG_MIN) {
                        heap.pop();
                    }
                }
            }
        }
        let mut dirs: Vec<usize> = (0..n).filter(|&i| path[i].is_some() || (r.isdir[i] && dir_path(&mut path, i).is_some())).collect();
        let mut total = own.clone();
        dirs.sort_by_key(|&d| std::cmp::Reverse(path[d].as_ref().map_or(0, |p| p.matches('\\').count())));
        for &d in &dirs {
            if d != ROOT {
                total[r.parent[d] as usize] += total[d];
            }
        }
        let mut t = DiskTree { root: root.to_string(), scanned: total.get(ROOT).copied().unwrap_or(0), ..Default::default() };
        let mut kids: HashMap<usize, Vec<usize>> = HashMap::new();
        for &d in &dirs {
            if total[d] >= keep_min || d == ROOT {
                let p = path[d].clone().unwrap();
                t.sizes.insert(p.clone(), total[d]);
                t.files_here.insert(p, own[d]);
                if d != ROOT {
                    kids.entry(r.parent[d] as usize).or_default().push(d);
                }
            }
        }
        for (p, mut ks) in kids {
            ks.sort_by_key(|&k| std::cmp::Reverse(total[k]));
            if let Some(pp) = &path[p] {
                t.kids.insert(pp.clone(), ks.iter().filter_map(|&k| path[k].clone()).collect());
            }
        }
        let mut big: Vec<(u64, String, i64)> = heap
            .into_iter()
            .filter_map(|Reverse((s, i))| {
                let dir = path[r.parent[i] as usize].as_ref()?;
                let p = std::path::Path::new(dir).join(r.name[i].as_deref()?).to_string_lossy().into_owned();
                Some((s, p, (r.mtime[i] / 10_000_000) as i64 - EPOCH))
            })
            .map(|(s, p, m)| (s, p, m.max(0)))
            .collect();
        big.sort_by(|a, b| b.cmp(a));
        t.big_files = big;
        t.used = super::super::scan::disk_usage(root).map_or(t.scanned, |u| u.1);
        t
    }
}
