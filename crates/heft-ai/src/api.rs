//! API keys of providers other than DeepSeek. The engine already speaks them: its pi-ai adapter serves
//! the route `pi-main` (Anthropic Messages or OpenAI Chat Completions, with pi-ai's catalog of Claude and
//! GPT models for limits and reasoning levels). Heft writes that route's profile (endpoint, protocol,
//! model, which stored key) into the engine's settings; DeepSeek keeps its own adapter (`deepseek-official`).
//! Each provider's key is stored under its own reference, so switching back keeps it.

use crate::KeyCheck;
use crate::backend::{ApiConf, ApiProvider};
use dsh_qjs::Handle;
use serde_json::{Value, json};
use std::time::Duration;

/// The engine's pi-ai route Heft configures, and its model group in `models/catalog`.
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

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(10))).http_status_as_error(false).build().into()
}

/// Does the key work? DeepSeek: the balance; OpenRouter: its key info; others: their model list (no tokens spent).
pub fn check(conf: &ApiConf, key: &str) -> KeyCheck {
    let a = agent();
    let resp = match conf.provider {
        ApiProvider::DeepSeek => a.get("https://api.deepseek.com/user/balance").header("Authorization", &format!("Bearer {key}")).call(),
        // OpenRouter's model list is public: its key endpoint is what checks the key.
        ApiProvider::OpenRouter => a.get(&format!("{}/key", conf.base())).header("Authorization", &format!("Bearer {key}")).call(),
        ApiProvider::Anthropic => a.get(&format!("{}/v1/models", conf.base().trim_end_matches("/v1"))).header("x-api-key", key).header("anthropic-version", "2023-06-01").call(),
        _ => a.get(&format!("{}/models", conf.base())).header("Authorization", &format!("Bearer {key}")).call(),
    };
    let Ok(mut resp) = resp else { return KeyCheck::Offline };
    match resp.status().as_u16() {
        200 if conf.provider == ApiProvider::DeepSeek => {
            let v: Value = resp.body_mut().read_to_string().ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
            let b = &v["balance_infos"][0];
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

/// The provider's model ids for suggestions in the model field (after a key worked). Empty for DeepSeek
/// (its route has its own list) or when the list could not be read.
pub fn models(conf: &ApiConf, key: &str) -> Vec<String> {
    let a = agent();
    let resp = match conf.provider {
        ApiProvider::DeepSeek => return Vec::new(),
        ApiProvider::Anthropic => a.get(&format!("{}/v1/models?limit=1000", conf.base().trim_end_matches("/v1"))).header("x-api-key", key).header("anthropic-version", "2023-06-01").call(),
        _ => a.get(&format!("{}/models", conf.base())).header("Authorization", &format!("Bearer {key}")).call(),
    };
    let Ok(mut resp) = resp else { return Vec::new() };
    if resp.status().as_u16() != 200 {
        return Vec::new();
    }
    let v: Value = resp.body_mut().with_config().limit(16 << 20).read_to_string().ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    let mut ids: Vec<String> = v["data"].as_array().into_iter().flatten().filter_map(|m| m["id"].as_str().map(str::to_string)).collect();
    ids.sort();
    ids.dedup();
    ids
}
