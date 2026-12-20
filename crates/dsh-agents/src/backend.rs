//! What runs the assistant's turns: the in-process engine with an API key, or a coding agent already
//! installed and signed in on the computer (Claude Code, Codex), driven headless.

use serde::{Deserialize, Serialize};

/// The person's choice in the settings ("what the assistant works through").
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Backend {
    /// A key typed in the app wins; without one, the first signed-in agent (Claude Code, then Codex).
    #[default]
    Auto,
    Claude,
    Codex,
    Key,
}

impl Backend {
    pub fn parse(s: &str) -> Option<Backend> {
        Some(match s.trim().to_ascii_lowercase().as_str() {
            "auto" => Backend::Auto,
            "claude" => Backend::Claude,
            "codex" => Backend::Codex,
            "key" | "api" | "engine" => Backend::Key,
            _ => return None,
        })
    }
}

/// What actually runs a turn.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Via {
    /// The in-process engine with an API key.
    Engine,
    Claude,
    Codex,
}

impl Via {
    /// Product name, not translated.
    pub fn label(self) -> &'static str {
        match self {
            Via::Engine => "API",
            Via::Claude => "Claude Code",
            Via::Codex => "Codex",
        }
    }
}

/// A model an agent offers, as it names it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentModel {
    /// What goes to `--model` ("" = the agent's own default).
    pub id: String,
    /// Human name ("" = use the id).
    pub label: String,
    /// Shown in the list (false: only in search, e.g. Codex's hidden ones).
    pub listed: bool,
}

/// A coding agent found on this computer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Harness {
    pub via: Via,
    pub exe: std::path::PathBuf,
    /// Empty: only the executable was found, nothing was run yet (`detect::locate`).
    pub version: String,
    /// None when the check could not tell.
    pub signed_in: Option<bool>,
    /// Models to offer, the recommended one first: the agent's own list (cached per version), or a
    /// fallback until it came.
    pub models: Vec<AgentModel>,
    /// `models` is the agent's own list for this version (not the fallback, not an older version's).
    pub models_fresh: bool,
    /// Codex: feature names this version knows (only these are passed to --disable).
    pub features: Vec<String>,
    /// The app can lock this installation down (Codex: its shell can be switched off and the real
    /// executable is known). An unsupported one is never started.
    pub supported: bool,
}

impl Harness {
    pub fn usable(&self) -> bool {
        self.supported && self.signed_in != Some(false)
    }

    /// The model to use when the person chose none.
    pub fn default_model(&self) -> String {
        self.models.first().map(|m| m.id.clone()).unwrap_or_default()
    }
}

/// What the next turn runs through. `key_present`: the selected provider has a key in the store.
/// None: nothing can run (no key and no agent): the chat asks for a key.
pub fn resolve(choice: Backend, key_present: bool, harnesses: &[Harness]) -> Option<Via> {
    match choice {
        Backend::Key => Some(Via::Engine),
        Backend::Claude => Some(Via::Claude),
        Backend::Codex => Some(Via::Codex),
        Backend::Auto if key_present => Some(Via::Engine),
        // An agent found but not signed in would fail the turn: Auto skips it, and one whose sign-in is
        // confirmed goes before one that could not tell.
        Backend::Auto => {
            let pick = |confirmed: bool| [Via::Claude, Via::Codex].into_iter().find(|v| harnesses.iter().any(|h| h.via == *v && h.usable() && (!confirmed || h.signed_in == Some(true))));
            pick(true).or_else(|| pick(false))
        }
    }
}
