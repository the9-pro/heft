//! How the person's Claude Code reaches its model. Turns run without the user's settings (no hooks,
//! permissions or CLAUDE.md), but a gateway, a proxy, a cloud provider or a key helper is often set up
//! exactly there, so those entries alone are taken from `settings.json` and given to every Claude Code
//! this crate starts: the sign-in check and the turn see the same.

use crate::{App, detect, store};
use serde_json::{Value, json};
use std::process::Command;

/// `env` entries about the connection and the account.
fn wanted(key: &str) -> bool {
    const PREFIXES: &[&str] = &["ANTHROPIC_", "CLAUDE_CODE_USE_", "CLAUDE_CODE_CLIENT_", "AWS_", "GOOGLE_", "VERTEX_REGION_"];
    const NAMES: &[&str] = &["CLAUDE_CODE_OAUTH_TOKEN", "CLOUD_ML_REGION", "GCLOUD_PROJECT", "NODE_EXTRA_CA_CERTS"];
    PREFIXES.iter().any(|p| key.starts_with(p))
        || NAMES.contains(&key)
        || key.to_ascii_uppercase().ends_with("_PROXY")
        || (key.starts_with("CLAUDE_CODE_SKIP_") && key.ends_with("_AUTH"))
}

fn settings() -> Option<Value> {
    let dir = std::env::var_os("CLAUDE_CONFIG_DIR").filter(|d| !d.is_empty()).map(Into::into).or_else(|| Some(detect::home()?.join(".claude")))?;
    serde_json::from_slice(&std::fs::read(dir.join("settings.json")).ok()?).ok()
}

/// Values go through the environment only: some are secrets.
pub fn apply(app: &App, cmd: &mut Command) {
    let Some(s) = settings() else { return };
    for (k, v) in s["env"].as_object().into_iter().flatten().filter(|(k, _)| wanted(k)) {
        match v {
            Value::String(v) => cmd.env(k, v),
            Value::Number(_) | Value::Bool(_) => cmd.env(k, v.to_string()),
            _ => continue,
        };
    }
    // A command, not a value: it has no environment variable of its own.
    if let Some(helper) = s["apiKeyHelper"].as_str().filter(|h| !h.is_empty()) {
        let file = app.run_dir().join("auth.json");
        if store::write(app, &file, json!({ "apiKeyHelper": helper }).to_string().as_bytes()).is_ok() {
            cmd.arg("--settings").arg(file);
        }
    }
}
