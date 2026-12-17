//! One language's messages, parsed once from its Fluent file into a flat
//! lookup table. Supported Fluent: text, `{ $var }`, `{ "literal" }` and
//! plural selects `{ $n -> [one] … *[other] … }` (CLDR categories or exact
//! numbers). Everything else is reported by tools/check-locales.

use fluent_syntax::ast::{self, Expression, InlineExpression, PatternElement, VariantKey};
use std::collections::HashMap;

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Cat {
    Zero,
    One,
    Two,
    Few,
    Many,
    Other,
}

impl Cat {
    pub fn parse(s: &str) -> Option<Cat> {
        Some(match s {
            "zero" => Cat::Zero,
            "one" => Cat::One,
            "two" => Cat::Two,
            "few" => Cat::Few,
            "many" => Cat::Many,
            "other" => Cat::Other,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            Cat::Zero => "zero",
            Cat::One => "one",
            Cat::Two => "two",
            Cat::Few => "few",
            Cat::Many => "many",
            Cat::Other => "other",
        }
    }

}

pub fn cat_of(c: intl_pluralrules::PluralCategory) -> Cat {
        use intl_pluralrules::PluralCategory as P;
        match c {
            P::ZERO => Cat::Zero,
            P::ONE => Cat::One,
            P::TWO => Cat::Two,
            P::FEW => Cat::Few,
            P::MANY => Cat::Many,
            P::OTHER => Cat::Other,
        }
}

pub enum Key {
    /// A plural category ("one", "few") or, for a text argument, the text itself.
    Ident(&'static str),
    Num(f64),
}

pub enum El {
    Text(&'static str),
    Var(&'static str),
    Select { var: &'static str, variants: Vec<(Key, Vec<El>)>, default: usize },
}

pub struct Msg {
    /// The whole text when the message has no placeholders (what `t` returns).
    pub plain: Option<&'static str>,
    pub els: Vec<El>,
}

pub struct Catalog {
    pub msgs: HashMap<&'static str, Msg>,
    plural: Option<Plural>,
}

/// CLDR cardinal rules of a language.
pub struct Plural {
    rules: intl_pluralrules::PluralRules,
    /// Hebrew: CLDR 42 (2022) dropped "many" (20, 30…), which intl_pluralrules still has; such numbers are "other".
    no_many: bool,
}

impl Plural {
    pub fn select(&self, n: f64) -> Cat {
        let r = if n.fract() == 0. && n.abs() < 1e15 { self.rules.select(n as i64) } else { self.rules.select(n) };
        match r.map(cat_of).unwrap_or(Cat::Other) {
            Cat::Many if self.no_many => Cat::Other,
            c => c,
        }
    }
}

pub fn plural_rules(code: &str) -> Option<Plural> {
    use intl_pluralrules::{PluralRuleType, PluralRules};
    let lang = code.split('-').next().unwrap_or(code);
    let lang = if lang == "qps" { "en" } else { lang };
    let rules = PluralRules::create(lang.parse::<unic_langid::LanguageIdentifier>().ok()?, PluralRuleType::CARDINAL).ok()?;
    Some(Plural { rules, no_many: lang == "he" })
}

fn leak(s: String) -> &'static str {
    Box::leak(s.into_boxed_str())
}

/// Fluent string literal escapes: \" \\ \uXXXX \UXXXXXX.
pub fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut it = s.chars();
    while let Some(c) = it.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match it.next() {
            Some(n @ ('u' | 'U')) => {
                let len = if n == 'u' { 4 } else { 6 };
                let hex: String = it.by_ref().take(len).collect();
                out.extend(u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32));
            }
            Some(o) => out.push(o),
            None => {}
        }
    }
    out
}

fn pattern(p: &ast::Pattern<&'static str>, map: &dyn Fn(&'static str) -> &'static str) -> Vec<El> {
    let mut out = Vec::new();
    for e in &p.elements {
        match e {
            PatternElement::TextElement { value } => out.push(El::Text(map(value))),
            PatternElement::Placeable { expression } => out.extend(expr(expression, map)),
        }
    }
    out
}

fn expr(e: &Expression<&'static str>, map: &dyn Fn(&'static str) -> &'static str) -> Option<El> {
    match e {
        Expression::Inline(i) => inline(i, map),
        Expression::Select { selector, variants } => {
            let InlineExpression::VariableReference { id } = selector else { return None };
            let mut default = 0;
            let vs = variants
                .iter()
                .enumerate()
                .map(|(ix, v)| {
                    if v.default {
                        default = ix;
                    }
                    let key = match &v.key {
                        VariantKey::Identifier { name } => Key::Ident(name),
                        VariantKey::NumberLiteral { value } => value.parse().map_or(Key::Ident(value), Key::Num),
                    };
                    (key, pattern(&v.value, map))
                })
                .collect();
            Some(El::Select { var: id.name, variants: vs, default })
        }
    }
}

fn inline(i: &InlineExpression<&'static str>, map: &dyn Fn(&'static str) -> &'static str) -> Option<El> {
    match i {
        InlineExpression::VariableReference { id } => Some(El::Var(id.name)),
        InlineExpression::StringLiteral { value } => Some(El::Text(map(leak(unescape(value))))),
        InlineExpression::NumberLiteral { value } => Some(El::Text(value)),
        InlineExpression::Placeable { expression } => expr(expression, map),
        _ => None,
    }
}

impl Catalog {
    /// `map` rewrites every piece of text (the pseudo-locale stretches English with it).
    pub fn parse(code: &str, source: &'static str, map: &dyn Fn(&'static str) -> &'static str) -> Catalog {
        let res = match fluent_syntax::parser::parse(source) {
            Ok(r) => r,
            Err((r, errs)) => {
                eprintln!("heft-i18n: {code}.ftl has {} syntax errors (run tools/check-locales)", errs.len());
                r
            }
        };
        let mut msgs = HashMap::new();
        for e in &res.body {
            let ast::Entry::Message(m) = e else { continue };
            let Some(v) = &m.value else { continue };
            let els = pattern(v, map);
            let plain = match els.as_slice() {
                [] => Some(""),
                [El::Text(t)] => Some(*t),
                _ if els.iter().all(|e| matches!(e, El::Text(_))) => {
                    Some(leak(els.iter().map(|e| if let El::Text(t) = e { *t } else { "" }).collect()))
                }
                _ => None,
            };
            msgs.insert(m.id.name, Msg { plain, els });
        }
        Catalog { msgs, plural: plural_rules(code) }
    }

    pub fn category(&self, n: f64) -> Cat {
        let Some(p) = &self.plural else { return if n == 1. { Cat::One } else { Cat::Other } };
        p.select(n)
    }
}
