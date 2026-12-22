//! One headless turn of an agent: started with its lock-down flags in the app's empty working folder,
//! its output lines mapped to `Out`s (`claude`, `codex`), the whole process tree killable (`proc`).

use crate::backend::{Harness, Via};
use crate::{App, claude, claude_auth, codex, proc, store};
use dsh_qjs::Event;
use serde_json::Value;
use std::io::{BufRead, BufReader, Read, Write};
use std::process::Stdio;
use std::sync::Arc;
use std::time::Instant;

/// What one turn of an agent needs.
pub struct Turn {
    /// Model to ask for ("" = the agent's default).
    pub model: String,
    /// Session to continue.
    pub resume: Option<String>,
    /// The message as the agent gets it.
    pub prompt: String,
    /// The app's system prompt.
    pub system: String,
    /// The bridge's address and this turn's token.
    pub addr: String,
    pub token: String,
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

/// Start a turn. `send` gets every `Out` with its time since the start; exactly one `End` comes last.
/// Returns the process tree (kill = Stop).
pub fn run(app: &'static App, h: &Harness, t: Turn, send: impl Fn(Out, u64) + Send + 'static) -> Result<Arc<proc::Tree>, String> {
    let cwd = store::dir(app, "cwd")?;
    let (args, mut mapper): (Vec<String>, Box<dyn Mapper>) = match h.via {
        Via::Claude => {
            let run = app.run_dir();
            let (mcp_config, prompt_file) = (run.join("mcp.json"), run.join("system.md"));
            store::write(app, &mcp_config, claude::mcp_config(app, &t.addr).as_bytes())?;
            store::write(app, &prompt_file, t.system.as_bytes())?;
            (claude::args(app, &t, &mcp_config, &prompt_file), Box::new(claude::Mapper(app)))
        }
        Via::Codex => {
            // Closed by default: without the locked catalog a strict app does not start Codex.
            if app.strict && !crate::codex_lock::catalog_path(app).is_file() {
                return Err("Codex is not locked down (no locked model catalog)".into());
            }
            (codex::args(app, &t, &h.features), Box::new(codex::Mapper::new(app)))
        }
        Via::Engine => return Err("not an agent".into()),
    };
    let mut cmd = proc::command(&h.exe);
    if app.low_priority {
        proc::lower(&mut cmd);
    }
    if h.via == Via::Claude {
        claude_auth::apply(app, &mut cmd);
    }
    // The bridge token: in the environment the agent passes to the app's proxy, never in arguments or files.
    cmd.args(&args).env(app.token_env, &t.token).current_dir(&cwd).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| format!("{} could not start: {e}", h.via.label()))?;
    let tree = Arc::new(proc::Tree::adopt(&child));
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
        .name(format!("{}-agent", app.log))
        .spawn(move || {
            app.thread_start();
            let t0 = Instant::now();
            let ms = || t0.elapsed().as_millis() as u64;
            let mut ended = false;
            let mut out = Vec::new();
            let read = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                for line in BufReader::new(stdout).lines() {
                    let Ok(line) = line else { break };
                    let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
                    mapper.line(&v, &mut out);
                    for o in out.drain(..) {
                        if ended {
                            continue;
                        }
                        let end = matches!(o, Out::End(_));
                        send(o, ms());
                        ended = end;
                    }
                }
            }));
            if read.is_err() {
                // Nobody reads the agent any more: end it, so the turn ends below.
                tree2.kill();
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
            } else if !err.trim().is_empty() && std::env::var_os(app.trace_env).is_some() {
                eprintln!("[{}] stderr: {}", via.label(), err.trim());
            }
        })
        .map_err(|e| e.to_string())?;
    Ok(tree)
}
