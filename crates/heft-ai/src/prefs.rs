//! Where the assistant keeps its files, and what the chat remembers between
//! runs (`assistant.json`): model, reasoning level, the conversation to
//! reopen, hidden conversations, the last four characters of the key, what
//! the assistant works through (agent or API key) and the API provider.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Heft's per-user data folder: %LOCALAPPDATA%\Heft, ~/Library/Application Support/Heft.
/// HEFT_DATA_DIR overrides it (a fresh profile for tests).
pub fn data_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("HEFT_DATA_DIR") {
        return PathBuf::from(d);
    }
    let base = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA").map(PathBuf::from)
    } else if cfg!(target_os = "macos") {
        std::env::var_os("HOME").map(|h| PathBuf::from(h).join("Library/Application Support"))
    } else {
        std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
    };
    base.unwrap_or_else(std::env::temp_dir).join("Heft")
}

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
}

fn path() -> PathBuf {
    data_dir().join("assistant.json")
}

impl Prefs {
    pub fn load() -> Prefs {
        std::fs::read_to_string(path()).ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default()
    }

    /// Called on the driver thread, never the UI thread.
    pub fn save(&self) {
        let p = path();
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let tmp = p.with_extension("tmp");
        if std::fs::write(&tmp, serde_json::to_vec_pretty(self).unwrap_or_default()).is_ok() {
            let _ = std::fs::rename(&tmp, &p);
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
