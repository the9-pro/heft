//! `heft mcp`: Heft as an MCP server over stdio, for agents already on the computer (Claude Code,
//! Codex, Claude Desktop...). Newline-delimited JSON-RPC on stdin/stdout, logs on stderr.
//!
//! The protocol itself (both eras) is dsh-agents' `mcp`. Requests are served one at a time, in order.
//!
//! `heft mcp --attach <addr>` (with HEFT_ATTACH_TOKEN) is the other use: a coding agent that Heft itself
//! runs as its assistant (harness backends) reaches the open window's full tool set through it
//! (dsh-agents `attach`).

mod catalog;
mod trees;

pub use catalog::connect_text;

use dsh_agents::mcp::{Server, handle, parse_error};
use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::path::Path;
use std::sync::Arc;

struct NoGui;

impl crate::Host for NoGui {
    fn treemap_png(&self, _dir: &Path, _w: u32, _h: u32) -> Option<crate::LookImage> {
        None
    }
}

pub(crate) fn server_info() -> Value {
    json!({ "name": "heft", "title": "Heft disk space analyzer", "version": env!("CARGO_PKG_VERSION") })
}

/// `heft mcp`'s own catalog over the scans it keeps.
struct Standalone(parking_lot::Mutex<trees::Trees>);

impl Server for Standalone {
    fn info(&self) -> Value {
        server_info()
    }
    fn instructions(&self) -> &str {
        catalog::INSTRUCTIONS
    }
    fn tools(&self) -> Value {
        catalog::list()
    }
    fn call(&self, name: &str, args: Value) -> Result<Vec<Value>, String> {
        catalog::call(&mut self.0.lock(), name, args).map(|t| vec![json!({ "type": "text", "text": t })])
    }
}

/// Serve until stdin closes. Returns the process exit code.
pub fn serve() -> i32 {
    let args: Vec<String> = std::env::args().collect();
    if let Some(addr) = args.iter().position(|a| a == "--attach").and_then(|i| args.get(i + 1)) {
        return dsh_agents::attach::proxy(addr, crate::harness::app().token_env, "Heft window");
    }
    // Tool texts (detect titles and the like) in English: the reader is a model.
    heft_i18n::set_lang("en");
    let server = Standalone(parking_lot::Mutex::new(trees::Trees::new(Arc::new(NoGui))));
    let stdin = std::io::stdin();
    let mut out = std::io::stdout().lock();
    eprintln!("[mcp] heft {} serving on stdio", env!("CARGO_PKG_VERSION"));
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(msg) => handle(&server, msg),
            Err(e) => Some(parse_error(&e)),
        };
        if let Some(r) = reply {
            if writeln!(out, "{r}").and_then(|_| out.flush()).is_err() {
                break;
            }
        }
    }
    server.0.into_inner().finish();
    0
}
