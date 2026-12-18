//! Conversations held through an agent: the agent keeps its own session (resumed by id), Heft keeps
//! what the chat showed, as the engine's events, one JSON line each, in `harness/chats/<id>.jsonl`
//! (first line: which agent). A renamed conversation has its title in `<id>.title`.

use crate::ChatEntry;
use crate::backend::Via;
use dsh_qjs::Event;
use serde_json::json;
use std::io::{BufRead, Write};
use std::path::PathBuf;

fn dir() -> PathBuf {
    super::dir().join("chats")
}

/// A session id is the agent's (uuid-like); anything else is not a file name of ours.
fn file(id: &str, ext: &str) -> Option<PathBuf> {
    (!id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')).then(|| dir().join(format!("{id}.{ext}")))
}

/// Add a turn's events.
pub fn append(id: &str, via: Via, events: &[Event]) {
    let Some(p) = file(id, "jsonl") else { return };
    let _ = std::fs::create_dir_all(dir());
    let new = !p.exists();
    let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&p) else { return };
    let mut buf = Vec::new();
    if new {
        let _ = writeln!(buf, "{}", json!({ "via": via }));
    }
    for e in events {
        if let Ok(s) = serde_json::to_string(e) {
            let _ = writeln!(buf, "{s}");
        }
    }
    let _ = f.write_all(&buf);
}

/// The agent of a conversation of ours, if it is one.
pub fn via(id: &str) -> Option<Via> {
    let f = std::fs::File::open(file(id, "jsonl")?).ok()?;
    let first = std::io::BufReader::new(f).lines().next()?.ok()?;
    serde_json::from_value(serde_json::from_str::<serde_json::Value>(&first).ok()?["via"].clone()).ok()
}

pub fn load(id: &str) -> Option<(Via, Vec<Event>)> {
    let text = std::fs::read_to_string(file(id, "jsonl")?).ok()?;
    let mut lines = text.lines();
    let via = serde_json::from_value(serde_json::from_str::<serde_json::Value>(lines.next()?).ok()?["via"].clone()).ok()?;
    Some((via, lines.filter_map(|l| serde_json::from_str(l).ok()).collect()))
}

pub fn rename(id: &str, title: &str) {
    if let Some(p) = file(id, "title") {
        let _ = std::fs::write(p, title);
    }
}

fn title(id: &str, text: &str) -> Option<String> {
    if let Some(t) = file(id, "title").and_then(|p| std::fs::read_to_string(p).ok()).filter(|t| !t.trim().is_empty()) {
        return Some(t.trim().to_string());
    }
    // The first message, shortened.
    let first = text.lines().skip(1).find_map(|l| match serde_json::from_str::<Event>(l) {
        Ok(Event::User { text }) => Some(text),
        _ => None,
    })?;
    let first = crate::lang::strip(&first);
    let first = if first == crate::ANALYZE_PROMPT { heft_i18n::t("ai-analyze").to_string() } else { first.split_whitespace().collect::<Vec<_>>().join(" ") };
    Some(if first.chars().count() > 60 { first.chars().take(59).collect::<String>() + "…" } else { first })
}

/// Our conversations, any order.
pub fn list() -> Vec<ChatEntry> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir()).into_iter().flatten().flatten() {
        let p = e.path();
        if p.extension().is_none_or(|x| x != "jsonl") {
            continue;
        }
        let Some(id) = p.file_stem().and_then(|s| s.to_str()).map(str::to_string) else { continue };
        let Ok(text) = std::fs::read_to_string(&p) else { continue };
        let Some(via) = text.lines().next().and_then(|l| serde_json::from_str::<serde_json::Value>(l).ok()).and_then(|v| serde_json::from_value(v["via"].clone()).ok()) else { continue };
        let updated = e.metadata().ok().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_millis() as f64);
        out.push(ChatEntry { title: title(&id, &text), id, updated, via });
    }
    out
}
