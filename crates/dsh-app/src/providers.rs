//! API providers a key can be for. The engine already speaks them: DeepSeek through its own adapter
//! (`deepseek-official`), the others through its pi-ai adapter on the route `pi-main` (Anthropic Messages
//! or OpenAI Chat Completions, with pi-ai's catalog of Claude and GPT models for limits and reasoning
//! levels). An app writes that route's profile (endpoint, protocol, model, which stored key) into the
//! engine's settings. Each provider's key is stored under its own reference, so switching back keeps it.

use dsh_qjs::Handle;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::time::Duration;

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

/// What the provider said about a key just saved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KeyCheck {
    #[default]
    None,
    Checking,
    /// The key works; the account balance as text ("12.50 USD"), or empty.
    Ok(String),
    /// The provider refused the key.
    Rejected,
    /// The provider could not be reached; the key is saved but unverified.
    Offline,
}

/// The engine's pi-ai route an app configures, and its model group in `models/catalog`.
pub const PI_ROUTE: &str = "pi-main";
pub const DEEPSEEK_ROUTE: &str = "deepseek-official";
/// A model pi-ai's catalog does not size gets these.
const FOREIGN_CONTEXT: u64 = 200_000;
const FOREIGN_MAX_TOKENS: u64 = 32_000;

/// The model group of the provider in the engine's catalog.
pub fn route(conf: &ApiConf) -> &'static str {
    if conf.provider == ApiProvider::DeepSeek { DEEPSEEK_ROUTE } else { PI_ROUTE }
}

/// The pi-ai profile for `conf` (None for DeepSeek, or when the endpoint or model is missing).
pub fn profile(conf: &ApiConf) -> Option<Value> {
    if conf.provider == ApiProvider::DeepSeek {
        return None;
    }
    let (base, model) = (conf.base(), conf.model());
    if base.is_empty() || model.is_empty() {
        return None;
    }
    let info = conf.provider.info();
    // The Anthropic SDK adds /v1/messages itself; the OpenAI one keeps /v1 and adds /chat/completions.
    let base = if info.api == "anthropic-messages" { base.trim_end_matches("/v1").to_string() } else { base };
    Some(json!({
        "displayName": info.label,
        "api": info.api,
        "baseURL": base,
        "apiKeyEnv": info.key_ref,
        "models": [{ "id": model }],
        "defaultContextWindow": FOREIGN_CONTEXT,
        "defaultMaxTokens": FOREIGN_MAX_TOKENS,
    }))
}

/// Point the engine's pi-ai route at `conf` (or switch it off for DeepSeek).
pub fn apply(h: &Handle, conf: &ApiConf) -> Result<(), String> {
    let providers = match profile(conf) {
        Some(p) => json!({ PI_ROUTE: p }),
        None => json!({}),
    };
    h.rpc("settings/replace", json!({ "ns": "llm-pi-ai", "section": { "providers": providers } })).wait().map(|_| ())
}

/// GET on the engine's own path to the network: a key that checks out here also works in a turn.
fn get(url: &str, headers: &[(&str, &str)]) -> Result<(u16, Value), String> {
    let (status, body) = dsh_qjs::http_get(url, headers, Duration::from_secs(10), 16 << 20)?;
    Ok((status, serde_json::from_slice(&body).unwrap_or_default()))
}

/// The credential stored for a custom server that needs no key: the route reads one all the same.
pub const NO_KEY: &str = "none";

/// Does the key work? DeepSeek: the balance; OpenRouter: its key info; others: their model list (no tokens spent).
pub fn check(conf: &ApiConf, key: &str) -> KeyCheck {
    let bearer = format!("Bearer {key}");
    let auth = [("Authorization", bearer.as_str())];
    let resp = match conf.provider {
        ApiProvider::DeepSeek => get("https://api.deepseek.com/user/balance", &auth),
        // OpenRouter's model list is public: its key endpoint is what checks the key.
        ApiProvider::OpenRouter => get(&format!("{}/key", conf.base()), &auth),
        ApiProvider::Anthropic => get(&format!("{}/v1/models", conf.base().trim_end_matches("/v1")), &[("x-api-key", key), ("anthropic-version", "2023-06-01")]),
        _ => get(&format!("{}/models", conf.base()), &auth),
    };
    let Ok((status, v)) = resp else { return KeyCheck::Offline };
    match status {
        200 if conf.provider == ApiProvider::DeepSeek => {
            // One entry per currency: the one with money in it.
            let infos = v["balance_infos"].as_array().map(Vec::as_slice).unwrap_or_default();
            let b = infos.iter().find(|b| b["total_balance"].as_str().is_some_and(|n| !zero_balance(n))).or(infos.first()).unwrap_or(&Value::Null);
            KeyCheck::Ok(match (b["total_balance"].as_str(), b["currency"].as_str()) {
                (Some(n), Some(c)) => format!("{n} {c}"),
                _ => String::new(),
            })
        }
        200 => KeyCheck::Ok(String::new()),
        401 | 403 => KeyCheck::Rejected,
        _ => KeyCheck::Offline,
    }
}

/// A balance as `KeyCheck::Ok` tells it ("0.00 USD") with nothing left.
pub fn zero_balance(b: &str) -> bool {
    b.split_whitespace().next().and_then(|n| n.parse::<f64>().ok()).is_some_and(|n| n <= 0.)
}

/// The provider's model ids for suggestions in a model field (after a key worked). Empty for DeepSeek
/// (its route has its own list) or when the list could not be read.
pub fn models(conf: &ApiConf, key: &str) -> Vec<String> {
    let resp = match conf.provider {
        ApiProvider::DeepSeek => return Vec::new(),
        ApiProvider::Anthropic => get(&format!("{}/v1/models?limit=1000", conf.base().trim_end_matches("/v1")), &[("x-api-key", key), ("anthropic-version", "2023-06-01")]),
        _ => get(&format!("{}/models", conf.base()), &[("Authorization", &format!("Bearer {key}"))]),
    };
    let Ok((200, v)) = resp else { return Vec::new() };
    let mut ids: Vec<String> = v["data"].as_array().into_iter().flatten().filter_map(|m| m["id"].as_str().map(str::to_string)).collect();
    ids.sort();
    ids.dedup();
    ids
}
