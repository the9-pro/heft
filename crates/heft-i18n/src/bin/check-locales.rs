//! Checks the language files against English: `cargo run -p heft-i18n --bin check-locales [codes…]`
//! (or tools/check-locales.ps1). Every key present, none extra, the same placeholders, every plural
//! form the language needs, nothing empty, only the Fluent Heft supports. Also checks that every
//! `t("…")` / `tf("…")` in the sources has an English entry. Exit code 1 on any error.

use fluent_syntax::ast::{Entry, Expression, InlineExpression, Pattern, PatternElement, VariantKey};
use heft_i18n::check::{Cat, LANGS, index};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

#[derive(Default)]
struct Info {
    vars: BTreeSet<String>,
    /// Selects: variable and the variant keys.
    selects: Vec<(String, Vec<String>)>,
    empty: bool,
    bad: Vec<String>,
}

fn walk(p: &Pattern<&str>, i: &mut Info) {
    for e in &p.elements {
        match e {
            PatternElement::TextElement { .. } => {}
            PatternElement::Placeable { expression } => expr(expression, i),
        }
    }
}

fn expr(e: &Expression<&str>, i: &mut Info) {
    match e {
        Expression::Inline(x) => inline(x, i),
        Expression::Select { selector, variants } => {
            match selector {
                InlineExpression::VariableReference { id } => {
                    i.vars.insert(id.name.to_string());
                    let keys = variants
                        .iter()
                        .map(|v| match &v.key {
                            VariantKey::Identifier { name } => name.to_string(),
                            VariantKey::NumberLiteral { value } => format!("={value}"),
                        })
                        .collect();
                    i.selects.push((id.name.to_string(), keys));
                }
                _ => i.bad.push("a select must be on a $variable".into()),
            }
            for v in variants {
                walk(&v.value, i);
            }
        }
    }
}

fn inline(x: &InlineExpression<&str>, i: &mut Info) {
    match x {
        InlineExpression::VariableReference { id } => {
            i.vars.insert(id.name.to_string());
        }
        InlineExpression::StringLiteral { .. } | InlineExpression::NumberLiteral { .. } => {}
        InlineExpression::Placeable { expression } => expr(expression, i),
        InlineExpression::MessageReference { .. } => i.bad.push("message references are not supported".into()),
        InlineExpression::TermReference { .. } => i.bad.push("terms (-name) are not supported".into()),
        InlineExpression::FunctionReference { .. } => i.bad.push("functions are not supported".into()),
    }
}

fn text_of(p: &Pattern<&str>) -> String {
    p.elements.iter().map(|e| if let PatternElement::TextElement { value } = e { *value } else { "x" }).collect()
}

/// Messages of a file, or the parse errors.
fn read(path: &Path, errors: &mut Vec<String>) -> Option<BTreeMap<String, Info>> {
    let src = match std::fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            errors.push(format!("{}: {e}", path.display()));
            return None;
        }
    };
    let name = path.file_name().unwrap().to_string_lossy().to_string();
    let res = match fluent_syntax::parser::parse(src.as_str()) {
        Ok(r) => r,
        Err((r, errs)) => {
            for e in errs {
                let line = src[..e.pos.start.min(src.len())].matches('\n').count() + 1;
                errors.push(format!("{name}:{line}: syntax error: {:?}", e.kind));
            }
            r
        }
    };
    let mut out = BTreeMap::new();
    for e in &res.body {
        match e {
            Entry::Message(m) => {
                let mut i = Info::default();
                match &m.value {
                    Some(v) => {
                        walk(v, &mut i);
                        i.empty = i.vars.is_empty() && text_of(v).trim().is_empty();
                    }
                    None => i.empty = true,
                }
                if !m.attributes.is_empty() {
                    i.bad.push("attributes (.name) are not supported".into());
                }
                if out.insert(m.id.name.to_string(), i).is_some() {
                    errors.push(format!("{name}: {} is defined twice", m.id.name));
                }
            }
            Entry::Term(t) => errors.push(format!("{name}: term -{} is not supported", t.id.name)),
            Entry::Junk { content } => {
                errors.push(format!("{name}: cannot read: {}", content.lines().next().unwrap_or("").trim()))
            }
            _ => {}
        }
    }
    Some(out)
}

/// Direction marks and embeddings (U+200E/F, U+061C, U+202A–E, U+2066–9) in a file: Heft sets the
/// direction of every text itself (docs/TRANSLATING.md), such characters only disturb it.
fn direction_controls(path: &Path, errors: &mut Vec<String>) {
    let Ok(src) = std::fs::read_to_string(path) else { return };
    let name = path.file_name().map_or(String::new(), |n| n.to_string_lossy().to_string());
    for (n, line) in src.lines().enumerate() {
        if let Some(c) = line.chars().find(|c| matches!(*c as u32, 0x200E | 0x200F | 0x061C | 0x202A..=0x202E | 0x2066..=0x2069)) {
            errors.push(format!("{name}:{}: direction control character U+{:04X}; leave direction to Heft (see docs/TRANSLATING.md)", n + 1, c as u32));
        }
    }
}

fn check_lang(code: &str, en: &BTreeMap<String, Info>, dir: &Path, errors: &mut Vec<String>) {
    let path = dir.join(format!("{code}.ftl"));
    let Some(ix) = index(code) else {
        errors.push(format!("{code}.ftl: unknown language code; the list is in crates/heft-i18n/src/langs.rs"));
        return;
    };
    let code = LANGS[ix].code;
    let Some(msgs) = read(&path, errors) else { return };
    direction_controls(&path, errors);
    let need = heft_i18n::integer_categories(code);
    let need_names: Vec<&str> = need.iter().map(|c| c.name()).collect();
    let f = format!("{code}.ftl");
    for k in en.keys().filter(|k| !msgs.contains_key(*k)) {
        errors.push(format!("{f}: missing {k}"));
    }
    for (k, i) in &msgs {
        let Some(e) = en.get(k) else {
            errors.push(format!("{f}: {k} is not in en.ftl (renamed or removed?)"));
            continue;
        };
        if i.empty {
            errors.push(format!("{f}: {k} is empty"));
        }
        for b in &i.bad {
            errors.push(format!("{f}: {k}: {b}"));
        }
        if i.vars != e.vars {
            let fmt = |s: &BTreeSet<String>| s.iter().map(|v| format!("${v}")).collect::<Vec<_>>().join(" ");
            errors.push(format!("{f}: {k}: placeholders {} but English has {}", fmt(&i.vars), fmt(&e.vars)));
        }
        for (var, keys) in &i.selects {
            // A select on a variable that English uses as a count is a plural select.
            let plural = e.selects.iter().any(|(v, ks)| v == var && ks.iter().any(|k| k == "one" || k == "other"));
            if !plural {
                continue;
            }
            for k in keys.iter().filter(|k| !k.starts_with('=')) {
                if Cat::parse(k).is_none() {
                    errors.push(format!("{f}: {k}: [{k}] is not a plural category (zero, one, two, few, many, other)"));
                }
            }
            let missing: Vec<&str> = need_names.iter().copied().filter(|c| !keys.iter().any(|k| k == c)).collect();
            if !missing.is_empty() {
                errors.push(format!("{f}: {k}: ${var} needs the forms [{}]; missing [{}]", need_names.join("] ["), missing.join("] [")));
            }
        }
    }
}

/// Keys used in the sources: t("…") and tf("…") with a literal.
fn used_keys(root: &Path, out: &mut BTreeMap<String, String>, all_literals: &mut BTreeSet<String>) {
    let Ok(rd) = std::fs::read_dir(root) else { return };
    for e in rd.flatten() {
        let p = e.path();
        if p.is_dir() {
            if p.file_name().is_some_and(|n| n != "target" && n != "vendor") {
                used_keys(&p, out, all_literals);
            }
            continue;
        }
        if p.extension().is_none_or(|x| x != "rs") {
            continue;
        }
        let Ok(src) = std::fs::read_to_string(&p) else { continue };
        for (n, line) in src.lines().enumerate() {
            if line.trim_start().starts_with("//") {
                continue;
            }
            let mut rest = line;
            while let Some(q) = rest.find('"') {
                let before = &rest[..q];
                let after = &rest[q + 1..];
                let Some(end) = after.find('"') else { break };
                let lit = &after[..end];
                if !lit.is_empty() && lit.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-') {
                    all_literals.insert(lit.to_string());
                    let call = |f: &str| {
                        before.strip_suffix(f).is_some_and(|b| !b.ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == '.'))
                    };
                    if call("t(") || call("tf(") || call("t_os(") {
                        out.entry(lit.to_string()).or_insert_with(|| format!("{}:{}", p.display(), n + 1));
                    }
                }
                rest = &after[end + 1..];
            }
        }
    }
}

fn main() {
    let crate_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let dir = crate_dir.join("locales");
    let mut errors = Vec::new();
    let Some(en) = read(&dir.join("en.ftl"), &mut errors) else {
        eprintln!("{}", errors.join("\n"));
        std::process::exit(1);
    };
    for (k, i) in &en {
        if i.empty {
            errors.push(format!("en.ftl: {k} is empty"));
        }
        for b in &i.bad {
            errors.push(format!("en.ftl: {k}: {b}"));
        }
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    let codes: Vec<String> = if args.is_empty() {
        let mut v: Vec<String> = std::fs::read_dir(&dir)
            .map(|rd| rd.flatten().filter_map(|e| e.path().file_stem().map(|s| s.to_string_lossy().to_string())).collect())
            .unwrap_or_default();
        v.retain(|c| c != "en");
        v.sort();
        // The sources are checked only on a full run.
        let mut used = BTreeMap::new();
        let mut literals = BTreeSet::new();
        used_keys(&crate_dir.join(".."), &mut used, &mut literals);
        for (k, at) in &used {
            if !en.contains_key(k) {
                errors.push(format!("{at}: t(\"{k}\") has no entry in en.ftl"));
            }
        }
        let unused: Vec<&String> = en.keys().filter(|k| !literals.contains(*k)).collect();
        if !unused.is_empty() {
            println!("note: keys not seen as literals in the sources (built by code, or unused): {}", unused.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", "));
        }
        v
    } else {
        args
    };
    for c in &codes {
        check_lang(c, &en, &dir, &mut errors);
    }
    println!("en.ftl: {} keys; checked: {}", en.len(), if codes.is_empty() { "-".to_string() } else { codes.join(", ") });
    if errors.is_empty() {
        println!("OK");
    } else {
        for e in &errors {
            println!("ERROR {e}");
        }
        println!("{} errors", errors.len());
        std::process::exit(1);
    }
}
