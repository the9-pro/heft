//! dsh_qjs: the DeepSeek Harness agent engine (its browser build: worker bundle + VFS image, used unmodified) inside
//! QuickJS-ng, embeddable in a native app. QuickJS runs on its own thread; every call here returns at once
//! with a [`Reply`] or a [`Turn`] whose events arrive over a channel, so a UI thread never blocks.
//!
//! ```no_run
//! use dsh_qjs::*;
//! # const WORKER: &str = ""; const IMAGE: &[u8] = &[];
//! // WORKER and IMAGE: `include_str!` / `include_bytes!` of the engine's worker script and vfs-image.tar.gz.
//! let mut cfg = Config::new(WORKER, IMAGE, "C:/Users/me/AppData/Local/heft/engine");
//! cfg.app.tools.push(tool("disk_usage", "Size of a folder", serde_json::json!({"type":"object"}), true, |_args| Ok("12 GiB".into())));
//! let mut engine = Engine::start(cfg);
//! engine.ready().wait().unwrap();
//! let sid = engine.create_session(SessionOptions::default()).wait().unwrap();
//! let turn = engine.ask(&sid, "hello");
//! for e in turn.events.iter() { println!("{:?}", e.event) }
//! ```
/// Log lines go to stderr. `std`'s macro panics when the program that started this one has closed
/// that pipe; a lost log line must not end the app.
macro_rules! eprintln {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stderr(), $($arg)*);
    }};
}

mod bytecode;
mod credentials;
mod image_ops;
mod net;
mod overlay;
mod record;
mod runtime;
mod store;

pub use net::{endpoint_ok, http_get};
pub use overlay::overlay;
pub use store::stored_credential;
use runtime::Msg;
use serde::{Deserialize, Serialize};
use serde_json::Value as Json;
use std::marker::PhantomData;
use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};

/// A tool the app implements in Rust; the model sees it as `mcp__<app.name>__<name>`.
pub struct AppTool {
    pub name: String,
    pub description: String,
    /// JSON Schema of the arguments object.
    pub schema: Json,
    /// Sent as MCP `annotations.readOnlyHint`: read-only tools of one step run in parallel.
    pub read_only: bool,
    /// Runs on its own thread; may block (scan the disk, ask the UI, ...).
    pub call: Box<dyn Fn(Json) -> Result<String, String> + Send + Sync>,
}
pub fn tool(name: &str, description: &str, schema: Json, read_only: bool, f: impl Fn(Json) -> Result<String, String> + Send + Sync + 'static) -> Arc<AppTool> {
    Arc::new(AppTool { name: name.into(), description: description.into(), schema, read_only, call: Box::new(f) })
}

/// The app's MCP-like server: name (`[A-Za-z0-9_-]`), system-prompt instructions, tools.
pub struct AppServer { pub name: String, pub instructions: Option<String>, pub tools: Vec<Arc<AppTool>> }

pub struct Config {
    /// The harness bundle (vendor/dsh-engine), compiled into the app: the worker script and the VFS image.
    pub worker: &'static str,
    pub image_gz: &'static [u8],
    /// Extra VFS layers (ustar tar.gz) applied over the image at boot, in order: the app's skills, presets, AGENTS.md.
    pub overlays: Vec<Vec<u8>>,
    /// Sessions, settings, the (OS-sealed) key and the bytecode cache live here.
    pub data_dir: PathBuf,
    /// Hosts the engine's own `fetch` may reach: https, or http to this machine and the local network
    /// ([`endpoint_ok`]). Default: api.deepseek.com.
    /// The host of any `baseURL` set through [`Handle::rpc`] is added automatically, and
    /// [`Handle::allow_host`] adds more while running. App tools do their own networking and are not limited by this.
    pub allow_hosts: Vec<String>,
    /// Turn the list off: the engine may reach any http(s) host.
    pub allow_any_host: bool,
    pub app: AppServer,
    /// Runs first on the engine thread, e.g. to lower its priority. Default: none.
    pub on_thread_start: Option<fn()>,
}

impl Config {
    pub fn new(worker: &'static str, image_gz: &'static [u8], data_dir: impl Into<PathBuf>) -> Config {
        Config {
            worker, image_gz, overlays: vec![], data_dir: data_dir.into(), allow_hosts: vec!["api.deepseek.com".into()], allow_any_host: false,
            app: AppServer { name: "app".into(), instructions: None, tools: vec![] },
            on_thread_start: None,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct ReadyInfo { pub boot_ms: f64 }

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Usage { pub input: u64, pub output: u64, #[serde(rename = "cacheRead")] pub cache_read: Option<u64>, pub reasoning: Option<u64>, pub total: u64 }
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ToolCallInfo { pub id: String, pub name: String, pub args: Json }

/// Normalized session events (same shapes as the engine's browser client EngineEvent).
#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "kebab-case")]
pub enum Event {
    TurnStart {},
    StepStart {},
    User { text: String },
    TextDelta { text: String },
    ReasoningDelta { text: String },
    Assistant { text: String, reasoning: Option<String>, #[serde(rename = "toolCalls")] tool_calls: Vec<ToolCallInfo>, usage: Option<Usage> },
    ToolCall { id: String, name: String, args: Json },
    ToolResult { id: String, name: String, output: String, #[serde(rename = "isError")] is_error: bool },
    /// `phase`: "start", then "end" or "failed" (the harness goes on with the full conversation).
    Compaction { phase: String },
    TurnEnd { reason: String, error: Option<String> },
    /// Any other journal event, by type name.
    Raw { name: String },
}
/// An event with its time in ms since the prompt was sent.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Timed { #[serde(rename = "t", default)] pub at_ms: u64, #[serde(flatten)] pub event: Event }

/// A pending answer from the engine thread.
pub struct Reply<T> { rx: Receiver<Result<Json, String>>, _t: PhantomData<T> }
impl<T: serde::de::DeserializeOwned> Reply<T> {
    fn new() -> (Sender<Result<Json, String>>, Reply<T>) { let (tx, rx) = mpsc::channel(); (tx, Reply { rx, _t: PhantomData }) }
    pub fn wait(self) -> Result<T, String> { self.rx.recv().map_err(|_| "engine stopped".to_string())?.and_then(|v| serde_json::from_value(v).map_err(|e| e.to_string())) }
}

#[derive(Debug, Clone, Deserialize)]
pub struct TurnOutcome { pub reason: String, pub error: Option<String>, pub turn: Option<u64>, pub ms: u64 }
pub struct Turn { pub events: Receiver<Timed>, pub done: Reply<TurnOutcome> }

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SessionInfo {
    pub id: String,
    pub title: Option<String>,
    #[serde(rename = "updatedAt")]
    pub updated_at: Option<Json>,
    /// Tokens the next request will carry, by the harness's token meter (what compaction measures).
    #[serde(rename = "contextTokens")]
    pub context_tokens: Option<u64>,
}

#[derive(Default, Clone)]
pub struct SessionOptions { pub preset: Option<String>, pub cwd: Option<String>, pub model: Option<Json> }

/// The engine thread with its boot result. Derefs to [`Handle`] for every command.
pub struct Engine { h: Handle, ready: Option<Reply<ReadyInfo>>, thread: Option<std::thread::JoinHandle<()>> }

/// Commands to a running engine; cheap to clone and usable from any thread (app tools that write into the VFS).
#[derive(Clone)]
pub struct Handle { tx: Sender<Msg>, hosts: net::HostList, store: store::StatusRef }

impl std::ops::Deref for Engine {
    type Target = Handle;
    fn deref(&self) -> &Handle { &self.h }
}

impl Engine {
    /// Spawn the engine thread and boot. Returns immediately; [`Engine::ready`] resolves at READY.
    pub fn start(cfg: Config) -> Engine {
        let (tx, rx) = mpsc::channel::<Msg>();
        let (rtx, ready) = Reply::new();
        let hosts: net::HostList = Arc::new(Mutex::new(cfg.allow_hosts.clone()));
        let store = store::StatusRef::default();
        let (t, h, s) = (tx.clone(), hosts.clone(), store.clone());
        // QuickJS recursion lives on the native stack; Windows threads default to 1 MiB.
        let thread = std::thread::Builder::new().name("dsh-qjs".into()).stack_size(512 << 20)
            .spawn(move || {
                if let Some(f) = cfg.on_thread_start {
                    f();
                }
                runtime::run(Arc::new(cfg), t, rx, rtx, h, s)
            }).expect("spawn engine thread");
        Engine { h: Handle { tx, hosts, store }, ready: Some(ready), thread: Some(thread) }
    }

    /// Resolves once at READY. Call once.
    pub fn ready(&mut self) -> Reply<ReadyInfo> { self.ready.take().expect("ready() called twice") }

    /// A handle for other threads.
    pub fn handle(&self) -> Handle { self.h.clone() }
}
/// Flush, stop the engine thread and wait for it.
impl Drop for Engine {
    fn drop(&mut self) {
        if let Some(t) = self.thread.take() {
            let _ = self.cmd::<Json>("flush", Json::Null, None).wait();
            let _ = self.tx.send(Msg::Shutdown);
            let _ = t.join();
        }
    }
}

impl Handle {
    fn cmd<T: serde::de::DeserializeOwned>(&self, name: &str, args: Json, bytes: Option<Vec<u8>>) -> Reply<T> { command(&self.tx, name, args, bytes, None) }

    /// Any harness RPC (`settings/update`, `models/catalog`, ...): the escape hatch.
    /// A `baseURL` anywhere in `args` (a provider endpoint being configured) makes its host reachable.
    pub fn rpc(&self, method: &str, args: Json) -> Reply<Json> {
        fn base_urls(v: &Json, out: &mut Vec<String>) {
            match v {
                Json::Object(m) => for (k, x) in m {
                    match x.as_str() {
                        Some(s) if k.to_ascii_lowercase().replace('_', "") == "baseurl" => out.push(s.to_string()),
                        _ => base_urls(x, out),
                    }
                },
                Json::Array(a) => a.iter().for_each(|x| base_urls(x, out)),
                _ => {}
            }
        }
        let mut urls = Vec::new();
        base_urls(&args, &mut urls);
        urls.iter().for_each(|u| self.allow_host(u));
        self.cmd("rpc", serde_json::json!({ "method": method, "args": args }), None)
    }
    /// Let the engine reach this host from now on; takes a host name or a URL.
    pub fn allow_host(&self, host_or_url: &str) {
        let host = reqwest::Url::parse(host_or_url).ok().and_then(|u| u.host_str().map(str::to_string)).unwrap_or_else(|| host_or_url.to_string());
        let mut list = self.hosts.lock().unwrap_or_else(|e| e.into_inner());
        if !host.is_empty() && !list.contains(&host) {
            list.push(host);
        }
    }
    pub fn create_session(&self, o: SessionOptions) -> Reply<String> { self.cmd("createSession", serde_json::json!({ "preset": o.preset, "cwd": o.cwd, "model": o.model }), None) }
    pub fn list_sessions(&self) -> Reply<Vec<SessionInfo>> { self.cmd("listSessions", Json::Null, None) }
    /// Another process with the same `data_dir` went on with this session since this engine loaded it: what
    /// this engine knows of it is old, and a turn here would overwrite theirs.
    pub fn changed_elsewhere(&self, session: &str) -> Reply<bool> {
        let (reply, r) = Reply::new();
        let _ = self.tx.send(Msg::Changed { part: session.into(), reply });
        r
    }
    pub fn history(&self, session: &str) -> Reply<Vec<Event>> { self.cmd("history", serde_json::json!({ "sessionId": session }), None) }
    /// A prompt (queued behind a running turn, as the upstream UI does). Events are only those of the turn that
    /// consumed this prompt; the channel ends with `TurnEnd`.
    pub fn ask(&self, session: &str, text: &str) -> Turn {
        let (etx, erx) = mpsc::channel();
        let done = command(&self.tx, "ask", serde_json::json!({ "sessionId": session, "text": text }), None, Some(etx));
        Turn { events: erx, done }
    }
    /// Inject a message into the running turn between steps (`session/prompt` mode `steer`).
    pub fn steer(&self, session: &str, text: &str) -> Reply<Json> { self.cmd("steer", serde_json::json!({ "sessionId": session, "text": text }), None) }
    /// Cancel the session's current turn (`session/cancel`).
    pub fn cancel(&self, session: &str) -> Reply<Json> { self.cmd("cancel", serde_json::json!({ "sessionId": session }), None) }
    /// A file under `home/` or `workspace/` (VFS port). Keys are never writable this way.
    pub fn write_file(&self, path: &str, bytes: Vec<u8>) -> Reply<Json> { self.cmd("fsWrite", serde_json::json!({ "path": path }), Some(bytes)) }
    /// Paths under `home/` and `workspace/` that start with `prefix`.
    pub fn list_files(&self, prefix: &str) -> Reply<Vec<String>> { self.cmd("fsList", serde_json::json!({ "prefix": prefix }), None) }
    /// Drop a file from there (the engine's own storage, not the disk's folders).
    pub fn drop_file(&self, path: &str) -> Reply<Json> { self.cmd("fsRemove", serde_json::json!({ "path": path }), None) }
    /// Why the last write to `data_dir` failed, while something still waits to be saved (it is tried again
    /// every few seconds and when the engine stops). None: everything is saved, but see [`Handle::keys_unsaved`].
    pub fn save_error(&self) -> Option<String> { self.store.lock().unwrap_or_else(|e| e.into_inner()).save_error.clone() }
    /// Why the last change of the keys was not saved, where it is not tried again by itself (macOS: each try may
    /// ask the person for access to the Keychain). It lasts until the engine stops.
    pub fn keys_unsaved(&self) -> Option<String> { self.store.lock().unwrap_or_else(|e| e.into_inner()).keys_unsaved.clone() }
    /// Keys were saved earlier but could not be read at start (and none was saved since).
    pub fn keys_unreadable(&self) -> bool { self.store.lock().unwrap_or_else(|e| e.into_inner()).keys_unreadable }
}

fn command<T: serde::de::DeserializeOwned>(tx: &Sender<Msg>, name: &str, args: Json, bytes: Option<Vec<u8>>, events: Option<Sender<Timed>>) -> Reply<T> {
    let (rtx, r) = Reply::new();
    if let Err(mpsc::SendError(Msg::Cmd { reply, .. })) = tx.send(Msg::Cmd { name: name.into(), args, bytes, reply: rtx, events }) { let _ = reply.send(Err("engine stopped".into())); }
    r
}
