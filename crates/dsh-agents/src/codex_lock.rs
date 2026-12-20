//! Strict apps (`App::strict`): Codex gets no tool that runs code or touches files, not just a model
//! told not to use one. Newer Codex models run in "code mode": every tool, the app's MCP tools too,
//! is reached only through a JavaScript `exec` tool, and `apply_patch` (edits files, and reads them to
//! do so) sits beside them; which tools a model gets comes from Codex's model catalog. So the catalog
//! (`codex debug models`) is copied with direct tools, no shell, no `apply_patch`, no node REPL and no
//! extra tools, and given back with `model_catalog_json`; the code-mode host is switched off as well.
//! A version whose catalog lacks those fields, or whose feature list lacks the host switch, is not run.

use crate::{App, proc, store};
use serde_json::Value;
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

/// Feature switches a strict app needs on top of `codex::LOCKS`.
pub const LOCKS: &[&str] = &["code_mode_host"];

/// Catalog fields rewritten per model; all must be present, or the version is not locked down.
const FIELDS: &[&str] = &["tool_mode", "apply_patch_tool_type", "shell_type", "experimental_supported_tools"];

pub fn catalog_path(app: &App) -> PathBuf {
    app.dir.join("codex-catalog.json")
}

/// Write the locked catalog for this Codex. Err: this version cannot be locked down this way.
pub fn write_catalog(app: &App, mut cmd: Command) -> Result<(), String> {
    cmd.args(["debug", "models"]);
    let (_, out) = proc::output(cmd, Duration::from_secs(30)).ok_or("codex debug models did not answer")?;
    let mut v: Value = serde_json::from_str(&out).map_err(|e| format!("model catalog: {e}"))?;
    let models = v["models"].as_array_mut().filter(|m| !m.is_empty()).ok_or("model catalog has no models")?;
    for m in models.iter_mut() {
        let m = m.as_object_mut().ok_or("model catalog entry is not an object")?;
        if let Some(f) = FIELDS.iter().find(|f| !m.contains_key(**f)) {
            return Err(format!("model catalog lacks `{f}`"));
        }
        m.insert("tool_mode".into(), "direct".into());
        m.insert("apply_patch_tool_type".into(), Value::Null);
        m.insert("shell_type".into(), "disabled".into());
        m.insert("experimental_supported_tools".into(), Value::Array(Vec::new()));
        m.insert("node_repl_disabled".into(), true.into());
        // Not web search: that is the `web_search` setting, and a locked Codex still searches when the app asks.
        m.insert("supports_search_tool".into(), false.into());
    }
    store::write(app, &catalog_path(app), v.to_string().as_bytes())
}
