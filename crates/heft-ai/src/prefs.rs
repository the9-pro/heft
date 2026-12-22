//! Where the assistant keeps its files, and what the chat remembers between
//! runs (`assistant.json`): model, reasoning level, the conversation to
//! reopen, hidden conversations, the last four characters of the key, what
//! the assistant works through (agent or API key) and the API provider.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::path::PathBuf;

pub use dsh_app::heft::data_dir;

/// The engine's own store (sessions, settings, the sealed key, bytecode cache).
pub fn engine_dir() -> PathBuf {
    data_dir().join("engine")
}

/// Treemap pictures `look` made, so restored conversations show them again.
pub fn looks_dir() -> PathBuf {
    data_dir().join("looks")
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    pub model: String,
    pub effort: String,
    pub details: bool,
    pub last_session: Option<String>,
    pub hidden: Vec<String>,
    /// Last four characters of the DeepSeek key (other providers: `key_hints`).
    pub key_hint: String,
    pub key_hints: std::collections::BTreeMap<String, String>,
    pub backend: crate::Backend,
    pub claude_model: Option<String>,
    pub codex_model: Option<String>,
    pub api: crate::ApiConf,
    /// As this window last read or wrote them: what differs is this window's change.
    #[serde(skip)]
    seen: Value,
}

/// Put what changed from `was` to `now` over what the file holds; lists change by their items.
fn merge(file: &mut Map<String, Value>, was: &Value, now: &Value) {
    let Some(new) = now.as_object() else { return };
    for (k, n) in new {
        let w = &was[k];
        match (file.get_mut(k), n) {
            (Some(Value::Array(f)), Value::Array(n)) => {
                let was = |x: &Value| w.as_array().is_some_and(|w| w.contains(x));
                f.retain(|x| n.contains(x) || !was(x));
                for x in n.iter().filter(|x| !was(x)) {
                    if !f.contains(x) {
                        f.push(x.clone());
                    }
                }
            }
            (Some(Value::Object(f)), Value::Object(_)) if k == "key_hints" => merge(f, w, n),
            (Some(_), _) if n == w => {}
            _ => {
                file.insert(k.clone(), n.clone());
            }
        }
    }
    for k in was.as_object().into_iter().flat_map(Map::keys).filter(|k| !new.contains_key(*k)) {
        file.remove(k);
    }
}

fn path() -> PathBuf {
    data_dir().join("assistant.json")
}

impl Prefs {
    pub fn load() -> Prefs {
        let mut p: Prefs = std::fs::read_to_string(path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
        p.seen = serde_json::to_value(&p).unwrap_or_default();
        p
    }

    /// Only this window's changes: another Heft window writes the same file. Called on the driver thread,
    /// never the UI thread.
    pub fn save(&mut self) {
        let p = path();
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let now = serde_json::to_value(&*self).unwrap_or_default();
        let mut file: Map<String, Value> = std::fs::read(&p).ok().and_then(|b| serde_json::from_slice(&b).ok()).unwrap_or_default();
        merge(&mut file, &self.seen, &now);
        let tmp = p.with_extension(format!("{}.tmp", std::process::id()));
        if std::fs::write(&tmp, serde_json::to_vec_pretty(&file).unwrap_or_default()).is_ok() && std::fs::rename(&tmp, &p).is_ok() {
            self.seen = now;
        }
    }
}

/// Keep the newest `keep` pictures.
pub fn prune_looks(keep: usize) {
    let mut files: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(looks_dir())
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .collect();
    if files.len() <= keep {
        return;
    }
    files.sort();
    for (_, p) in &files[..files.len() - keep] {
        let _ = std::fs::remove_file(p);
    }
}
