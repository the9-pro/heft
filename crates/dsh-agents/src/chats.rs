//! Conversations held through an agent: the agent keeps its own session (resumed by id), the app keeps
//! what the chat showed, as the engine's events, one JSON line each, in `<App::dir>/chats/<id>.jsonl`
//! (first line: which agent). A renamed conversation has its title in `<id>.title`.

use crate::App;
use crate::backend::Via;
use crate::store;
use dsh_qjs::Event;
use serde_json::{Value, json};
use std::io::{BufRead, Read, Seek, SeekFrom, Write};
use std::path::PathBuf;

fn dir(app: &App) -> PathBuf {
    app.dir.join("chats")
}

/// A session id is the agent's (uuid-like); anything else is not a file name of ours.
fn file(app: &App, id: &str, ext: &str) -> Option<PathBuf> {
    (!id.is_empty() && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')).then(|| dir(app).join(format!("{id}.{ext}")))
}

/// Add a turn's events.
pub fn append(app: &App, id: &str, via: Via, events: &[Event]) {
    let Some(p) = file(app, id, "jsonl") else { return };
    let mut buf = Vec::new();
    match last_byte(&p) {
        None => {
            let _ = writeln!(buf, "{}", json!({ "via": via }));
        }
        // The app died in the middle of a line: only that line is lost.
        Some(b) if b != b'\n' => buf.push(b'\n'),
        Some(_) => {}
    }
    for e in events {
        if let Ok(s) = serde_json::to_string(e) {
            let _ = writeln!(buf, "{s}");
        }
    }
    let _ = store::append(app, &p, &buf);
}

/// None: no file, or an empty one.
fn last_byte(p: &std::path::Path) -> Option<u8> {
    let mut f = std::fs::File::open(p).ok()?;
    f.seek(SeekFrom::End(-1)).ok()?;
    let mut b = [0u8; 1];
    f.read_exact(&mut b).ok()?;
    Some(b[0])
}

/// The conversation goes on under another session id: the agent lost the old one (`session_lost`).
pub fn change_id(app: &App, from: &str, to: &str) {
    for ext in ["jsonl", "title"] {
        if let (Some(a), Some(b)) = (file(app, from, ext), file(app, to, ext))
            && !b.exists()
        {
            let _ = store::carry(app, &a, &b);
        }
    }
}

/// An agent's error saying it no longer has the session it was asked to resume.
pub fn session_lost(error: &str) -> bool {
    // Claude Code; Codex.
    error.contains("No conversation found") || error.contains("no rollout found")
}

fn via_of(first: &str) -> Option<Via> {
    serde_json::from_value(serde_json::from_str::<Value>(first).ok()?["via"].clone()).ok()
}

/// The agent of a conversation of ours, if it is one.
pub fn via(app: &App, id: &str) -> Option<Via> {
    let f = std::fs::File::open(file(app, id, "jsonl")?).ok()?;
    let first = std::io::BufReader::new(f).lines().next()?.ok()?;
    via_of(&first)
}

pub fn load(app: &App, id: &str) -> Option<(Via, Vec<Event>)> {
    let text = std::fs::read_to_string(file(app, id, "jsonl")?).ok()?;
    let mut lines = text.lines();
    let via = via_of(lines.next()?)?;
    Some((via, lines.filter_map(|l| serde_json::from_str(l).ok()).collect()))
}

pub fn rename(app: &App, id: &str, title: &str) {
    if let Some(p) = file(app, id, "title") {
        let _ = store::write(app, &p, title.as_bytes());
    }
}

/// A conversation of ours as a list shows it.
pub struct Entry {
    pub id: String,
    pub via: Via,
    /// Ms since the epoch.
    pub updated: Option<f64>,
    /// The title it was renamed to.
    pub title: Option<String>,
    /// The first message, as sent.
    pub first: Option<String>,
}

/// Our conversations, any order.
pub fn list(app: &App) -> Vec<Entry> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(dir(app)).into_iter().flatten().flatten() {
        let p = e.path();
        if p.extension().is_none_or(|x| x != "jsonl") {
            continue;
        }
        let Some(id) = p.file_stem().and_then(|s| s.to_str()).map(str::to_string) else { continue };
        let Ok(text) = std::fs::read_to_string(&p) else { continue };
        let Some(via) = text.lines().next().and_then(via_of) else { continue };
        let updated = e.metadata().ok().and_then(|m| m.modified().ok()).and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_millis() as f64);
        let title = file(app, &id, "title").and_then(|p| std::fs::read_to_string(p).ok()).map(|t| t.trim().to_string()).filter(|t| !t.is_empty());
        let first = text.lines().skip(1).find_map(|l| match serde_json::from_str::<Event>(l) {
            Ok(Event::User { text }) => Some(text),
            _ => None,
        });
        out.push(Entry { id, via, updated, title, first });
    }
    out
}
