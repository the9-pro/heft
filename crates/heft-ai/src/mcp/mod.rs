//! `heft mcp`: Heft as an MCP server over stdio, for agents already on the computer (Claude Code,
//! Codex, Claude Desktop...). Newline-delimited JSON-RPC on stdin/stdout, logs on stderr.
//!
//! Speaks both eras of the protocol: the `initialize` handshake (2024-11-05 to 2025-11-25) and the
//! stateless 2026-07-28 revision (`server/discover`, version and capabilities in each request's
//! `_meta`, `resultType` and cache hints in results). Requests are served one at a time, in order.

mod catalog;
mod trees;

pub use catalog::connect_text;

use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::path::Path;
use std::sync::Arc;

const VERSIONS: [&str; 5] = ["2026-07-28", "2025-11-25", "2025-06-18", "2025-03-26", "2024-11-05"];
/// Newest version that still has the `initialize` handshake.
const HANDSHAKE_LATEST: &str = "2025-11-25";
const UNSUPPORTED_VERSION: i64 = -32022;

struct NoGui;

impl crate::Host for NoGui {
    fn treemap_png(&self, _dir: &Path, _w: u32, _h: u32) -> Option<crate::LookImage> {
        None
    }
}

fn server_info() -> Value {
    json!({ "name": "heft", "title": "Heft disk space analyzer", "version": env!("CARGO_PKG_VERSION") })
}

/// Serve until stdin closes. Returns the process exit code.
pub fn serve() -> i32 {
    // Tool texts (detect titles and the like) in English: the reader is a model.
    heft_i18n::set_lang("en");
    let mut trees = trees::Trees::new(Arc::new(NoGui));
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    eprintln!("[mcp] heft {} serving on stdio", env!("CARGO_PKG_VERSION"));
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(msg) => handle(&mut trees, msg),
            Err(e) => Some(json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": format!("Parse error: {e}") } })),
        };
        if let Some(r) = reply {
            if writeln!(out, "{r}").and_then(|_| out.flush()).is_err() {
                break;
            }
        }
    }
    trees.finish();
    0
}

/// One message; `None` for notifications and responses (nothing to answer).
fn handle(trees: &mut trees::Trees, msg: Value) -> Option<Value> {
    let id = msg.get("id").cloned()?;
    let method = msg.get("method").and_then(Value::as_str)?;
    let params = msg.get("params").cloned().unwrap_or(Value::Null);
    let asked = params["_meta"]["io.modelcontextprotocol/protocolVersion"].as_str();
    let res = match asked {
        Some(v) if !VERSIONS.contains(&v) => Err((UNSUPPORTED_VERSION, format!("Unsupported protocol version {v}"), json!({ "supported": VERSIONS }))),
        _ => dispatch(trees, method, &params),
    };
    Some(match res {
        Ok(mut result) => {
            result["resultType"] = json!("complete");
            result["_meta"] = json!({ "io.modelcontextprotocol/serverInfo": server_info() });
            json!({ "jsonrpc": "2.0", "id": id, "result": result })
        }
        Err((code, message, data)) => {
            let mut error = json!({ "code": code, "message": message });
            if !data.is_null() {
                error["data"] = data;
            }
            json!({ "jsonrpc": "2.0", "id": id, "error": error })
        }
    })
}

type Res = Result<Value, (i64, String, Value)>;

fn capabilities() -> Value {
    json!({ "tools": { "listChanged": false } })
}

fn dispatch(trees: &mut trees::Trees, method: &str, params: &Value) -> Res {
    let cache = |mut v: Value| {
        v["ttlMs"] = json!(3_600_000);
        v["cacheScope"] = json!("private");
        v
    };
    match method {
        "initialize" => {
            let asked = params["protocolVersion"].as_str().unwrap_or("");
            let version = if VERSIONS[1..].contains(&asked) { asked } else { HANDSHAKE_LATEST };
            Ok(json!({ "protocolVersion": version, "capabilities": capabilities(), "serverInfo": server_info(), "instructions": catalog::INSTRUCTIONS }))
        }
        "server/discover" => Ok(cache(json!({ "supportedVersions": VERSIONS, "capabilities": capabilities(), "instructions": catalog::INSTRUCTIONS }))),
        "ping" => Ok(json!({})),
        "tools/list" => Ok(cache(json!({ "tools": catalog::list() }))),
        "tools/call" => {
            let name = params["name"].as_str().unwrap_or("");
            let t0 = std::time::Instant::now();
            let r = catalog::call(trees, name, params["arguments"].clone());
            eprintln!("[mcp] {name} {} in {} ms", if r.is_ok() { "ok" } else { "failed" }, t0.elapsed().as_millis());
            let (text, failed) = match r {
                Ok(t) => (t, false),
                Err(e) => (e, true),
            };
            Ok(json!({ "content": [{ "type": "text", "text": text }], "isError": failed }))
        }
        "resources/list" => Ok(cache(json!({ "resources": [] }))),
        "resources/templates/list" => Ok(cache(json!({ "resourceTemplates": [] }))),
        "prompts/list" => Ok(cache(json!({ "prompts": [] }))),
        _ => Err((-32601, format!("Method not found: {method}"), Value::Null)),
    }
}
