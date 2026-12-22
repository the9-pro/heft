//! `heft mcp`: Heft as an MCP server over stdio, for agents already on the computer (Claude Code,
//! Codex, Claude Desktop...). Newline-delimited JSON-RPC on stdin/stdout, logs on stderr.
//!
//! The protocol itself (both eras) is dsh-agents' `mcp`. Tool calls are served one at a time, in order;
//! stdin is read on its own thread, so `ping` and a closed client do not wait for a long scan.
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
use std::sync::mpsc::Sender;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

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
#[derive(Clone)]
struct Standalone(Arc<parking_lot::Mutex<trees::Trees>>);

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
    let closed: Arc<OnceLock<Instant>> = Arc::default();
    let server = Standalone(Arc::new(parking_lot::Mutex::new(trees::Trees::new(Arc::new(NoGui), closed.clone()))));
    eprintln!("[mcp] heft {} serving on stdio", env!("CARGO_PKG_VERSION"));
    let (calls, queue) = std::sync::mpsc::channel();
    let reader = server.clone();
    std::thread::spawn(move || {
        read_lines(&reader, &calls);
        let _ = closed.set(Instant::now());
    });
    let trees = server.0.clone();
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_secs(1));
            // A call holds the lock while it waits for its scan, and takes finished ones in itself.
            if let Some(mut t) = trees.try_lock() {
                t.tick();
            }
        }
    });
    for msg in queue {
        if !handle(&server, msg).is_none_or(|r| send(&r)) {
            break;
        }
    }
    server.0.lock().finish();
    0
}

/// One reply on stdout; false when nobody reads it any more.
fn send(reply: &Value) -> bool {
    let mut out = std::io::stdout().lock();
    writeln!(out, "{reply}").and_then(|_| out.flush()).is_ok()
}

/// Read messages until stdin closes: tool calls (and batches) go to the queue, the rest is answered here.
fn read_lines(server: &Standalone, calls: &Sender<Value>) {
    let mut stdin = std::io::stdin().lock();
    let mut line = Vec::new();
    loop {
        line.clear();
        // Bytes, not text: a line in another encoding is a bad request, not the end of the input.
        match stdin.read_until(b'\n', &mut line) {
            Ok(0) | Err(_) => return,
            Ok(_) if line.trim_ascii().is_empty() => continue,
            Ok(_) => {}
        }
        let reply = match serde_json::from_slice::<Value>(&line) {
            Ok(msg) if msg.is_array() || msg["method"] == "tools/call" => {
                if calls.send(msg).is_err() {
                    return;
                }
                continue;
            }
            Ok(msg) => handle(server, msg),
            Err(e) => Some(parse_error(&e)),
        };
        if !reply.is_none_or(|r| send(&r)) {
            return;
        }
    }
}
