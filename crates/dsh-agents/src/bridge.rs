//! The app's side of `<app> mcp --attach`: a loopback socket that serves MCP with the app's tool set
//! (`mcp::Server`). Started at the first agent turn; a connection must send the current turn's token
//! first (a new one each turn, given to the agent in its environment). Each request runs on its own
//! thread, so the agent's parallel read-only calls stay parallel.

use crate::App;
use crate::mcp::{self, Server};
use serde_json::Value;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::time::Duration;

pub struct Bridge {
    /// 127.0.0.1:<port>
    pub addr: String,
    token: Arc<parking_lot::Mutex<String>>,
}

impl Bridge {
    /// A new token for the next turn; the previous one stops opening connections.
    pub fn fresh_token(&self) -> String {
        let t = token();
        *self.token.lock() = t.clone();
        t
    }
}

pub fn start(app: &App, server: Arc<dyn Server + Send + Sync>) -> std::io::Result<Bridge> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    let addr = listener.local_addr()?.to_string();
    let token = Arc::new(parking_lot::Mutex::new(self::token()));
    let want = token.clone();
    let (log, on_start) = (app.log, app.on_thread_start);
    std::thread::Builder::new().name(format!("{log}-bridge")).spawn(move || {
        if let Some(f) = on_start {
            f();
        }
        for conn in listener.incoming().flatten() {
            let (server, want) = (server.clone(), want.clone());
            std::thread::spawn(move || {
                if let Some(f) = on_start {
                    f();
                }
                serve(conn, server, &want, log, on_start)
            });
        }
    })?;
    eprintln!("{log}: tool bridge on {addr}");
    Ok(Bridge { addr, token })
}

/// The first line, read with a time limit and at most 128 bytes, before anything else is trusted.
fn first_line(conn: &TcpStream) -> Option<String> {
    conn.set_read_timeout(Some(Duration::from_secs(5))).ok()?;
    let mut line = Vec::new();
    let mut byte = [0u8; 1];
    let mut r = conn;
    while line.len() < 128 {
        match r.read(&mut byte) {
            Ok(1) if byte[0] == b'\n' => break,
            Ok(1) => line.push(byte[0]),
            _ => return None,
        }
    }
    conn.set_read_timeout(None).ok()?;
    String::from_utf8(line).ok().map(|l| l.trim_end_matches('\r').to_string())
}

/// Equal without telling how much matched by how long it took.
fn same(a: &str, b: &str) -> bool {
    a.len() == b.len() && a.bytes().zip(b.bytes()).fold(0u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

fn serve(conn: TcpStream, server: Arc<dyn Server + Send + Sync>, want: &parking_lot::Mutex<String>, log: &str, on_start: Option<fn()>) {
    let _ = conn.set_nodelay(true);
    let want = want.lock().clone();
    if !first_line(&conn).is_some_and(|l| same(&l, &want)) {
        eprintln!("{log}: bridge connection without the token, closed");
        return;
    }
    let Ok(out) = conn.try_clone() else { return };
    let out = Arc::new(parking_lot::Mutex::new(out));
    for line in BufReader::new(conn).lines() {
        let Ok(line) = line else { break };
        let Ok(msg) = serde_json::from_str::<Value>(&line) else { continue };
        let (server, out) = (server.clone(), out.clone());
        std::thread::spawn(move || {
            if let Some(f) = on_start {
                f();
            }
            if let Some(reply) = mcp::handle(&*server, msg) {
                let mut w = out.lock();
                let _ = writeln!(w, "{reply}").and_then(|_| w.flush());
            }
        });
    }
}

/// 128 random bits as hex (std's hasher keys are random per process).
fn token() -> String {
    use std::hash::{BuildHasher, Hasher};
    let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    (0..2u64)
        .map(|i| {
            let mut h = std::collections::hash_map::RandomState::new().build_hasher();
            h.write_u128(t);
            h.write_u64(i);
            h.write_u32(std::process::id());
            format!("{:016x}", h.finish())
        })
        .collect()
}
