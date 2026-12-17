//! Quiet human lines for the assistant's actions in the chat: "Looking at
//! C:\Users" while it runs, "Looked at C:\Users" when done, in the UI language.

use crate::i18n::{Arg, t, tf};
use serde_json::Value;

#[derive(Copy, Clone, Eq, PartialEq)]
pub enum State {
    Running,
    Done,
    Failed,
}

/// Last path component, for "what is in AppData".
fn leaf(p: &str) -> String {
    let p = p.trim_end_matches(['\\', '/']);
    let name = p.rsplit(['\\', '/']).next().unwrap_or(p);
    if name.is_empty() || name.ends_with(':') { p.to_string() + if p.ends_with(':') { "\\" } else { "" } } else { name.to_string() }
}

fn arg<'a>(a: &'a Value, k: &str) -> Option<&'a str> {
    a.get(k).and_then(Value::as_str).filter(|s| !s.trim().is_empty())
}

fn clip(s: &str, n: usize) -> String {
    let s = s.trim();
    if s.chars().count() <= n { s.to_string() } else { s.chars().take(n).collect::<String>() + "…" }
}

/// Catalog keys of the running and the done phrase, and the one placeholder some of them take.
fn phrase_keys(name: &str, a: &Value) -> (&'static str, &'static str, Option<(&'static str, String)>) {
    let path = || ("path", arg(a, "path").map(leaf).unwrap_or_default());
    match name {
        "overview" => ("act-overview-run", "act-overview-done", None),
        "list" | "top" => ("act-list-run", "act-list-done", Some(path())),
        "describe" => ("act-describe-run", "act-describe-done", Some(path())),
        "find" => {
            let what = arg(a, "ext").map(|e| format!(".{e}")).or_else(|| arg(a, "category").map(str::to_string)).or_else(|| arg(a, "name").map(|n| clip(n, 24)));
            match what {
                Some(w) => ("act-find-run", "act-find-done", Some(("what", w))),
                None => ("act-find-files-run", "act-find-files-done", None),
            }
        }
        "detect" => ("act-detect-run", "act-detect-done", None),
        "query" => ("act-query-run", "act-query-done", None),
        "look" => match arg(a, "path") {
            Some(_) => ("act-look-run", "act-look-done", Some(path())),
            None => ("act-look-disk-run", "act-look-disk-done", None),
        },
        "read_image" => ("act-image-run", "act-image-done", None),
        "installed_apps" => ("act-apps-run", "act-apps-done", None),
        "web_search" => ("act-web-search-run", "act-web-search-done", Some(("query", clip(arg(a, "query").unwrap_or(""), 40)))),
        "web_read" => {
            let host = arg(a, "url").and_then(|u| u.split("//").nth(1)).and_then(|r| r.split('/').next()).unwrap_or("").to_string();
            ("act-web-read-run", "act-web-read-done", Some(("host", host)))
        }
        "flag" => ("act-flag-run", "act-flag-done", Some(("title", clip(arg(a, "title").unwrap_or(""), 40)))),
        "unflag" => ("act-unflag-run", "act-unflag-done", Some(("title", clip(arg(a, "title").unwrap_or(""), 40)))),
        "highlight" => ("act-highlight-run", "act-highlight-done", Some(path())),
        "summary" => ("act-summary-run", "act-summary-done", None),
        "tip" => ("act-tip-run", "act-tip-done", None),
        "clear" => ("act-clear-run", "act-clear-done", None),
        "skill" | "Skill" | "load_skill" => ("act-skill-run", "act-skill-done", None),
        "read" | "Read" | "read_file" => ("act-read-run", "act-read-done", None),
        _ => ("act-other-run", "act-other-done", Some(("name", name.to_string()))),
    }
}

fn phrase(key: &'static str, var: &Option<(&'static str, String)>) -> String {
    match var {
        Some((k, v)) => tf(key, &[(k, Arg::Str(v))]),
        None => t(key).to_string(),
    }
}

pub fn tool_line(name: &str, args: &Value, state: State) -> String {
    let (running, done, var) = phrase_keys(name, args);
    match state {
        State::Running => phrase(running, &var),
        State::Done => phrase(done, &var),
        State::Failed => {
            let done = phrase(done, &var);
            // "Failed: looked inside X"; German nouns keep their capital.
            let done = if heft_i18n::lang().code == "de" { done } else { lower_first(&done) };
            tf("act-failed", &[("action", Arg::Str(&done))])
        }
    }
}

fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_lowercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

pub fn thinking_line(running: bool) -> &'static str {
    t(if running { "act-thinking-run" } else { "act-thinking-done" })
}

/// "0.8 s", "12 s".
pub fn duration(ms: u64) -> String {
    crate::i18n::seconds(ms as f64 / 1000.)
}

/// "4 actions · 6 s" for a finished turn's collapsed block.
pub fn actions_summary(n: usize, ms: u64) -> String {
    let words = tf("act-count", &[("n", n.into())]);
    if ms > 0 { format!("{words} · {}", duration(ms)) } else { words }
}

/// The assistant's status while it works: its own words, or the running phrase when it is only a tool's name.
pub fn status_line(text: &str) -> String {
    if !text.is_empty() && text.bytes().all(|b| b.is_ascii_lowercase() || b == b'_') && phrase_keys(text, &Value::Null).0 != "act-other-run" {
        return tool_line(text, &Value::Null, State::Running);
    }
    text.to_string()
}
