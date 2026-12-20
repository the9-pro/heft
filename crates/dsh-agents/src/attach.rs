//! `<app> mcp --attach <addr>`: the stdio MCP server a coding agent starts when the app runs it as its
//! assistant. It only carries lines: stdin to the running app (a loopback socket, the first line is
//! the one-time token from the app's token variable), the app's answers to stdout. The app serves the
//! protocol with its tool set (`bridge`).

use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;

/// `token_env`: the variable the token is in; `what`: the app's window as the error names it.
pub fn proxy(addr: &str, token_env: &str, what: &str) -> i32 {
    let token = std::env::var(token_env).unwrap_or_default();
    let mut up = match TcpStream::connect(addr) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("[mcp] cannot reach the {what} at {addr}: {e}");
            return 1;
        }
    };
    let _ = up.set_nodelay(true);
    if writeln!(up, "{token}").is_err() {
        return 1;
    }
    let Ok(down) = up.try_clone() else { return 1 };
    // Answers come back in any order (each request runs on its own thread in the app).
    std::thread::spawn(move || {
        let mut out = std::io::stdout().lock();
        for line in BufReader::new(down).lines() {
            let Ok(line) = line else { break };
            if !line.is_empty() && writeln!(out, "{line}").and_then(|_| out.flush()).is_err() {
                break;
            }
        }
        // The app closed: nothing more to serve.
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
