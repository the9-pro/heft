//! `heft mcp --attach <addr>`: the stdio MCP server a coding agent starts when Heft runs it as its
//! assistant. It only carries lines: stdin to the open window (a loopback socket, the first line is
//! the one-time token from HEFT_ATTACH_TOKEN), the window's answers to stdout. The window serves the
//! protocol with the assistant's full tool set bound to its current scan (`harness::bridge`).

use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;

pub fn proxy(addr: &str) -> i32 {
    let token = std::env::var("HEFT_ATTACH_TOKEN").unwrap_or_default();
    let mut up = match TcpStream::connect(addr) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("[mcp] cannot reach the Heft window at {addr}: {e}");
            return 1;
        }
    };
    let _ = up.set_nodelay(true);
    if writeln!(up, "{token}").is_err() {
        return 1;
    }
    let Ok(down) = up.try_clone() else { return 1 };
    // Answers come back in any order (each request runs on its own thread in the window).
    std::thread::spawn(move || {
        let mut out = std::io::stdout().lock();
        for line in BufReader::new(down).lines() {
            let Ok(line) = line else { break };
            if !line.is_empty() && writeln!(out, "{line}").and_then(|_| out.flush()).is_err() {
                break;
            }
        }
        // The window closed: nothing more to serve.
        std::process::exit(0);
    });
    for line in std::io::stdin().lock().lines() {
        let Ok(line) = line else { break };
        if line.trim().is_empty() {
            continue;
        }
        if writeln!(up, "{line}").is_err() {
            break;
        }
    }
    0
}
