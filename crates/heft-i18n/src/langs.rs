//! The languages Heft is prepared for: codes, own names, number punctuation.
//! A language shows up in the picker once `locales/<code>.ftl` exists.

pub struct Lang {
    /// File name and `HEFT_LANG` value: "en", "pt-BR", "zh-Hans".
    pub code: &'static str,
    /// The language's own name, as the picker lists it.
    pub name: &'static str,
    /// English name, for the assistant's instructions ("Write in Russian").
    pub english: &'static str,
    /// Written right to left: long text blocks are aligned to the right (the window layout stays left to right).
    pub rtl: bool,
    pub decimal: char,
    /// Thousands separator.
    pub group: char,
    /// Indian grouping: 12,34,567.
    pub indian: bool,
    /// 4-digit numbers stay ungrouped (Spanish, Polish: 1234 but 12 345).
    pub min_group2: bool,
}

const fn l(code: &'static str, name: &'static str, english: &'static str, decimal: char, group: char) -> Lang {
    Lang { code, name, english, rtl: false, decimal, group, indian: false, min_group2: false }
}

const NB: char = '\u{a0}';

pub static LANGS: &[Lang] = &[
    l("en", "English", "English", '.', ','),
    l("ru", "Русский", "Russian", ',', NB),
    l("zh-Hans", "简体中文", "Simplified Chinese", '.', ','),
    l("zh-Hant", "繁體中文", "Traditional Chinese", '.', ','),
    Lang { min_group2: true, ..l("es", "Español", "Spanish", ',', '.') },
    l("pt-BR", "Português (Brasil)", "Brazilian Portuguese", ',', '.'),
    l("de", "Deutsch", "German", ',', '.'),
    l("fr", "Français", "French", ',', NB),
    l("ja", "日本語", "Japanese", '.', ','),
    l("ko", "한국어", "Korean", '.', ','),
    l("it", "Italiano", "Italian", ',', '.'),
    l("tr", "Türkçe", "Turkish", ',', '.'),
    Lang { min_group2: true, ..l("pl", "Polski", "Polish", ',', NB) },
    l("uk", "Українська", "Ukrainian", ',', NB),
    l("id", "Bahasa Indonesia", "Indonesian", ',', '.'),
    l("vi", "Tiếng Việt", "Vietnamese", ',', '.'),
    Lang { indian: true, ..l("hi", "हिन्दी", "Hindi", '.', ',') },
    Lang { indian: true, ..l("bn", "বাংলা", "Bengali", '.', ',') },
    l("th", "ไทย", "Thai", '.', ','),
    l("nl", "Nederlands", "Dutch", ',', '.'),
    Lang { rtl: true, ..l("ar", "العربية", "Arabic", '.', ',') },
    Lang { rtl: true, ..l("fa", "فارسی", "Persian", '.', ',') },
    Lang { rtl: true, ..l("he", "עברית", "Hebrew", '.', ',') },
    Lang { rtl: true, ..l("ur", "اردو", "Urdu", '.', ',') },
    // Pseudo-locale for layout checks: English stretched by ~40% with accents. Only through HEFT_LANG=qps.
    l("qps", "Ƥšéûðö", "English", '.', ','),
];

pub const EN: usize = 0;
pub const PSEUDO: usize = LANGS.len() - 1;

pub fn index(code: &str) -> Option<usize> {
    LANGS.iter().position(|l| l.code.eq_ignore_ascii_case(code))
}

/// A system locale ("ru-RU", "zh-TW", "pt-PT", "iw") to one of ours, if any.
pub fn from_locale(loc: &str) -> Option<usize> {
    let loc = loc.replace('_', "-");
    let mut parts = loc.split('-');
    let lang = parts.next()?.to_ascii_lowercase();
    let rest: Vec<String> = parts.map(|p| p.to_ascii_lowercase()).collect();
    let code = match lang.as_str() {
        "zh" => {
            if rest.iter().any(|p| p == "hant" || p == "tw" || p == "hk" || p == "mo") { "zh-Hant" } else { "zh-Hans" }
        }
        "pt" => "pt-BR",
        "iw" => "he",
        "in" => "id",
        "qps" => return None,
        other => other,
    };
    index(code)
}
