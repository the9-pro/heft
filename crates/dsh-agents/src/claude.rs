//! Claude Code headless: `claude -p` with stream-json output, its events turned into the chat's.
//!
//! Locked down by its own flags: built-in tools only WebSearch or none at all (`--tools`), the app's MCP
//! server only (`--mcp-config` + `--strict-mcp-config`), nothing outside the allow list and no permission
//! prompts (`--permission-mode dontAsk`), no user or project settings, hooks, CLAUDE.md or skills
//! (`--setting-sources ""`, `--disable-slash-commands`), the app's own system prompt.

use crate::App;
use crate::run::{Out, Turn};
use dsh_qjs::Event;
use serde_json::{Value, json};
use std::path::Path;

pub fn args(app: &App, t: &Turn, mcp_config: &Path, prompt_file: &Path) -> Vec<String> {
    let mut a: Vec<String> = ["-p", "--output-format", "stream-json", "--verbose", "--include-partial-messages"].map(String::from).to_vec();
    if !t.model.is_empty() {
        a.push(format!("--model={}", t.model));
    }
    let allowed = format!("{}*", app.prefix());
    if app.web_search {
        a.extend(["--tools".into(), "WebSearch".into(), "--allowedTools".into(), allowed, "WebSearch".into()]);
    } else {
        // `=` with nothing after: no built-in tool at all.
        a.extend(["--tools=".into(), "--allowedTools".into(), allowed]);
    }
    a.extend(["--permission-mode", "dontAsk"].map(String::from));
    a.extend(["--mcp-config".into(), mcp_config.to_string_lossy().into_owned(), "--strict-mcp-config".into()]);
    // `=` with nothing after: no empty argument (cmd.exe would mangle it for claude.cmd).
    a.extend(["--setting-sources=".into(), "--disable-slash-commands".into()]);
    a.extend(["--system-prompt-file".into(), prompt_file.to_string_lossy().into_owned()]);
    if let Some(id) = &t.resume {
        a.extend(["--resume".into(), id.clone()]);
    }
    a
}

/// The MCP config file: the app's attach proxy with the bridge's address. The token is not in it: the
/// proxy inherits it from Claude's environment.
pub fn mcp_config(app: &App, addr: &str) -> String {
    let mut args: Vec<&str> = app.attach_args.to_vec();
    args.push(addr);
    let mut servers = serde_json::Map::new();
    servers.insert(app.name.into(), json!({ "type": "stdio", "command": app.exe, "args": args }));
    json!({ "mcpServers": servers }).to_string()
}

/// Claude's WebSearch shows like the engine's own web_search.
fn tool(name: &str, input: &Value) -> (String, Value) {
    match name {
        "WebSearch" => ("web_search".into(), json!({ "query": input["query"] })),
        "WebFetch" => ("web_read".into(), json!({ "url": input["url"] })),
        _ => (name.to_string(), input.clone()),
    }
}

/// Text of a tool_result's content: a string or text blocks (images are left to the chat's `look`).
fn result_text(app: &App, c: &Value) -> String {
    let t = match c {
        Value::String(s) => s.clone(),
        Value::Array(parts) => parts.iter().filter_map(|p| p["text"].as_str()).collect::<Vec<_>>().join("\n"),
        _ => String::new(),
    };
    app.strip_note(t)
}

pub struct Mapper(pub &'static App);

impl crate::run::Mapper for Mapper {
    fn line(&mut self, v: &Value, out: &mut Vec<Out>) {
        match v["type"].as_str().unwrap_or("") {
            "system" if v["subtype"] == "init" => {
                if let Some(s) = v["session_id"].as_str() {
                    out.push(Out::Session(s.to_string()));
                }
                if let Some(m) = v["model"].as_str() {
                    out.push(Out::Model(m.to_string()));
                }
                if std::env::var_os(self.0.trace_env).is_some() {
                    eprintln!("[Claude Code] tools: {}", v["tools"]);
                }
            }
            "stream_event" => {
                let e = &v["event"];
                match e["type"].as_str().unwrap_or("") {
                    "message_start" => out.push(Out::Ev(Event::StepStart {})),
                    "content_block_delta" => {
                        let d = &e["delta"];
                        match (d["type"].as_str(), d["text"].as_str(), d["thinking"].as_str()) {
                            (Some("text_delta"), Some(t), _) => out.push(Out::Ev(Event::TextDelta { text: t.to_string() })),
                            (Some("thinking_delta"), _, Some(t)) if !t.is_empty() => out.push(Out::Ev(Event::ReasoningDelta { text: t.to_string() })),
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
            "assistant" => {
                for c in v["message"]["content"].as_array().into_iter().flatten() {
                    match c["type"].as_str().unwrap_or("") {
                        "text" => out.push(Out::Ev(Event::Assistant { text: c["text"].as_str().unwrap_or("").to_string(), reasoning: None, tool_calls: Vec::new(), usage: None })),
                        "tool_use" => {
                            let (name, args) = tool(c["name"].as_str().unwrap_or(""), &c["input"]);
                            out.push(Out::Ev(Event::ToolCall { id: c["id"].as_str().unwrap_or("").to_string(), name, args }));
                        }
                        _ => {}
                    }
                }
            }
            "user" => {
                for c in v["message"]["content"].as_array().into_iter().flatten().filter(|c| c["type"] == "tool_result") {
                    out.push(Out::Ev(Event::ToolResult {
                        id: c["tool_use_id"].as_str().unwrap_or("").to_string(),
                        name: String::new(),
                        output: result_text(self.0, &c["content"]),
                        is_error: c["is_error"].as_bool().unwrap_or(false),
                    }));
                }
            }
            "result" => {
                let failed = v["is_error"].as_bool().unwrap_or(false) || v["subtype"].as_str().is_some_and(|s| s != "success");
                let why = v["result"].as_str().filter(|r| !r.is_empty()).map(str::to_string)
                    .or_else(|| v["errors"].as_array().map(|e| e.iter().filter_map(Value::as_str).collect::<Vec<_>>().join("; ")))
                    .unwrap_or_else(|| v["subtype"].as_str().unwrap_or("error").to_string());
                out.push(Out::End(failed.then_some(why)));
            }
            _ => {}
        }
    }
}
