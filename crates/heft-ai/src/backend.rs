//! What runs the assistant's turns: the in-process engine with an API key (DeepSeek directly, or OpenAI,
//! Anthropic, OpenRouter and any OpenAI-compatible address through the engine's pi-ai route), or a coding
//! agent already installed and signed in on the computer (Claude Code, Codex), driven headless.

use serde::{Deserialize, Serialize};

/// The person's choice in the settings ("what the assistant works through").
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Backend {
    /// A key typed in Heft wins; without one, the first signed-in agent (Claude Code, then Codex).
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
    /// The in-process engine with the key of `ApiProvider`.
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

/// Where an API key goes.
#[derive(Copy, Clone, Debug, Default, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ApiProvider {
    #[default]
    DeepSeek,
    OpenAi,
    Anthropic,
    OpenRouter,
    /// Any OpenAI-compatible endpoint: base URL and model typed by the person.
    Custom,
}

pub struct ProviderInfo {
    pub id: ApiProvider,
    /// Product name, not translated ("Custom" is translated by the app).
    pub label: &'static str,
    /// Credential reference in the engine's store; one per provider, so switching keeps each key.
    pub key_ref: &'static str,
    /// Endpoint ("" for Custom: typed). DeepSeek goes through its own adapter.
    pub base: &'static str,
    /// pi-ai wire protocol.
    pub api: &'static str,
    /// Suggested model ("" for Custom).
    pub model: &'static str,
    pub keys_url: &'static str,
}

pub const PROVIDERS: [ProviderInfo; 5] = [
    ProviderInfo { id: ApiProvider::DeepSeek, label: "DeepSeek", key_ref: "DSH_NATIVE_API_KEY", base: "https://api.deepseek.com", api: "", model: "deepseek-flash", keys_url: "https://platform.deepseek.com/api_keys" },
    ProviderInfo { id: ApiProvider::OpenAi, label: "OpenAI", key_ref: "HEFT_OPENAI_API_KEY", base: "https://api.openai.com/v1", api: "openai-completions", model: "gpt-6.2-sol", keys_url: "https://platform.openai.com/api-keys" },
    ProviderInfo { id: ApiProvider::Anthropic, label: "Anthropic", key_ref: "HEFT_ANTHROPIC_API_KEY", base: "https://api.anthropic.com", api: "anthropic-messages", model: "claude-sonnet-5-5", keys_url: "https://console.anthropic.com/settings/keys" },
    ProviderInfo { id: ApiProvider::OpenRouter, label: "OpenRouter", key_ref: "HEFT_OPENROUTER_API_KEY", base: "https://openrouter.ai/api/v1", api: "openai-completions", model: "anthropic/claude-sonnet-5.5", keys_url: "https://openrouter.ai/settings/keys" },
    ProviderInfo { id: ApiProvider::Custom, label: "OpenAI-compatible", key_ref: "HEFT_CUSTOM_API_KEY", base: "", api: "openai-completions", model: "", keys_url: "" },
];

impl ApiProvider {
    pub fn info(self) -> &'static ProviderInfo {
        PROVIDERS.iter().find(|p| p.id == self).expect("every provider is listed")
    }
}

/// The API settings the person typed (base URL and model matter for all but DeepSeek).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ApiConf {
    pub provider: ApiProvider,
    /// Endpoint: required for Custom; for the others an override of the provider's (empty = theirs).
    pub base: String,
    /// Model for OpenAI, Anthropic, OpenRouter, Custom ("" = the provider's suggestion).
    pub model: String,
}

impl ApiConf {
    /// Only a custom endpoint is typed; the others always go to their provider's own address.
    pub fn base(&self) -> String {
        let b = if self.provider == ApiProvider::Custom { self.base.trim() } else { self.provider.info().base };
        b.trim_end_matches('/').to_string()
    }

    pub fn model(&self) -> String {
        let m = self.model.trim();
        if m.is_empty() { self.provider.info().model.to_string() } else { m.to_string() }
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
    /// Heft can lock this installation down (Codex: its shell can be switched off and the real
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
