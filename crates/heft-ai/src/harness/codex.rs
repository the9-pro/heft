//! Codex headless: `codex exec --json` (and `codex exec resume <id>`), its events turned into the chat's.
//!
//! Locked down by its own flags: no user config, rules, plugins or MCP servers (`--ignore-user-config`,
//! `--ignore-rules`), the shell and the other tools that touch the computer switched off (`--disable`,
//! only features this version knows; a version whose list lacks the shell ones is not run at all, see
//! `LOCKS`), a read-only sandbox (`--sandbox`) with no approvals, Heft's MCP server and live
//! web search, Heft's instructions as developer instructions. Codex still reads the person's global
//! `~/.codex/AGENTS.md` (it has no switch for that).

use super::{Out, Turn};
use dsh_qjs::Event;
use serde_json::{Value, json};

/// Features that must be in this version's list (and so get switched off) before Codex runs at all.
pub const LOCKS: &[&str] = &["shell_tool", "unified_exec"];

/// Codex features that reach outside Heft's tools (and its background daemon).
const OFF: &[&str] = &[
    "shell_tool", "unified_exec", "daemon_auto_start", "daemon_updates", "view_image", "image_generation", "browser_use", "browser_use_external", "in_app_browser",
    "computer_use", "apps", "plugins", "multi_agent", "multi_agent_v2", "goals", "hooks", "sleep_tool", "tool_suggest", "memories",
];

/// A TOML basic string (JSON's escapes are valid TOML).
fn toml(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_default()
}

pub fn args(t: &Turn, features: &[String]) -> Vec<String> {
    // Read-only sandbox as its own flag (exec-level, before `resume`, which has none of its own).
    let mut a: Vec<String> = ["exec", "--sandbox", "read-only"].map(String::from).to_vec();
    match &t.resume {
        Some(id) => a.extend(["resume".into(), id.clone()]),
        // Only a fresh exec takes it (multi_agent is switched off for both anyway).
        None if features.iter().any(|f| f == "cli:no-subagents") => a.push("--no-subagents".into()),
        None => {}
    }
    a.extend(["--json", "--ignore-user-config", "--ignore-rules", "--skip-git-repo-check"].map(String::from));
    for f in OFF.iter().filter(|f| features.iter().any(|k| k == *f)) {
        a.extend(["--disable".into(), f.to_string()]);
    }
    let mut cfg = vec![
        // Again as config: `exec resume` has no --sandbox of its own.
        "sandbox_mode=\"read-only\"".to_string(),
        "approval_policy=\"never\"".into(),
        "web_search=\"live\"".into(),
        format!("mcp_servers.heft.command={}", toml(&t.exe)),
        format!("mcp_servers.heft.args=[\"mcp\", \"--attach\", {}]", toml(&t.addr)),
        // The bridge token reaches the proxy from Codex's environment, never on a command line.
        "mcp_servers.heft.env_vars=[\"HEFT_ATTACH_TOKEN\"]".into(),
        // Heft's tools that change its findings would wait for an approval nobody can give headless.
        "mcp_servers.heft.default_tools_approval_mode=\"approve\"".into(),
        format!("developer_instructions={}", toml(&t.system)),
    ];
    if !t.model.is_empty() {
        a.push(format!("--model={}", t.model));
    }
    for c in cfg.drain(..) {
        a.extend(["-c".into(), c]);
    }
    // The prompt comes on stdin.
    a.push("-".into());
    a
}

/// Text of an MCP result's content blocks.
fn content_text(r: &Value) -> String {
    super::strip_note(r["content"].as_array().into_iter().flatten().filter_map(|p| p["text"].as_str()).collect::<Vec<_>>().join("\n"))
}

#[derive(Default)]
pub struct Mapper {
    /// Calls shown as started (others are shown when they complete).
    started: Vec<String>,
    error: Option<String>,
}

impl Mapper {
    fn call(item: &Value) -> Option<(String, Value)> {
        match item["type"].as_str()? {
            // Codex's own resource helpers (server "codex") are not Heft's business.
            "mcp_tool_call" if item["server"] == "heft" => Some((format!("mcp__heft__{}", item["tool"].as_str()?), item["arguments"].clone())),
            "web_search" => Some(("web_search".into(), json!({ "query": item["query"] }))),
            _ => None,
        }
    }
}

impl super::Mapper for Mapper {
    fn line(&mut self, v: &Value, out: &mut Vec<Out>) {
        let item = &v["item"];
        let id = item["id"].as_str().unwrap_or("").to_string();
        match v["type"].as_str().unwrap_or("") {
            "thread.started" => {
                if let Some(t) = v["thread_id"].as_str() {
                    out.push(Out::Session(t.to_string()));
                }
            }
            "item.started" => {
                if let Some((name, args)) = Self::call(item) {
                    self.started.push(id.clone());
                    out.push(Out::Ev(Event::ToolCall { id, name, args }));
                }
            }
            "item.completed" => match item["type"].as_str().unwrap_or("") {
                "agent_message" => {
                    out.push(Out::Ev(Event::StepStart {}));
                    out.push(Out::Ev(Event::Assistant { text: item["text"].as_str().unwrap_or("").to_string(), reasoning: None, tool_calls: Vec::new(), usage: None }));
                }
                "reasoning" => {
                    if let Some(t) = item["text"].as_str().filter(|t| !t.trim().is_empty()) {
                        out.push(Out::Ev(Event::ReasoningDelta { text: t.to_string() }));
                    }
                }
                _ => {
                    if let Some((name, args)) = Self::call(item) {
                        if !self.started.contains(&id) {
                            out.push(Out::Ev(Event::ToolCall { id: id.clone(), name, args }));
                        }
                        let err = item["error"]["message"].as_str().map(str::to_string);
                        let failed = err.is_some() || item["status"] == "failed";
                        out.push(Out::Ev(Event::ToolResult { id, name: String::new(), output: err.unwrap_or_else(|| content_text(&item["result"])), is_error: failed }));
                    }
                }
            },
            "turn.completed" => out.push(Out::End(None)),
            "turn.failed" => {
                let e = v["error"]["message"].as_str().map(str::to_string).or(self.error.take()).unwrap_or_else(|| "the turn failed".into());
                out.push(Out::End(Some(e)));
            }
            "error" => self.error = v["message"].as_str().map(str::to_string),
            _ => {}
        }
    }
}
