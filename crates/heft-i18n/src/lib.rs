//! Heft's strings: one Fluent file per language in `locales/` (embedded at
//! build time), looked up by key. English is the source and the fallback for
//! every missing file or key. Files are parsed once per language, on first
//! use; lookups are a hash probe returning `&'static str`, no allocation.
//!
//! `t("key")` for fixed text, `tf("key", &[("n", 3.into())])` for text with
//! placeholders and plurals (CLDR rules). Numbers: `count`, `decimal`.
//! Language: `init` at start (saved choice, `HEFT_LANG`, else the system's),
//! `set_lang` from the picker; `generation()` changes when it switches.

/// Log lines go to stderr. `std`'s macro panics when the program that started this one has closed
/// that pipe; a lost log line must not end the app.
macro_rules! eprintln {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stderr(), $($arg)*);
    }};
}

mod catalog;
mod langs;
mod pseudo;

pub use catalog::Cat;
use catalog::{Catalog, El, Key};
pub use langs::{LANGS, Lang};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

mod files {
    include!(concat!(env!("OUT_DIR"), "/locales.rs"));
}

/// The embedded Fluent source of a language, if it has a file.
pub fn source(code: &str) -> Option<&'static str> {
    files::FILES.iter().find(|(c, _)| *c == code).map(|(_, s)| *s)
}

static CUR: AtomicUsize = AtomicUsize::new(langs::EN);
static GEN: AtomicU64 = AtomicU64::new(1);
static CATS: [OnceLock<Option<Loaded>>; LANGS.len()] = [const { OnceLock::new() }; LANGS.len()];

struct Loaded {
    cat: Catalog,
    /// Put around every resolved text: the pseudo-locale's brackets.
    wrap: (&'static str, &'static str),
}

fn loaded(ix: usize) -> Option<&'static Loaded> {
    CATS[ix]
        .get_or_init(|| {
            let lang = &LANGS[ix];
            let (src, map): (&'static str, &dyn Fn(&'static str) -> &'static str) =
                if ix == langs::PSEUDO { (source("en")?, &pseudo::stretch) } else { (source(lang.code)?, &|s| s) };
            // Brackets show where each text of the pseudo-locale starts and ends (clipping is easy to see).
            let wrap = if ix == langs::PSEUDO { ("⟦", "⟧") } else { ("", "") };
            let mut cat = Catalog::parse(lang.code, src, map);
            if !wrap.0.is_empty() {
                for m in cat.msgs.values_mut() {
                    if let Some(p) = m.plain {
                        m.plain = Some(Box::leak(format!("{}{p}{}", wrap.0, wrap.1).into_boxed_str()));
                    }
                }
            }
            Some(Loaded { cat, wrap })
        })
        .as_ref()
}

/// The language in use.
pub fn lang() -> &'static Lang {
    &LANGS[CUR.load(Ordering::Relaxed)]
}

/// Changes whenever the language switches: views that cache text compare it.
pub fn generation() -> u64 {
    GEN.load(Ordering::Relaxed)
}

/// Languages that have a file (the picker's list), English first.
pub fn available() -> impl Iterator<Item = &'static Lang> {
    LANGS.iter().filter(|l| l.code != "qps" && source(l.code).is_some())
}

/// The first of the system's preferred UI languages that Heft has, else English.
pub fn system_lang() -> &'static Lang {
    sys_locale::get_locales()
        .filter_map(|l| langs::from_locale(&l))
        .find(|&ix| source(LANGS[ix].code).is_some())
        .map_or(&LANGS[langs::EN], |ix| &LANGS[ix])
}

/// Switch the language: a code from `LANGS` ("qps" too), or "" for the system's. False when unknown or without a file.
pub fn set_lang(code: &str) -> bool {
    let ix = if code.is_empty() {
        langs::index(system_lang().code)
    } else {
        langs::index(code).filter(|&ix| ix == langs::PSEUDO || source(LANGS[ix].code).is_some())
    };
    let Some(ix) = ix else { return false };
    loaded(ix);
    if CUR.swap(ix, Ordering::Relaxed) != ix {
        GEN.fetch_add(1, Ordering::Relaxed);
    }
    true
}

/// Start-up choice: `HEFT_LANG` (debugging, snapshots), else the saved one, else the system's.
pub fn init(saved: &str) {
    if let Ok(env) = std::env::var("HEFT_LANG")
        && set_lang(env.trim())
    {
        return;
    }
    if !set_lang(saved) {
        set_lang("");
    }
}

fn find(key: &str) -> Option<(&'static catalog::Msg, &'static Loaded)> {
    let cur = CUR.load(Ordering::Relaxed);
    if let Some(l) = loaded(cur)
        && let Some(m) = l.cat.msgs.get(key)
    {
        return Some((m, l));
    }
    let en = loaded(langs::EN)?;
    en.cat.msgs.get(key).map(|m| (m, en))
}

/// Fixed text in the current language. A key no file has comes back as itself.
pub fn t(key: &'static str) -> &'static str {
    match find(key) {
        Some((m, _)) => m.plain.unwrap_or(key),
        None => key,
    }
}

/// Text that differs between the systems, such as the bin (Recycle Bin on Windows, Trash on macOS):
/// on macOS `mac_key` when the language has it, else `key`; elsewhere `key`.
pub fn t_os(key: &'static str, mac_key: &'static str) -> &'static str {
    if cfg!(target_os = "macos") {
        let has = |k| loaded(CUR.load(Ordering::Relaxed)).is_some_and(|l| l.cat.msgs.contains_key(k));
        if has(mac_key) || !has(key) {
            return t(mac_key);
        }
    }
    t(key)
}

/// A placeholder value: text, or a number (selects the plural form, shown with the language's separators).
#[derive(Copy, Clone, Debug)]
pub enum Arg<'a> {
    Str(&'a str),
    Num(f64),
}

impl<'a> From<&'a str> for Arg<'a> {
    fn from(s: &'a str) -> Self {
        Arg::Str(s)
    }
}
impl<'a> From<&'a String> for Arg<'a> {
    fn from(s: &'a String) -> Self {
        Arg::Str(s)
    }
}
macro_rules! num_arg {
    ($($t:ty),*) => {$(impl From<$t> for Arg<'_> { fn from(n: $t) -> Self { Arg::Num(n as f64) } })*};
}
num_arg!(u8, u16, u32, u64, usize, i32, i64, f32, f64);

/// Text with placeholders: `tf("ago-min", &[("n", 5.into())])`.
pub fn tf(key: &'static str, args: &[(&str, Arg)]) -> String {
    let Some((m, l)) = find(key) else { return key.to_string() };
    if let Some(p) = m.plain {
        return p.to_string();
    }
    let mut out = String::with_capacity(64);
    out.push_str(l.wrap.0);
    render(&m.els, args, &l.cat, &mut out);
    out.push_str(l.wrap.1);
    out
}

fn arg<'a>(args: &'a [(&str, Arg)], name: &str) -> Option<Arg<'a>> {
    args.iter().find(|(n, _)| *n == name).map(|(_, a)| *a)
}

fn render(els: &[El], args: &[(&str, Arg)], cat: &Catalog, out: &mut String) {
    for e in els {
        match e {
            El::Text(t) => out.push_str(t),
            El::Var(v) => match arg(args, v) {
                Some(Arg::Str(s)) => out.push_str(s),
                Some(Arg::Num(n)) if n.fract() == 0. => out.push_str(&count(n as i64)),
                Some(Arg::Num(n)) => out.push_str(&decimal(n, 1)),
                None => {
                    out.push('{');
                    out.push_str(v);
                    out.push('}');
                }
            },
            El::Select { var, variants, default } => {
                let pick = match arg(args, var) {
                    Some(Arg::Num(n)) => {
                        let c = cat.category(n).name();
                        variants
                            .iter()
                            .position(|(k, _)| matches!(k, Key::Num(x) if *x == n))
                            .or_else(|| variants.iter().position(|(k, _)| matches!(k, Key::Ident(i) if *i == c)))
                    }
                    Some(Arg::Str(s)) => variants.iter().position(|(k, _)| matches!(k, Key::Ident(i) if *i == s)),
                    None => None,
                };
                render(&variants[pick.unwrap_or(*default)].1, args, cat, out);
            }
        }
    }
}

/// The plural category of `n` in the current language (for code that picks among keys itself).
pub fn plural(n: f64) -> Cat {
    loaded(CUR.load(Ordering::Relaxed)).or_else(|| loaded(langs::EN)).map_or(Cat::Other, |l| l.cat.category(n))
}

fn group(int: &str, l: &Lang) -> String {
    let d: Vec<char> = int.chars().collect();
    if d.len() <= 3 || l.min_group2 && d.len() == 4 {
        return int.to_string();
    }
    let mut out = String::with_capacity(d.len() + d.len() / 2);
    for (i, ch) in d.iter().enumerate() {
        let left = d.len() - i;
        let cut = if l.indian { left > 3 && (left - 3) % 2 == 0 || left == 3 } else { left % 3 == 0 };
        if i > 0 && cut {
            out.push(l.group);
        }
        out.push(*ch);
    }
    out
}

/// A whole number with the language's thousands separator: "682,904", "682 904".
pub fn count(n: i64) -> String {
    let g = group(&n.unsigned_abs().to_string(), lang());
    if n < 0 { format!("-{g}") } else { g }
}

/// A number with `digits` decimals and the language's separators: "12.5", "12,5".
pub fn decimal(v: f64, digits: usize) -> String {
    let s = format!("{:.*}", digits, v.abs());
    let l = lang();
    let (int, frac) = s.split_once('.').unwrap_or((&s, ""));
    let mut out = String::with_capacity(s.len() + 4);
    if v < 0. && s.bytes().any(|b| b.is_ascii_digit() && b != b'0') {
        out.push('-');
    }
    out.push_str(&group(int, l));
    if !frac.is_empty() {
        out.push(l.decimal);
        out.push_str(frac);
    }
    out
}

/// Every key of the English file, for tools.
pub fn english_keys() -> Vec<&'static str> {
    loaded(langs::EN).map(|l| l.cat.msgs.keys().copied().collect()).unwrap_or_default()
}

/// The CLDR plural categories a language uses for whole numbers: what a plural message must cover.
pub fn integer_categories(code: &str) -> Vec<Cat> {
    let Some(p) = catalog::plural_rules(code) else { return vec![Cat::One, Cat::Other] };
    let mut cats = Vec::new();
    for n in (0..=200).chain([1000, 10_000, 100_000, 1_000_000]) {
        let c = p.select(n as f64);
        if !cats.contains(&c) {
            cats.push(c);
        }
    }
    cats
}

#[doc(hidden)]
pub mod check {
    //! The parser pieces tools/check-locales uses.
    pub use crate::catalog::{Cat, unescape};
    pub use crate::langs::{LANGS, from_locale, index};
}
