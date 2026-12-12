// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
use super::rules::{Found, Item};
use super::safety::join;
use crate::util::{IS_WIN, home, tr};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

pub fn env(k: &str) -> String {
    std::env::var(k).unwrap_or_default()
}

pub fn env_or(k: &str, d: &str) -> String {
    std::env::var(k).unwrap_or_else(|_| d.to_string())
}

pub fn exists(p: &str) -> bool {
    Path::new(p).exists()
}

pub fn is_dir(p: &str) -> bool {
    Path::new(p).is_dir()
}

pub fn h() -> String {
    home().to_string_lossy().into_owned()
}

pub fn s(p: &Path) -> String {
    p.to_string_lossy().into_owned()
}

fn keep(v: Vec<String>, f: fn(&str) -> bool) -> Vec<String> {
    v.into_iter().filter(|p| f(p)).collect()
}

/// (tên, đường dẫn) các mục con; dirs: chỉ thư mục thật, không theo link
pub fn list(p: &str, dirs: bool) -> Vec<(String, String)> {
    let Ok(rd) = fs::read_dir(p) else { return Vec::new() };
    rd.flatten()
        .filter(|e| !dirs || e.file_type().is_ok_and(|t| t.is_dir()))
        .map(|e| (e.file_name().to_string_lossy().into_owned(), s(&e.path())))
        .collect()
}

/// Mọi file trong cây (như os.walk), không đi vào link
pub fn walk_files(root: &str) -> Vec<String> {
    let (mut out, mut stack) = (Vec::new(), vec![PathBuf::from(root)]);
    while let Some(d) = stack.pop() {
        let Ok(rd) = fs::read_dir(&d) else { continue };
        for e in rd.flatten() {
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                stack.push(e.path());
            } else {
                out.push(s(&e.path()));
            }
        }
    }
    out
}

pub fn capcut() -> Vec<String> {
    let uds = if IS_WIN {
        vec![join(&env("LOCALAPPDATA"), &["CapCut", "User Data"])]
    } else {
        let h = h();
        vec![
            join(&h, &["Movies", "CapCut", "User Data"]),
            join(&h, &["Library", "Containers", "com.lemon.lvoverseas", "Data", "Movies", "CapCut", "User Data"]),
        ]
    };
    let subs: [&[&str]; 3] = [&["Cache", "prerender"], &["Cache", "agencycache"], &["Log"]];
    keep(uds.iter().flat_map(|u| subs.iter().map(move |x| join(u, x))).collect(), exists)
}

// ponytail: không Auto-Save
pub fn adobe() -> Vec<String> {
    let common = if IS_WIN { join(&env("APPDATA"), &["Adobe", "Common"]) } else { join(&h(), &["Library", "Application Support", "Adobe", "Common"]) };
    let mut v: Vec<String> = ["Media Cache Files", "Media Cache"].iter().map(|d| join(&common, &[d])).collect();
    let (raw, pre) = if IS_WIN { (join(&env("LOCALAPPDATA"), &["Adobe", "CameraRaw"]), "Cache") } else { (join(&h(), &["Library", "Caches"]), "Adobe Camera Raw") };
    v.extend(list(&raw, true).into_iter().filter(|(n, _)| n.starts_with(pre)).map(|x| x.1));
    keep(v, is_dir)
}

/// Chừa IndexedDB
pub fn figma() -> Vec<String> {
    let root = if IS_WIN { join(&env("APPDATA"), &["Figma"]) } else { join(&h(), &["Library", "Application Support", "Figma"]) };
    let mut v: Vec<String> = ["ShaderCache", "GPUPersistentCache"].iter().map(|d| join(&root, &[d])).collect();
    for (_, prof) in list(&join(&root, &["DesktopProfile"]), true) {
        v.extend(PROFILE_CACHES.iter().chain(&["GrShaderCache", "ShaderCache"]).map(|c| join(&prof, &[c])));
    }
    if !IS_WIN {
        v.push(join(&h(), &["Library", "Caches", "com.figma.Desktop"]));
    }
    keep(v, is_dir)
}

pub fn ide_vsix() -> Vec<String> {
    let root = if IS_WIN { env("APPDATA") } else { join(&h(), &["Library", "Application Support"]) };
    let mut v = Vec::new();
    for ide in ["Code", "Antigravity", "Kiro", "Cursor"] {
        for sub in ["CachedExtensionVSIXs", "CachedData"] {
            v.push(join(&root, &[ide, sub]));
        }
    }
    keep(v, exists)
}

const PROFILE_CACHES: [&str; 6] = ["Cache", "Code Cache", "GPUCache", "DawnCache", "DawnWebGPUCache", "DawnGraphiteCache"];
const ROOT_CACHES: [&str; 5] = ["ShaderCache", "GrShaderCache", "GraphiteDawnCache", "component_crx_cache", "extensions_crx_cache"];

/// Tên hồ sơ theo thư mục
fn profile_names(local_state: &str) -> std::collections::HashMap<String, String> {
    let v: serde_json::Value = fs::read_to_string(local_state).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
    let Some(m) = v["profile"]["info_cache"].as_object() else { return Default::default() };
    m.iter().filter_map(|(k, x)| Some((k.clone(), x["name"].as_str()?.to_string()))).collect()
}

// ponytail: chỉ thư mục cache, không bao giờ History/Cookies/Login Data/Storage
pub fn browser() -> Vec<(String, String, String)> {
    let home = h();
    let shared = tr("dùng chung");
    type Ud<'a> = (String, String, &'a str);
    let (user_data, mut bases, ff_root): (Vec<Ud>, Vec<(String, String, String)>, String) = if IS_WIN {
        let local = env("LOCALAPPDATA");
        let ud: [(&[&str], &str); 6] = [
            (&["Google", "Chrome"], "Chrome"),
            (&["Microsoft", "Edge"], "Edge"),
            (&["BraveSoftware", "Brave-Browser"], "Brave"),
            (&["CocCoc", "Browser"], "Cốc Cốc"),
            (&["Chromium"], "Chromium"),
            (&["Vivaldi"], "Vivaldi"),
        ];
        (
            ud.iter().map(|(p, n)| (join(&join(&local, p), &["User Data"]), join(&join(&local, p), &["User Data"]), *n)).collect(),
            vec![(join(&local, &["Opera Software", "Opera Stable", "Cache"]), "opera".into(), "Opera".into())],
            join(&local, &["Mozilla", "Firefox", "Profiles"]),
        )
    } else {
        let (sup, caches) = (join(&home, &["Library", "Application Support"]), join(&home, &["Library", "Caches"]));
        let ud: [(&[&str], &str); 4] =
            [(&["Google", "Chrome"], "Chrome"), (&["Microsoft Edge"], "Edge"), (&["BraveSoftware", "Brave-Browser"], "Brave"), (&["Chromium"], "Chromium")];
        let mut v: Vec<Ud> = ud.iter().map(|(p, n)| (join(&sup, p), join(&sup, p), *n)).collect();
        v.extend(ud.iter().map(|(p, n)| (join(&caches, p), join(&sup, p), *n)));
        (v, Vec::new(), join(&caches, &["Firefox", "Profiles"]))
    };
    for (ud, state, browser) in user_data.iter().filter(|u| is_dir(&u.0)) {
        let names = profile_names(&join(state, &["Local State"]));
        let root = format!("{browser} · {shared}");
        bases.extend(ROOT_CACHES.iter().map(|c| (join(ud, &[c]), state.clone(), root.clone())));
        for (name, prof) in list(ud, true) {
            if matches!(name.as_str(), "Default" | "Guest Profile" | "System Profile") || name.starts_with("Profile ") {
                let (key, label) = (join(state, &[name.as_str()]), format!("{browser} · {}", names.get(&name).unwrap_or(&name)));
                bases.extend(PROFILE_CACHES.iter().map(|c| (join(&prof, &[c]), key.clone(), label.clone())));
            }
        }
    }
    if is_dir(&ff_root) {
        bases.extend(list(&ff_root, true).into_iter().map(|(n, p)| {
            let label = format!("Firefox · {}", n.split_once('.').map_or(n.as_str(), |x| x.1));
            (join(&p, &["cache2"]), p.clone(), label)
        }));
    }
    bases.retain(|b| is_dir(&b.0));
    bases
}

pub fn user_temp() -> Vec<String> {
    let mut bases = Vec::new();
    let t = std::env::var("TEMP").ok().filter(|t| !t.is_empty()).unwrap_or_else(|| {
        let t = s(&std::env::temp_dir());
        if t.len() > 1 { t.trim_end_matches(['/', '\\']).to_string() } else { t }
    });
    if exists(&t) {
        bases.push(t);
    }
    if IS_WIN {
        let lt = join(&env("LOCALAPPDATA"), &["Temp"]);
        if exists(&lt) && !bases.contains(&lt) {
            bases.push(lt);
        }
    }
    bases
}

pub fn windows_temp() -> Vec<String> {
    let p = if IS_WIN { join(&env_or("WINDIR", "C:\\Windows"), &["Temp"]) } else { join(&h(), &["Library", "Logs"]) };
    keep(vec![p], exists)
}

pub fn crash_dumps() -> Vec<String> {
    let mut v = Vec::new();
    if IS_WIN {
        v.push(join(&env("LOCALAPPDATA"), &["CrashDumps"]));
        let pd = env_or("PROGRAMDATA", "C:\\ProgramData");
        for sub in ["ReportArchive", "ReportQueue", "Temp"] {
            v.push(join(&pd, &["Microsoft", "Windows", "WER", sub]));
        }
    } else {
        let h = h();
        v.push(join(&h, &["Library", "Logs", "DiagnosticReports"]));
        v.push(join(&h, &["Library", "Application Support", "CrashReporter"]));
    }
    keep(v, exists)
}

pub fn delivery_opt() -> Vec<String> {
    let v = if IS_WIN {
        let win = env_or("WINDIR", "C:\\Windows");
        vec![join(&win, &["SoftwareDistribution", "DeliveryOptimization"]), join(&win, &["Logs"])]
    } else {
        vec![join(&h(), &["Library", "Developer", "Xcode", "DerivedData"])]
    };
    keep(v, exists)
}

pub fn npm_pip() -> Vec<String> {
    let home = h();
    let v = if IS_WIN {
        let (local, appdata) = (env("LOCALAPPDATA"), env("APPDATA"));
        vec![
            join(&local, &["npm-cache"]),
            join(&appdata, &["npm-cache"]),
            join(&local, &["pip", "cache"]),
            join(&local, &["NuGet", "v3-cache"]),
        ]
    } else {
        vec![
            join(&home, &[".npm", "_cacache"]),
            join(&home, &[".npm", "_npx"]),
            join(&home, &["Library", "Caches", "pip"]),
            join(&home, &["Library", "Caches", "Yarn"]),
            join(&home, &["Library", "pnpm", "store"]),
        ]
    };
    let mut out: Vec<String> = Vec::new();
    for p in v {
        if exists(&p) && !out.contains(&p) {
            out.push(p);
        }
    }
    out
}

fn zalo() -> String {
    if IS_WIN {
        join(&env("APPDATA"), &["ZaloData"])
    } else {
        join(&h(), &["Library", "Application Support", "ZaloData"]) // ponytail: chưa thử trên Mac thật
    }
}

fn glob_ok(name: &str, suffix: &str) -> bool {
    !name.starts_with('.') && if IS_WIN { name.to_lowercase().ends_with(&suffix.to_lowercase()) } else { name.ends_with(suffix) }
}

pub fn zalo_cache() -> Vec<String> {
    let r = zalo();
    let mut t: Vec<String> = ["Cache", "Code Cache", "GPUCache", "DawnCache", "DawnGraphiteCache", "DawnWebGPUCache"]
        .iter()
        .map(|d| join(&r, &[d]))
        .collect();
    t.push(join(&r, &["media", "update"]));
    for (pn, part) in list(&join(&r, &["Partitions"]), false) {
        if !pn.starts_with('.') {
            t.extend(list(&part, false).into_iter().filter(|(n, _)| glob_ok(n, "Cache")).map(|x| x.1));
        }
    }
    if IS_WIN {
        t.push(join(&env("LOCALAPPDATA"), &["ZaloCallCrashDumps"]));
    }
    keep(t, is_dir)
}

pub fn zalo_media() -> Vec<String> {
    let mut t = Vec::new();
    for (n, m) in list(&join(&zalo(), &["media"]), false) {
        let dl = join(&m, &["ZaloDownloads"]);
        if !n.starts_with('.') && fs::symlink_metadata(&dl).is_ok() {
            for sub in ["resource", "picture", "video", "voice", "richThumb", "fileThumb", "Cache"] {
                t.push(join(&dl, &[sub]));
            }
        }
    }
    keep(t, is_dir)
}

fn hf_bases() -> Vec<String> {
    keep(vec![join(&h(), &[".cache", "huggingface", "hub"])], exists)
}

fn hf_name(folder: &str) -> String {
    match folder.split_once("--") {
        Some((kind, rest)) => rest.replace("--", "/") + &if kind == "models" { String::new() } else { format!(" ({kind})") },
        None => folder.to_string(),
    }
}

/// Đếm mỗi file thật một lần (hard link), bỏ symlink
fn once(p: &str, seen: &mut HashSet<(u64, u64)>) -> u64 {
    let Ok(md) = fs::symlink_metadata(p) else { return 0 };
    if md.file_type().is_symlink() {
        return 0;
    }
    match super::rules::file_key(Path::new(p)) {
        Some(k) if !seen.insert(k) => 0,
        _ => md.len(),
    }
}

/// Mỗi model một tên org/model; blob ở kho dùng chung lấy tên model từ file .refs
pub fn hf_models() -> Found {
    let bases = hf_bases();
    let (mut items, mut seen) = (Vec::new(), HashSet::new());
    for base in &bases {
        let shared = join(base, &["blobs"]);
        for e in fs::read_dir(base)? {
            let e = e?;
            let (name, p) = (e.file_name().to_string_lossy().into_owned(), s(&e.path()));
            if e.file_type()?.is_dir() && !name.starts_with('.') && p != shared {
                let size = walk_files(&p).iter().map(|f| once(f, &mut seen)).sum();
                items.push(Item::new(p, size, true, hf_name(&name)));
            }
        }
        for p in walk_files(&shared) {
            let refs = format!("{}.refs", p.strip_suffix(".refs").unwrap_or(&p));
            let owner = fs::read_to_string(refs)
                .map(|t| t.lines().next().unwrap_or("").split('/').next().unwrap_or("").trim().to_string())
                .unwrap_or_default();
            let mut name = if owner.is_empty() { tr("Không rõ model") } else { hf_name(&owner) };
            if !owner.is_empty() && !is_dir(&join(base, &[&owner])) {
                name += &format!(" · {}", tr("đã gỡ, còn sót"));
            }
            let size = once(&p, &mut seen);
            items.push(Item::new(p, size, false, name));
        }
    }
    Ok((items, bases))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hf() {
        assert_eq!(hf_name("models--org--name"), "org/name");
        assert_eq!(hf_name("datasets--a--b"), "a/b (datasets)");
        assert_eq!(hf_name("plain"), "plain");
    }
}
