//! The models an agent offers, asked from the agent itself and kept per agent version in
//! `<data>/harness/models.json` (asked again when the version changes or on "refresh list").
//!
//! Claude Code: the `initialize` control request of its stream-json protocol (what the Agent SDK's
//! supportedModels() uses); no message is sent, so no model runs and nothing is spent. Codex:
//! `codex debug models`, the catalog its own picker shows. The same file keeps the model lists of API
//! providers (their /models), under "api-<provider>".

use super::proc;
use crate::backend::{AgentModel, Harness, Via};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::process::Stdio;
use std::time::Duration;

/// Recommended first: Heft runs Claude Code on Sonnet unless the person picks another.
const CLAUDE_DEFAULT: &str = "sonnet";

fn m(id: &str, label: &str) -> AgentModel {
    AgentModel { id: id.into(), label: label.into(), listed: true }
}

/// Until the agent answered: Claude Code's family aliases (they follow the newest model of each), Codex's
/// own default.
pub fn fallback(via: Via) -> Vec<AgentModel> {
    match via {
        Via::Claude => vec![m(CLAUDE_DEFAULT, "Sonnet"), m("opus", "Opus"), m("fable", "Fable"), m("haiku", "Haiku")],
        _ => vec![m("", "")],
    }
}

fn file() -> std::path::PathBuf {
    super::dir().join("models.json")
}

fn load_all() -> BTreeMap<String, Value> {
    std::fs::read(file()).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default()
}

fn store(key: &str, v: Value) {
    let mut all = load_all();
    all.insert(key.to_string(), v);
    let _ = std::fs::create_dir_all(super::dir());
    let _ = std::fs::write(file(), serde_json::to_vec_pretty(&all).unwrap_or_default());
}

fn key(via: Via) -> &'static str {
    match via {
        Via::Claude => "claude",
        Via::Codex => "codex",
        Via::Engine => "engine",
    }
}

/// The list kept for this agent version.
pub fn cached(via: Via, version: &str) -> Option<Vec<AgentModel>> {
    let v = load_all().remove(key(via))?;
    (v["version"] == version).then(|| serde_json::from_value(v["models"].clone()).ok()).flatten()
}

pub fn save(via: Via, version: &str, models: &[AgentModel]) {
    store(key(via), json!({ "version": version, "models": models }));
}

/// Ask the agent (a few seconds; on a background thread). None: it could not tell.
pub fn fetch(h: &Harness) -> Option<Vec<AgentModel>> {
    let list = match h.via {
        Via::Claude => claude(h)?,
        Via::Codex => codex(h)?,
        Via::Engine => return None,
    };
    (!list.is_empty()).then_some(list)
}

fn claude(h: &Harness) -> Option<Vec<AgentModel>> {
    let mut c = proc::command(&h.exe);
    c.args(["-p", "--input-format", "stream-json", "--output-format", "stream-json", "--verbose", "--setting-sources="]);
    c.current_dir(super::dir()).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
    let _ = std::fs::create_dir_all(super::dir());
    let mut child = c.spawn().ok()?;
    let tree = proc::Tree::adopt(&child);
    let mut stdin = child.stdin.take()?;
    let _ = writeln!(stdin, "{}", json!({ "type": "control_request", "request_id": "heft-models", "request": { "subtype": "initialize" } }));
    drop(stdin);
    let out = child.stdout.take()?;
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            if let Ok(v) = serde_json::from_str::<Value>(&line) {
                if v["type"] == "control_response" {
                    let _ = tx.send(v);
                    return;
                }
            }
        }
    });
    let reply = rx.recv_timeout(Duration::from_secs(30)).ok();
    tree.kill();
    let _ = child.wait();
    tree.done();
    let models = reply?["response"]["response"]["models"].as_array()?.clone();
    let mut list: Vec<AgentModel> = models
        .iter()
        // "default" is the account's own pick (often the priciest); Heft's default is Sonnet.
        .filter(|x| x["value"].as_str().is_some_and(|v| !v.is_empty() && v != "default"))
        .map(|x| m(x["value"].as_str().unwrap_or(""), x["displayName"].as_str().unwrap_or("")))
        .collect();
    // The recommended one first.
    if let Some(i) = list.iter().position(|x| x.id == CLAUDE_DEFAULT) {
        let s = list.remove(i);
        list.insert(0, s);
    }
    Some(list)
}

fn codex(h: &Harness) -> Option<Vec<AgentModel>> {
    let mut c = proc::command(&h.exe);
    c.args(["debug", "models"]);
    let (_, out) = proc::output(c, Duration::from_secs(20))?;
    let v: Value = serde_json::from_str(&out).ok()?;
    let mut all: Vec<&Value> = v["models"].as_array()?.iter().collect();
    all.sort_by_key(|x| x["priority"].as_i64().unwrap_or(i64::MAX));
    // "" = Codex's own default, then its catalog: listed ones as its picker shows them, hidden ones searchable.
    Some(
        std::iter::once(m("", ""))
            .chain(all.iter().filter_map(|x| {
                let slug = x["slug"].as_str()?;
                Some(AgentModel { id: slug.into(), label: x["display_name"].as_str().unwrap_or(slug).into(), listed: x["visibility"] == "list" })
            }))
            .collect(),
    )
}

/// An API provider's model ids, kept from the last working key.
pub fn api_cached(provider: &str) -> Vec<String> {
    load_all().remove(&format!("api-{provider}")).and_then(|v| serde_json::from_value(v).ok()).unwrap_or_default()
}

pub fn api_save(provider: &str, ids: &[String]) {
    store(&format!("api-{provider}"), json!(ids));
}
