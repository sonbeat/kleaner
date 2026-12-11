// Copyright (c) 2026 SONBEAT. All rights reserved. Kleaner License, see LICENSE.
use std::{collections::BTreeMap, fs, path::PathBuf};

fn esc(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

fn names(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'{' {
            if let Some(j) = s[i + 1..].find('}') {
                let n = &s[i + 1..i + 1 + j];
                if !n.is_empty() && n.chars().all(|c| c.is_alphanumeric() || c == '_') && !out.iter().any(|x| x == n) {
                    out.push(n.to_string());
                }
                i += j + 2;
                continue;
            }
        }
        i += 1;
    }
    out
}

fn positional(s: &str, names: &[String]) -> String {
    let mut s = s.to_string();
    for (i, n) in names.iter().enumerate() {
        s = s.replace(&format!("{{{n}}}"), &format!("{{{i}}}"));
    }
    s
}

fn main() {
    println!("cargo:rerun-if-changed=i18n");
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=icon.ico");
        winres::WindowsResource::new().set_icon("icon.ico").compile().unwrap();
    }
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let slint_i18n = out_dir.join("i18n");
    let mut codes: Vec<String> = Vec::new();
    for e in fs::read_dir("i18n").unwrap().flatten() {
        let p = e.path();
        if p.extension().is_none_or(|x| x != "json") {
            continue;
        }
        let code = p.file_stem().unwrap().to_string_lossy().into_owned();
        let m: BTreeMap<String, String> = serde_json::from_str(&fs::read_to_string(&p).unwrap())
            .unwrap_or_else(|err| panic!("{}: {err}", p.display()));
        // JSON của từng ngôn ngữ (Rust tra khi chạy)
        fs::write(out_dir.join(format!("{code}.json")), serde_json::to_string(&m).unwrap()).unwrap();
        // .po cho Slint (@tr) của từng ngôn ngữ
        let dir = slint_i18n.join(&code).join("LC_MESSAGES");
        fs::create_dir_all(&dir).unwrap();
        let mut po = String::from("msgid \"\"\nmsgstr \"Content-Type: text/plain; charset=UTF-8\\n\"\n\n");
        for (k, v) in &m {
            let n = names(k);
            po += &format!("msgid \"{}\"\nmsgstr \"{}\"\n\n", esc(&positional(k, &n)), esc(&positional(v, &n)));
        }
        fs::write(dir.join("kleaner.po"), po).unwrap();
        codes.push(code);
    }
    codes.sort();
    let mut rs = String::from("pub const LANGS: &[(&str, &str)] = &[\n");
    for c in &codes {
        rs += &format!("    ({c:?}, include_str!(concat!(env!(\"OUT_DIR\"), \"/{c}.json\"))),\n");
    }
    rs += "];\n";
    fs::write(out_dir.join("langs.rs"), rs).unwrap();
    let cfg = slint_build::CompilerConfiguration::new()
        .with_style("fluent".into())
        .with_default_translation_context(slint_build::DefaultTranslationContext::None)
        .with_bundled_translations(slint_i18n);
    slint_build::compile_with_config("ui/app.slint", cfg).unwrap();
}
