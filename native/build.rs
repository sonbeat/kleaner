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
    let out_dir = PathBuf::from(std::env::var("OUT_DIR").unwrap());
    let mut map = BTreeMap::new();
    for e in fs::read_dir("i18n").unwrap().flatten() {
        let p = e.path();
        if p.extension().is_some_and(|x| x == "json") {
            let m: BTreeMap<String, String> = serde_json::from_str(&fs::read_to_string(&p).unwrap())
                .unwrap_or_else(|err| panic!("{}: {err}", p.display()));
            map.extend(m);
        }
    }
    fs::write(out_dir.join("en.json"), serde_json::to_string(&map).unwrap()).unwrap();
    let dir = out_dir.join("i18n").join("en").join("LC_MESSAGES");
    fs::create_dir_all(&dir).unwrap();
    let mut po = String::from("msgid \"\"\nmsgstr \"Content-Type: text/plain; charset=UTF-8\\n\"\n\n");
    for (k, v) in &map {
        let n = names(k);
        po += &format!("msgid \"{}\"\nmsgstr \"{}\"\n\n", esc(&positional(k, &n)), esc(&positional(v, &n)));
    }
    fs::write(dir.join("kleaner.po"), po).unwrap();
    let cfg = slint_build::CompilerConfiguration::new()
        .with_style("fluent".into())
        .with_default_translation_context(slint_build::DefaultTranslationContext::None)
        .with_bundled_translations(out_dir.join("i18n"));
    slint_build::compile_with_config("ui/app.slint", cfg).unwrap();
}
