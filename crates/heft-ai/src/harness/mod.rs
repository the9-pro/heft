//! Coding agents already on the computer (Claude Code, Codex) as the assistant's backend: found and
//! checked by `detect`, run headless per turn (`claude`, `codex`) inside a killable process tree
//! (`proc`), given Heft's tools through the window's MCP bridge (`bridge`, `heft mcp --attach`) and
//! Heft's system prompt (`prompt`). Their events become the same chat items as the engine's; the
//! conversations are kept by `chats`. The driver side is `drive`.

mod bridge;
pub mod chats;
mod claude;
mod codex;
pub mod detect;
pub mod drive;
pub mod models;
mod proc;
pub mod prompt;

use crate::backend::{Harness, Via};
use dsh_qjs::Event;
use serde_json::Value;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::Arc;
use std::time::Instant;

pub use bridge::Bridge;
pub use proc::Tree;

/// What one turn of an agent needs.
pub struct Turn {
    /// Model to ask for ("" = the agent's default).
    pub model: String,
    /// Session to continue.
    pub resume: Option<String>,
    /// The message (with Heft's language note).
    pub prompt: String,
    /// Heft's system prompt.
    pub system: String,
    /// Heft's executable (`heft mcp --attach`), the bridge's address and this turn's token.
    pub exe: String,
    pub addr: String,
    pub token: String,
    /// Claude: files with the MCP config and the system prompt.
    pub mcp_config: PathBuf,
    pub prompt_file: PathBuf,
}

/// What a line of the agent's output means for the chat.
pub enum Out {
    Ev(Event),
    /// The agent's session id (to resume the conversation).
    Session(String),
    /// The model the agent says it runs.
    Model(String),
    /// The turn is over; Some = failed with this text.
    End(Option<String>),
}

pub trait Mapper: Send {
    fn line(&mut self, v: &Value, out: &mut Vec<Out>);
}

/// Heft's folder for the agents: their working folder (empty), config files, conversations.
pub fn dir() -> PathBuf {
    crate::prefs::data_dir().join("harness")
}

/// A tool result as the chat shows it: without the note for the agent.
fn strip_note(t: String) -> String {
    t.strip_prefix(bridge::DATA_NOTE).map(str::to_string).unwrap_or(t)
}

/// This Heft process's config files (two windows must not overwrite each other's).
pub fn run_dir() -> PathBuf {
    dir().join(format!("run-{}", std::process::id()))
}

/// Start a turn. `send` gets every `Out` with its time since the start; exactly one `End` comes last.
/// Returns the process tree (kill = Stop).
pub fn run(h: &Harness, t: Turn, send: impl Fn(Out, u64) + Send + 'static) -> Result<Arc<Tree>, String> {
    let cwd = dir().join("cwd");
    std::fs::create_dir_all(&cwd).map_err(|e| e.to_string())?;
    let (args, mut mapper): (Vec<String>, Box<dyn Mapper>) = match h.via {
        Via::Claude => {
            if let Some(d) = t.mcp_config.parent() {
                std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
            }
            std::fs::write(&t.mcp_config, claude::mcp_config(&t.exe, &t.addr)).map_err(|e| e.to_string())?;
            std::fs::write(&t.prompt_file, &t.system).map_err(|e| e.to_string())?;
            (claude::args(&t), Box::new(claude::Mapper))
        }
        Via::Codex => (codex::args(&t, &h.features), Box::<codex::Mapper>::default()),
        Via::Engine => return Err("not an agent".into()),
    };
    let mut cmd = proc::command(&h.exe);
    // The bridge token: in the environment the agent passes to Heft's proxy, never in arguments or files.
    cmd.args(&args).env("HEFT_ATTACH_TOKEN", &t.token).current_dir(&cwd).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| format!("{} could not start: {e}", h.via.label()))?;
    let tree = Arc::new(Tree::adopt(&child));
    let (mut stdin, stdout, mut stderr) = (child.stdin.take().ok_or("no stdin")?, child.stdout.take().ok_or("no stdout")?, child.stderr.take().ok_or("no stderr")?);
    let prompt = t.prompt;
    std::thread::spawn(move || {
        let _ = stdin.write_all(prompt.as_bytes());
        // Dropped: the agent sees the end of its input.
    });
    let errors = std::thread::spawn(move || {
        let mut s = String::new();
        let _ = stderr.read_to_string(&mut s);
        s
    });
    let via = h.via;
    let tree2 = tree.clone();
    std::thread::Builder::new()
        .name("heft-ai-agent".into())
        .spawn(move || {
            let t0 = Instant::now();
            let ms = || t0.elapsed().as_millis() as u64;
            let mut ended = false;
            let mut out = Vec::new();
            for line in BufReader::new(stdout).lines() {
                let Ok(line) = line else { break };
                let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
                mapper.line(&v, &mut out);
                for o in out.drain(..) {
                    if ended {
                        continue;
                    }
                    ended = matches!(o, Out::End(_));
                    send(o, ms());
                }
            }
            let status = child.wait();
            tree2.done();
            let err = errors.join().unwrap_or_default();
            if !ended {
                // Killed (Stop), crashed, or refused to start (not signed in, bad flag): its last words.
                let tail: Vec<&str> = err.lines().filter(|l| !l.trim().is_empty()).collect();
                let why = tail.iter().rev().take(3).rev().cloned().collect::<Vec<_>>().join(" ");
                let why = if why.is_empty() { format!("{} stopped ({})", via.label(), status.map(|s| s.to_string()).unwrap_or_default()) } else { why };
                send(Out::End(Some(why)), ms());
            } else if !err.trim().is_empty() && std::env::var_os("HEFT_AI_TRACE_TOOLS").is_some() {
                eprintln!("[{}] stderr: {}", via.label(), err.trim());
            }
        })
        .map_err(|e| e.to_string())?;
    Ok(tree)
}
