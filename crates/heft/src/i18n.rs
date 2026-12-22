//! The UI's text: catalog lookups from `heft-i18n` and the localized number,
//! size and date formats built on them. Text for the assistant's model stays
//! English and goes through `heft_core::fmt`.

pub use heft_i18n::{Arg, t, t_os, tf};

/// The interface language is written right to left: long text blocks (chat, card descriptions)
/// are aligned to the right. The window layout itself stays left to right.
pub fn rtl() -> bool {
    heft_i18n::lang().rtl
}
use heft_core::fmt::Unit;
use std::borrow::Cow;
use std::path::is_separator;

/// A file name or a path as text on the screen: characters that turn text around or cannot be seen
/// (direction marks and overrides, control characters, line breaks) show as "\u{fffd}", so a name
/// cannot pass for another one; for the same reason a space at the end of a name shows as "\u{2423}".
/// Zero-width joiners stay, real names need them. Display only.
pub fn shown(s: &str) -> Cow<'_, str> {
    let odd = |c: char| {
        c.is_control() || matches!(c, '\u{61c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{2028}' | '\u{2029}')
    };
    let s = if s.contains(odd) { Cow::Owned(s.replace(odd, "\u{fffd}")) } else { Cow::Borrowed(s) };
    if !s.split(is_separator).any(|name| name.ends_with(char::is_whitespace)) {
        return s;
    }
    let mut out = String::with_capacity(s.len() + 8);
    for part in s.split_inclusive(is_separator) {
        let name = part.trim_end_matches(is_separator);
        let bare = name.trim_end();
        out.push_str(bare);
        out.extend(name[bare.len()..].chars().map(|_| '\u{2423}'));
        out.push_str(&part[name.len()..]);
    }
    Cow::Owned(out)
}

/// "50.5 GB", "50,5 GB": binary units with one decimal, like `heft_core::fmt::format_size`.
pub fn size(bytes: u64, unit: Unit) -> String {
    const KEYS: [&str; 5] = ["unit-b", "unit-kb", "unit-mb", "unit-gb", "unit-tb"];
    let idx = match unit {
        Unit::KB => 1,
        Unit::MB => 2,
        Unit::GB => 3,
        Unit::Auto => {
            let (mut i, mut v) = (0, bytes);
            while v >= 1024 && i < KEYS.len() - 1 {
                v /= 1024;
                i += 1;
            }
            i
        }
    };
    let value = if idx == 0 { heft_i18n::count(bytes as i64) } else { heft_i18n::decimal(bytes as f64 / 1024f64.powi(idx as i32), 1) };
    tf("size", &[("value", Arg::Str(&value)), ("unit", Arg::Str(t(KEYS[idx])))])
}

pub fn size_auto(bytes: u64) -> String {
    size(bytes, Unit::Auto)
}

/// "682,904" / "682 904".
pub fn count(n: u64) -> String {
    heft_i18n::count(n as i64)
}

pub fn percent_value(pct: f64, digits: usize) -> String {
    let v = heft_i18n::decimal(pct, digits);
    tf("percent", &[("value", Arg::Str(&v))])
}

/// Local date in the language's order; empty for 0.
pub fn date(unix_secs: i64) -> String {
    match heft_core::fmt::local_ymd(unix_secs).filter(|_| unix_secs > 0) {
        Some((y, m, d, ..)) => ymd(y, m, d),
        None => String::new(),
    }
}

/// The date of an ISO time ("2026-12-20T12:00:00Z") in the language's order.
pub fn iso_date(time: &str) -> String {
    let day = time.get(..10).unwrap_or("");
    let mut parts = day.splitn(3, '-').map(|p| p.parse::<u32>());
    match (parts.next(), parts.next(), parts.next()) {
        (Some(Ok(y)), Some(Ok(m)), Some(Ok(d))) => ymd(y as i64, m, d),
        _ => day.to_string(),
    }
}

fn ymd(y: i64, m: u32, d: u32) -> String {
    let (y, m, d) = (y.to_string(), format!("{m:02}"), format!("{d:02}"));
    tf("date", &[("y", Arg::Str(&y)), ("m", Arg::Str(&m)), ("d", Arg::Str(&d))])
}

/// Local date and time; empty for 0.
pub fn datetime(unix_secs: i64) -> String {
    match heft_core::fmt::local_ymd(unix_secs).filter(|_| unix_secs > 0) {
        Some((y, m, d, h, mi)) => {
            let (date, time) = (ymd(y, m, d), format!("{h:02}:{mi:02}"));
            tf("datetime", &[("date", Arg::Str(&date)), ("time", Arg::Str(&time))])
        }
        None => String::new(),
    }
}

/// "just now", "5 min ago", "3 h ago", "2 days ago" for an age in seconds.
pub fn ago(secs: u64) -> String {
    match secs {
        0..120 => t("ago-now").to_string(),
        120..7200 => tf("ago-min", &[("n", (secs / 60).into())]),
        7200..172_800 => tf("ago-hours", &[("n", (secs / 3600).into())]),
        _ => tf("ago-days", &[("n", (secs / 86_400).into())]),
    }
}

/// "0.8 s", "12 s".
pub fn seconds(s: f64) -> String {
    let v = if s < 10. { heft_i18n::decimal(s, 1) } else { heft_i18n::decimal(s, 0) };
    tf("seconds", &[("s", Arg::Str(&v))])
}

/// The reason an operation failed: Heft's own words for what it refused, else what the system said.
pub fn error_text(e: &std::io::Error) -> String {
    use heft_core::platform::{Refusal, refusal};
    match refusal(e) {
        Some(Refusal::BinName) => t("refused-bin-name").into(),
        Some(Refusal::ShellName) => t("refused-shell-name").into(),
        Some(Refusal::Unclear) => t("refused-unclear-name").into(),
        Some(Refusal::Mount(p)) => tf("refused-mount", &[("path", Arg::Str(&shown(&p.display().to_string())))]),
        Some(Refusal::MacTrash(why)) => tf("refused-mac-trash", &[("error", Arg::Str(why))]),
        Some(Refusal::Protected) => t("refused-protected").into(),
        Some(Refusal::Replaced) => t("elev-restart").into(),
        None => e.to_string(),
    }
}

pub fn reveal_label() -> &'static str {
    if cfg!(target_os = "macos") { t("reveal-finder") } else { t("reveal-explorer") }
}

/// gpui-component's own words (input menus, dialog buttons) follow ours where it has them.
pub fn component_locale() {
    let code = match heft_i18n::lang().code {
        "zh-Hans" => "zh-CN",
        "zh-Hant" => "zh-TW",
        c @ ("ru" | "pt-BR" | "it") => c,
        _ => "en",
    };
    gpui_kit::component::set_locale(code);
}
