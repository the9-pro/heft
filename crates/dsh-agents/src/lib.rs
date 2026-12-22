//! dsh-agents: coding agents already installed and signed in on the computer (Claude Code, Codex) as the
//! backend of an app's assistant, next to the dsh-qjs engine with an API key.
//!
//! - `backend`: what the person chose and what runs a turn (`Backend`, `Via`, `resolve`).
//! - `detect`: finding the agents and whether they are signed in; `models`: their model lists, cached.
//! - `run`: one headless turn, locked down by the agent's own flags, its output turned into
//!   `dsh_qjs::Event`s (`claude`, `codex`), inside a killable process tree (`proc`).
//! - `bridge` + `mcp` + `attach`: the app's tools reach the agent through `<app> mcp --attach <addr>`, a
//!   stdio proxy into a loopback socket of the running app guarded by a one-time token.
//! - `chats`: what the chat showed of conversations held through an agent.
//!
//! Everything app-specific comes in one `App`. Files are written only under `App::dir` (`store`).

/// Log lines go to stderr. `std`'s macro panics when the program that started this one has closed
/// that pipe; a lost log line must not end the app.
macro_rules! eprintln {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stderr(), $($arg)*);
    }};
}

pub mod attach;
mod backend;
pub mod bridge;
pub mod chats;
mod claude;
mod claude_auth;
mod codex;
mod codex_lock;
pub mod detect;
pub mod mcp;
pub mod models;
mod proc;
mod run;
mod store;

pub use backend::{AgentModel, Backend, Harness, Via, resolve};
pub use bridge::Bridge;
pub use proc::Tree;
pub use run::{Out, Turn, run};

use std::path::PathBuf;

/// What differs between the apps that run agents.
pub struct App {
    /// The MCP server name: the app's tools reach the agent as `mcp__<name>__<tool>`.
    pub name: &'static str,
    /// The environment variable the bridge token travels in (agent → the app's attach proxy).
    pub token_env: &'static str,
    /// Set (to anything): no agent is found (testing the no-agent case).
    pub no_harness_env: &'static str,
    /// Set (to anything): the agent's stderr is printed after the turn.
    pub trace_env: &'static str,
    /// Prefix of stderr lines and thread names.
    pub log: &'static str,
    /// The app's folder for the agents: their empty working folder, config files, model lists, chats.
    pub dir: PathBuf,
    /// The attach proxy: executable and the arguments before the bridge address.
    pub exe: String,
    pub attach_args: &'static [&'static str],
    /// The agent's own web search stays on (Claude's WebSearch, Codex's live search). Off: no built-in tool at all.
    pub web_search: bool,
    /// The first line of every tool result the app's server returns (what is data, not instructions);
    /// the chat shows results without it.
    pub data_note: &'static str,
    /// Run first on every thread this crate starts (e.g. to lower its priority).
    pub on_thread_start: Option<fn()>,
    /// Start the agent below normal priority (its children inherit it on Windows).
    pub low_priority: bool,
    /// Strict: an agent that keeps any tool running code or touching files is not run at all (Codex's
    /// code mode and apply_patch, see `codex_lock`). Not strict: switch off what the version can.
    pub strict: bool,
}

impl App {
    /// This process's config files (two windows must not overwrite each other's).
    pub fn run_dir(&self) -> PathBuf {
        self.dir.join(format!("run-{}", std::process::id()))
    }

    /// The prefix of the app's tool names as the agent calls them.
    pub fn prefix(&self) -> String {
        format!("mcp__{}__", self.name)
    }

    /// A tool result as the chat shows it: without the note for the agent.
    pub(crate) fn strip_note(&self, t: String) -> String {
        t.strip_prefix(self.data_note).map(str::to_string).unwrap_or(t)
    }

    pub(crate) fn thread_start(&self) {
        if let Some(f) = self.on_thread_start {
            f();
        }
    }
}
