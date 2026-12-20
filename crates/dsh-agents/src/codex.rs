//! Codex headless: `codex exec --json` (and `codex exec resume <id>`), its events turned into the chat's.
//!
//! Locked down by its own flags: no user config, rules, plugins or MCP servers (`--ignore-user-config`,
//! `--ignore-rules`), the shell and the other tools that touch the computer switched off (`--disable`,
//! only features this version knows; a version whose list lacks the shell ones is not run at all, see
//! `LOCKS`), a read-only sandbox (`--sandbox`) with no approvals, the app's MCP server, live web
//! search only if the app wants it, the app's instructions as developer instructions. Codex still reads the person's global
//! `~/.codex/AGENTS.md` (it has no switch for that).

use crate::App;
use crate::run::{Out, Turn};
use dsh_qjs::Event;
use serde_json::{Value, json};

/// Features that must be in this version's list (and so get switched off) before Codex runs at all.
pub const LOCKS: &[&str] = &["shell_tool", "unified_exec"];

/// Codex features that reach outside the app's tools (and its background daemon).
const OFF: &[&str] = &[
    "shell_tool", "unified_exec", "daemon_auto_start", "daemon_updates", "view_image", "image_generation", "browser_use", "browser_use_external", "in_app_browser",
    "computer_use", "apps", "plugins", "multi_agent", "multi_agent_v2", "goals", "hooks", "sleep_tool", "tool_suggest", "memories",
];

/// A TOML basic string (JSON's escapes are valid TOML).
fn toml(s: &str) -> String {
    serde_json::to_string(s).unwrap_or_default()
}

pub fn args(app: &App, t: &Turn, features: &[String]) -> Vec<String> {
    // Read-only sandbox as its own flag (exec-level, before `resume`, which has none of its own).
    let mut a: Vec<String> = ["exec", "--sandbox", "read-only"].map(String::from).to_vec();
    match &t.resume {
        Some(id) => a.extend(["resume".into(), id.clone()]),
        // Only a fresh exec takes it (multi_agent is switched off for both anyway).
        None if features.iter().any(|f| f == "cli:no-subagents") => a.push("--no-subagents".into()),
        None => {}
    }
    a.extend(["--json", "--ignore-user-config", "--ignore-rules", "--skip-git-repo-check"].map(String::from));
    let strict: &[&str] = if app.strict { crate::codex_lock::LOCKS } else { &[] };
    for f in OFF.iter().chain(strict).filter(|f| features.iter().any(|k| k == *f)) {
        a.extend(["--disable".into(), f.to_string()]);
    }
    let n = app.name;
    let attach: Vec<String> = app.attach_args.iter().map(|s| toml(s)).chain([toml(&t.addr)]).collect();
    let mut cfg = vec![
        // Again as config: `exec resume` has no --sandbox of its own.
        "sandbox_mode=\"read-only\"".to_string(),
        "approval_policy=\"never\"".into(),
        format!("web_search=\"{}\"", if app.web_search { "live" } else { "disabled" }),
        format!("mcp_servers.{n}.command={}", toml(&app.exe)),
        format!("mcp_servers.{n}.args=[{}]", attach.join(", ")),
        // The bridge token reaches the proxy from Codex's environment, never on a command line.
        format!("mcp_servers.{n}.env_vars=[{}]", toml(app.token_env)),
        // The app's tools that change its state would wait for an approval nobody can give headless.
        format!("mcp_servers.{n}.default_tools_approval_mode=\"approve\""),
        format!("developer_instructions={}", toml(&t.system)),
    ];
    if app.strict {
        cfg.push(format!("model_catalog_json={}", toml(&crate::codex_lock::catalog_path(app).to_string_lossy())));
    }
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
fn content_text(app: &App, r: &Value) -> String {
    app.strip_note(r["content"].as_array().into_iter().flatten().filter_map(|p| p["text"].as_str()).collect::<Vec<_>>().join("\n"))
}

pub struct Mapper {
    pub app: &'static App,
    /// Calls shown as started (others are shown when they complete).
    started: Vec<String>,
    error: Option<String>,
}

impl Mapper {
    pub fn new(app: &'static App) -> Mapper {
        Mapper { app, started: Vec::new(), error: None }
    }

    fn call(&self, item: &Value) -> Option<(String, Value)> {
        match item["type"].as_str()? {
            // Codex's own resource helpers (server "codex") are not the app's business.
            "mcp_tool_call" if item["server"] == self.app.name => Some((format!("{}{}", self.app.prefix(), item["tool"].as_str()?), item["arguments"].clone())),
            // A search starts before its query is known (shown once it is); opening a page has only an address.
            "web_search" => [&item["query"], &item["action"]["url"]].into_iter().filter_map(Value::as_str).find(|q| !q.is_empty()).map(|q| ("web_search".into(), json!({ "query": q }))),
            _ => None,
        }
    }
}

/// What Codex's own web search found: a line per result.
fn found(item: &Value) -> String {
    item["results"].as_array().into_iter().flatten().filter_map(|r| Some(format!("{}: {}", r["title"].as_str()?, r["url"].as_str()?))).collect::<Vec<_>>().join("\n")
}

impl crate::run::Mapper for Mapper {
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
                if let Some((name, args)) = self.call(item) {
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
                    if let Some((name, args)) = self.call(item) {
                        if !self.started.contains(&id) {
                            out.push(Out::Ev(Event::ToolCall { id: id.clone(), name, args }));
                        }
                        let err = item["error"]["message"].as_str().map(str::to_string);
                        let failed = err.is_some() || item["status"] == "failed";
                        let output = err.unwrap_or_else(|| if item["type"] == "web_search" { found(item) } else { content_text(self.app, &item["result"]) });
                        out.push(Out::Ev(Event::ToolResult { id, name: String::new(), output, is_error: failed }));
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
