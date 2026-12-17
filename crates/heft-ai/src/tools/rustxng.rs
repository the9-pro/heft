//! Web search through a local RustXNG metasearch process, spoken to as an MCP
//! server over stdin/stdout. The process is started on first use and kept.
//!
//! Location: env `HEFT_RUSTXNG` (folder holding `rustxng(.exe)` and
//! `settings.local.toml`), else the same key in `heft.env` next to the
//! executable. Other `NAME=value` lines of `heft.env` go into the search
//! process's environment. No folder or no executable: `search` returns `None`
//! and the caller falls back to plain HTML search.

use parking_lot::Mutex;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Write};
use std::path::PathBuf;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

const CALL_TIMEOUT: Duration = Duration::from_secs(25);

struct Proc {
    child: Child,
    stdin: ChildStdin,
    lines: Receiver<String>,
    next_id: u64,
}

static PROC: Mutex<Option<Proc>> = Mutex::new(None);

/// `NAME=value` lines of the optional `heft.env` beside the executable (`#` starts a comment).
fn local_env() -> Vec<(String, String)> {
    let Some(file) = std::env::current_exe().ok().and_then(|e| Some(e.parent()?.join("heft.env"))) else { return Vec::new() };
    let text = std::fs::read_to_string(file).unwrap_or_default();
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split_once('='))
        .map(|(k, v)| (k.trim().to_string(), v.trim().to_string()))
        .collect()
}

fn dir(local: &[(String, String)]) -> Option<PathBuf> {
    let from_file = || local.iter().find(|(k, _)| k == "HEFT_RUSTXNG").map(|(_, v)| v.into());
    let dir = PathBuf::from(std::env::var_os("HEFT_RUSTXNG").or_else(from_file)?);
    let exe = dir.join(if cfg!(windows) { "rustxng.exe" } else { "rustxng" });
    exe.is_file().then_some(dir)
}

fn spawn() -> Option<Proc> {
    let local = local_env();
    let dir = dir(&local)?;
    let mut cmd = Command::new(dir.join(if cfg!(windows) { "rustxng.exe" } else { "rustxng" }));
    cmd.arg("mcp").current_dir(&dir).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    if dir.join("settings.local.toml").is_file() {
        cmd.args(["--config", "settings.local.toml"]);
    }
    cmd.envs(local.iter().filter(|(k, _)| k != "HEFT_RUSTXNG").map(|(k, v)| (k, v)));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
    }
    let mut child = cmd.spawn().ok()?;
    let stdin = child.stdin.take()?;
    let stdout = child.stdout.take()?;
    let (tx, lines) = channel();
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if tx.send(line).is_err() {
                break;
            }
        }
    });
    let mut p = Proc { child, stdin, lines, next_id: 1 };
    p.request(
        "initialize",
        json!({ "protocolVersion": "2024-11-05", "capabilities": {}, "clientInfo": { "name": "heft", "version": "0.1" } }),
    )?;
    writeln!(p.stdin, "{}", json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })).ok()?;
    Some(p)
}

impl Proc {
    /// One JSON-RPC request; `None` on a broken pipe or a timeout.
    fn request(&mut self, method: &str, params: Value) -> Option<Value> {
        let id = self.next_id;
        self.next_id += 1;
        writeln!(self.stdin, "{}", json!({ "jsonrpc": "2.0", "id": id, "method": method, "params": params })).ok()?;
        self.stdin.flush().ok()?;
        let deadline = std::time::Instant::now() + CALL_TIMEOUT;
        loop {
            let left = deadline.checked_duration_since(std::time::Instant::now())?;
            let line = self.lines.recv_timeout(left).ok()?;
            let Ok(msg) = serde_json::from_str::<Value>(&line) else { continue };
            if msg.get("id").and_then(Value::as_u64) == Some(id) {
                return msg.get("result").cloned();
            }
        }
    }
}

/// Search results as `{title, url, snippet}` rows. `None` when RustXNG is not
/// installed or did not answer (the process is dropped and restarted next time).
pub fn search(query: &str) -> Option<Vec<Value>> {
    let mut guard = PROC.lock();
    if guard.is_none() {
        *guard = spawn();
    }
    let p = guard.as_mut()?;
    let Some(result) = p.request("tools/call", json!({ "name": "search", "arguments": { "query": query, "limit": 8 } })) else {
        if let Some(mut dead) = guard.take() {
            let _ = dead.child.kill();
        }
        return None;
    };
    let data = result.get("structuredContent").cloned().or_else(|| {
        let text = result.get("content")?.get(0)?.get("text")?.as_str()?;
        serde_json::from_str(text).ok()
    })?;
    let rows = data
        .get("results")?
        .as_array()?
        .iter()
        .filter_map(|r| {
            let url = r.get("url")?.as_str()?;
            let title = r.get("title").and_then(Value::as_str).unwrap_or("");
            let snippet: String = r.get("snippet").and_then(Value::as_str).unwrap_or("").chars().take(300).collect();
            let mut row = json!({ "title": title, "url": url, "snippet": snippet });
            if let Some(date) = r.get("published_date").and_then(Value::as_str).filter(|d| !d.is_empty()) {
                row["date"] = json!(date);
            }
            Some(row)
        })
        .collect();
    Some(rows)
}
