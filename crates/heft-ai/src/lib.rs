//! heft-ai: the AI assistant layer.
//!
//! PUBLIC CONTRACT between the app (crates/heft) and this crate. The app
//! creates one `AiHub`, tells it which scan is current, renders `AiState`
//! (findings) and `ChatState` (the conversation) and forwards user intent
//! (`ask`, `stop`, `dismiss`, ...). Everything else lives here: the DeepSeek
//! Harness engine running in-process on QuickJS (crate `dsh-qjs`, the bundle
//! is compiled into the executable), the tools the model calls, the
//! transcript built from the engine's events. The agent can only read
//! aggregated data and RECOMMEND: it has no tool that deletes or changes
//! anything on disk, and every sandbox approval the engine asks for is
//! rejected. Deleting is always a click by the person.
//!
//! Nothing here blocks the caller: commands go to a driver thread, the UI
//! polls `generation()` / `chat_generation()` and re-reads snapshots.
//!
//! Turns run through the engine with an API key, or through a coding agent
//! already installed and signed in (Claude Code, Codex) that Heft drives
//! headless and lends its tools to (`backend`, `harness`).
//!
//! Implementation: `hub` (shared state), `engine` (boot and the driver
//! thread), `transcript` (engine events to chat items), `prefs` (what the
//! chat remembers between runs), `tools` (what the model can call), `kinds`
//! (what folders look like), `overlay` (skill and preset shipped to the engine),
//! `api` (keys of other providers), `harness` (the agents), `looks` (pictures).

use heft_core::Tree;
use parking_lot::RwLock;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Log lines go to stderr. `std`'s macro panics when the program that started this one has closed
/// that pipe; a lost log line must not end the app.
macro_rules! eprintln {
    ($($arg:tt)*) => {{
        use std::io::Write as _;
        let _ = writeln!(std::io::stderr(), $($arg)*);
    }};
}

mod api;
mod backend;
mod caution;
mod claim;
mod early;
mod engine;
mod harness;
mod hub;
mod keys;
mod kinds;
mod lang;
mod links;
mod looks;
pub mod mcp;
mod overlay;
mod prefs;
mod saved;
mod tools;
mod totals;
mod transcript;
mod trouble;

pub use caution::caution;
pub use backend::{AgentModel, ApiConf, ApiProvider, Backend, Harness, PROVIDERS, ProviderInfo, Via};
pub use dsh_app::providers::zero_balance;
pub use dsh_app::{ChatItem, ErrorKind, ItemKind, KeyCheck, Note, ToolCall};
pub use dsh_qjs::endpoint_ok;
use engine::Cmd;
use hub::Inner;
pub use links::web_host;
pub use prefs::data_dir;
pub use tools::copies::last_copies;
pub use trouble::{KEY_MISSING, Trouble, provider_name, trouble};

/// `KeyState::Present::hint` of a custom server used without a key.
pub const NO_KEY_HINT: &str = "no key";

/// The prompt of the standard "analyse this disk" turn. The app shows it under its own label.
pub const ANALYZE_PROMPT: &str = "Use the disk-analyst skill. Analyse the scanned disk: find what takes the space \
and what I can safely free. Flag your findings, write the summary, then give me a short answer.";

/// How safe the assistant thinks removing something is, from the mildest to the strictest.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd, Hash, Serialize, Deserialize)]
pub enum Verdict {
    /// Regenerated automatically or pure junk: caches, build output, temp files.
    Safe,
    /// Very likely fine to remove, with a small cost (re-download, re-install).
    ProbablySafe,
    /// Needs the person's eyes: may hold something wanted.
    Review,
    /// Shown so the person understands it; do not remove.
    Keep,
}

/// One recommendation: a group of paths with one explanation.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Suggestion {
    pub id: u64,
    /// "Rust build output", short, in the UI language.
    pub title: String,
    pub verdict: Verdict,
    /// Why it is there and why it can go. One or two sentences.
    pub reason: String,
    /// What happens after removal: "rebuilt on the next cargo build". May be empty.
    pub consequence: String,
    /// Free-form group used for the stacked bar and icons: "cache", "build",
    /// "download", "duplicate", "installer", "log", "model", "game", "other".
    pub category: String,
    pub paths: Vec<PathBuf>,
    /// Sum of allocated bytes of `paths` in the current tree (0 when unknown).
    pub bytes: u64,
    /// Page the assistant relied on, if it looked something up.
    pub source_url: Option<String>,
    /// Hidden by the person; kept so the assistant does not repeat it.
    pub dismissed: bool,
    /// The `detect` group it was flagged from: flagging that group again updates this card.
    #[serde(default)]
    pub detect: Option<String>,
}

/// A colour mark on the map and in the tree, without a recommendation.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Highlight {
    pub path: PathBuf,
    /// Short label, 1-3 words.
    pub label: String,
    /// One of: "blue", "green", "amber", "red", "purple", "gray".
    pub color: String,
    pub note: String,
}

/// One plain-language line about what takes the space ("Half of the disk is
/// AI models in D:\StableDiffusion, 147 GB"). Clicking it selects `path`.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SummaryLine {
    pub text: String,
    pub path: Option<PathBuf>,
    pub bytes: u64,
}

/// A short hint shown as a small callout until dismissed.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Tip {
    pub id: u64,
    pub text: String,
    /// Selects and reveals this path when the tip is clicked.
    pub path: Option<PathBuf>,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Default)]
pub enum Phase {
    /// No assistant at all (a hub made with `offline`).
    #[default]
    Offline,
    /// Engine booting or no API key yet (see `AiStatus::text`).
    Starting,
    /// Ready and waiting for a question.
    Idle,
    /// A turn is running.
    Working,
    /// The engine or the last turn failed (see `AiStatus::text`).
    Error,
}

#[derive(Clone, Debug, Default)]
pub struct AiStatus {
    pub phase: Phase,
    /// What it is doing right now, short: "checking caches". Empty when idle.
    pub text: String,
    /// Tool calls made in the current turn.
    pub steps: u32,
}

/// Findings the UI draws. Cheap to clone a snapshot of.
#[derive(Clone, Debug, Default)]
pub struct AiState {
    pub status: AiStatus,
    pub summary: Vec<SummaryLine>,
    pub suggestions: Vec<Suggestion>,
    pub highlights: Vec<Highlight>,
    pub tips: Vec<Tip>,
    /// Allocated bytes of the flagged paths in the current tree (see `totals`).
    pub(crate) sizes: Arc<HashMap<PathBuf, u64>>,
    /// Bytes per verdict, kept up to date by every edit.
    pub(crate) totals: [u64; 4],
}

impl AiState {
    /// Forget the findings.
    pub(crate) fn clear(&mut self) {
        *self = AiState { status: std::mem::take(&mut self.status), ..Default::default() };
    }
}

// ---- the conversation

/// A message typed while the assistant works: sent after the turn, or now with `steer`.
#[derive(Clone, Debug)]
pub struct Queued {
    pub id: u64,
    pub text: String,
}

#[derive(Clone, Debug)]
pub struct ChatEntry {
    pub id: String,
    pub title: Option<String>,
    /// Milliseconds since the epoch, when known.
    pub updated: Option<f64>,
    /// What the conversation runs through (continuing it uses the same).
    pub via: Via,
}

#[derive(Clone, Debug)]
pub struct ModelInfo {
    pub provider: String,
    pub id: String,
    pub label: String,
    /// Reasoning levels the model takes ("off", "low", "high", "max"); empty when it has none.
    pub efforts: Vec<String>,
    pub context_window: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum EngineState {
    /// Not started yet (it starts by itself shortly after the hub).
    #[default]
    Idle,
    Starting,
    Ready,
    Failed(String),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum KeyState {
    /// Not known until the engine is up.
    #[default]
    Unknown,
    Missing,
    /// `hint`: the last four characters when Heft saw the key, else empty (key from an earlier run or the environment).
    Present { hint: String },
}

/// The conversation the chat view draws. Cheap to clone (items are shared).
#[derive(Clone, Debug, Default)]
pub struct ChatState {
    /// Bumped when `items` are replaced wholesale (another chat opened, new chat).
    pub epoch: u64,
    pub items: Vec<Arc<ChatItem>>,
    /// Engine session of this conversation (None until the first message).
    pub session: Option<String>,
    pub title: Option<String>,
    pub working: bool,
    pub queue: Vec<Queued>,
    /// After Stop the queue waits for "Send" instead of going out by itself.
    pub queue_held: bool,
    /// A question was asked before the assistant is ready: it goes out as soon as it is.
    pub waiting: bool,
    /// Loading a conversation's history.
    pub loading: bool,
    /// Why the last conversation clicked did not open, until the next action.
    pub notice: Option<String>,
    /// What could not be written to the disk and is tried again, while so.
    pub not_saved: Option<String>,
    /// Which provider each error of this run came from (item id).
    pub failed: Vec<(u64, ApiProvider)>,
    /// Conversations, newest first (hidden ones left out).
    pub chats: Vec<ChatEntry>,
    pub models: Vec<ModelInfo>,
    pub model: String,
    /// "" = the model's default.
    pub effort: String,
    /// How full the conversation is, 0..1: the harness's token measure over the point where it compacts
    /// by itself (1 = compaction now; compaction-basic's thresholdRatio of the model's window).
    pub context: f32,
    pub engine: EngineState,
    pub key: KeyState,
    pub key_check: KeyCheck,
    /// Why the key could not be saved or read.
    pub key_error: Option<String>,
    /// Counts keys saved: the field is emptied only then.
    pub keys_saved: u64,
    /// Show tool arguments and results expanded (owner setting).
    pub details: bool,
    /// What the person chose to run the assistant through.
    pub backend: Backend,
    /// What the next turn runs through: the open conversation's, else what `backend` resolves to.
    /// None: nothing can run (no key, no signed-in agent).
    pub via: Option<Via>,
    /// The open conversation's (None for a new one).
    pub chat_via: Option<Via>,
    /// Agents found on this computer (empty until `detecting` ends).
    pub harnesses: Vec<Harness>,
    pub detecting: bool,
    /// Agents whose model list is being asked for.
    pub refreshing: Vec<Via>,
    /// The API provider's model ids (suggestions for the model field; empty until a key worked).
    pub api_models: Vec<String>,
    /// Model chosen per agent ("" = the agent's default). None = the recommended one.
    pub claude_model: Option<String>,
    pub codex_model: Option<String>,
    /// The model the running agent reported (shown in the header).
    pub agent_model: Option<String>,
    /// Where the API key goes and what it runs.
    pub api: ApiConf,
}

impl ChatState {
    /// Nothing can run a turn until the person adds a key (or signs in to an agent).
    pub fn needs_key(&self) -> bool {
        match self.via {
            None => self.key == KeyState::Missing && !self.detecting,
            Some(Via::Engine) => self.key == KeyState::Missing,
            Some(_) => false,
        }
    }

    /// The agent `v`, if found.
    pub fn harness(&self, v: Via) -> Option<&Harness> {
        self.harnesses.iter().find(|h| h.via == v)
    }

    /// Why the agent `v` cannot run a turn, in the interface language (None: it can).
    pub fn agent_problem(&self, v: Via) -> Option<String> {
        let key = match self.harness(v) {
            None => "agent-missing",
            Some(h) if !h.supported => "agent-unsupported",
            Some(h) if h.signed_in == Some(false) => "agent-signed-out",
            Some(_) => return None,
        };
        Some(heft_i18n::tf(key, &[("agent", heft_i18n::Arg::Str(v.label()))]))
    }

    /// The model an agent runs with: the person's choice, else the recommended one.
    pub fn agent_model_for(&self, v: Via) -> String {
        let chosen = match v {
            Via::Claude => &self.claude_model,
            Via::Codex => &self.codex_model,
            Via::Engine => return self.model.clone(),
        };
        chosen.clone().unwrap_or_else(|| self.harness(v).map(Harness::default_model).unwrap_or_else(|| if v == Via::Claude { "sonnet".into() } else { String::new() }))
    }
}

/// The treemap picture `look` gives the model: numbered blocks and the legend that explains them.
pub struct LookImage {
    pub png: Vec<u8>,
    /// "1 = AppData\\Local, 40 GB, 31%, folder, mostly programs" lines and the colours used.
    pub legend: String,
}

/// What the app provides to the assistant.
pub trait Host: Send + Sync + 'static {
    /// The annotated treemap of a directory, for the model to look at.
    /// Called on a tool thread; may take a while. `None` when unavailable.
    fn treemap_png(&self, dir: &Path, width: u32, height: u32) -> Option<LookImage>;
}

/// Handle to the assistant layer. Clone freely.
#[derive(Clone)]
pub struct AiHub {
    inner: Arc<Inner>,
}

impl AiHub {
    /// Start the assistant and return at once. The engine boots on its own
    /// thread a moment later (or at the first command), so the window is not
    /// slowed down and the first question does not wait for the boot.
    pub fn start(host: Arc<dyn Host>) -> AiHub {
        let hub = AiHub { inner: Arc::new(Inner::new(host)) };
        engine::start(&hub.inner);
        hub
    }

    /// A hub without the engine, for driving tools directly (debug examples).
    pub fn offline(host: Arc<dyn Host>) -> AiHub {
        AiHub { inner: Arc::new(Inner::new(host)) }
    }

    /// Tell the assistant which tree is current and what its root is. `None`
    /// when there is no scan. `finished` false while scanning. Call on scan
    /// start and on scan finish. Suggestions are kept across a rescan of the
    /// same root (their `bytes` are recomputed, on a thread) and cleared when
    /// the root changes; a turn about the previous root is stopped then.
    pub fn show_scan(&self, root: Option<PathBuf>, tree: Option<Arc<RwLock<Tree>>>, finished: bool) {
        self.inner.show_scan(root, tree, finished);
    }

    /// `show_scan` that waits for the tree to ask its root (examples, not the window).
    pub fn set_scan(&self, tree: Option<Arc<RwLock<Tree>>>, finished: bool) {
        self.inner.set_scan(tree, finished);
    }

    /// Bumped on every change of `state()`. Poll it; re-read on change.
    pub fn generation(&self) -> u64 {
        self.inner.generation()
    }

    pub fn state(&self) -> AiState {
        self.inner.state.read().clone()
    }

    /// Bumped on every change of `chat()` (often while text streams).
    pub fn chat_generation(&self) -> u64 {
        self.inner.chat_generation()
    }

    pub fn chat(&self) -> Arc<ChatState> {
        self.inner.chat.read().clone()
    }

    /// Send a message, as if typed in the chat. While a turn runs it goes to
    /// the queue. `about` adds the path the question is about.
    pub fn ask(&self, prompt: &str, about: Option<&Path>) {
        let prompt = match about {
            Some(p) => format!("{prompt}\n\n(About this path: {})", p.display()),
            None => prompt.to_string(),
        };
        self.inner.send(Cmd::Ask(prompt));
    }

    /// The standard "analyse this disk and suggest what to free" turn.
    pub fn analyze(&self) {
        self.inner.send(Cmd::Ask(ANALYZE_PROMPT.to_string()));
    }

    /// Stop the running turn. The queue stays (held) until `send_queue`.
    pub fn stop(&self) {
        self.inner.send(Cmd::Stop);
    }

    /// Put a queued message into the running turn now.
    pub fn steer(&self, queued: u64) {
        self.inner.send(Cmd::Steer(queued));
    }

    pub fn unqueue(&self, queued: u64) {
        self.inner.send(Cmd::Unqueue(queued));
    }

    /// Send the held queue (after Stop).
    pub fn send_queue(&self) {
        self.inner.send(Cmd::SendQueue);
    }

    /// Run the last message again (after a failed turn).
    pub fn retry(&self) {
        self.inner.send(Cmd::Retry);
    }

    /// Start a fresh conversation (the engine session is made at the first message).
    pub fn new_chat(&self) {
        self.inner.send(Cmd::NewChat);
    }

    pub fn open_chat(&self, id: &str) {
        self.inner.send(Cmd::Open(id.to_string()));
    }

    pub fn rename_chat(&self, id: &str, title: &str) {
        self.inner.send(Cmd::Rename(id.to_string(), title.to_string()));
    }

    /// Remove a conversation from the list (the engine keeps its files).
    pub fn hide_chat(&self, id: &str) {
        self.inner.send(Cmd::Hide(id.to_string()));
    }

    /// Bring a hidden conversation back ("Undo").
    pub fn unhide_chat(&self, id: &str) {
        self.inner.send(Cmd::Unhide(id.to_string()));
    }

    pub fn set_model(&self, model: &str) {
        self.inner.send(Cmd::SetModel(model.to_string()));
    }

    pub fn set_effort(&self, effort: &str) {
        self.inner.send(Cmd::SetEffort(effort.to_string()));
    }

    pub fn set_details(&self, on: bool) {
        self.inner.send(Cmd::SetDetails(on));
    }

    /// What the assistant works through (Auto, an agent, or the API key).
    pub fn set_backend(&self, b: Backend) {
        self.inner.send(Cmd::SetBackend(b));
    }

    /// The model of an agent ("" = the agent's own default).
    pub fn set_agent_model(&self, via: Via, model: &str) {
        self.inner.send(Cmd::SetAgentModel(via, model.trim().to_string()));
    }

    /// Ask the agent for its model list again ("refresh list").
    pub fn refresh_models(&self, via: Via) {
        self.inner.send(Cmd::RefreshModels(via));
    }

    /// Look again for the agents and their sign-in (the settings opened).
    pub fn check_agents(&self) {
        self.inner.send(Cmd::Detect);
    }

    /// Provider, base URL and model of the API key route.
    pub fn set_api(&self, api: ApiConf) {
        self.inner.send(Cmd::SetApi(api));
    }

    /// Store the key of the selected provider ("" for a custom server without one; sealed for this OS user by the engine) and use it from now on.
    pub fn set_key(&self, key: &str) {
        self.inner.send(Cmd::SetKey(key.trim().to_string()));
    }

    pub fn clear_key(&self) {
        self.inner.send(Cmd::ClearKey);
    }

    pub fn dismiss_suggestion(&self, id: u64) {
        self.inner.edit(|s| {
            if let Some(x) = s.suggestions.iter_mut().find(|x| x.id == id) {
                x.dismissed = true;
            }
        });
    }

    /// Bring a hidden suggestion back.
    pub fn restore_suggestion(&self, id: u64) {
        self.inner.edit(|s| {
            if let Some(x) = s.suggestions.iter_mut().find(|x| x.id == id) {
                x.dismissed = false;
            }
        });
    }

    pub fn dismiss_tip(&self, id: u64) {
        self.inner.edit(|s| s.tips.retain(|t| t.id != id));
    }

    /// The person removed these paths themselves: drop them from suggestions.
    pub fn paths_removed(&self, paths: &[PathBuf]) {
        self.inner.paths_removed(paths);
    }

    /// The findings (summary, suggestions, highlights, tips) as JSON, to keep them with the scan's snapshot.
    pub fn export_findings(st: &AiState) -> serde_json::Value {
        saved::export(st)
    }

    /// Put findings saved with `export_findings` back. False when the JSON does not fit.
    pub fn restore_findings(&self, v: &serde_json::Value) -> bool {
        saved::restore(&self.inner, v)
    }

    /// Debug entry: replace the findings (the HEFT_AI_DEMO fill).
    pub fn set_state(&self, st: AiState) {
        self.inner.edit(|s| *s = st);
        self.inner.resum();
    }

    /// Debug entry (script step `say`): a question and an answer added to the chat as if the model
    /// had written it, to look at how text shows without the engine.
    pub fn dev_say(&self, question: &str, answer: &str) {
        self.inner.chat_edit(|c| {
            let id = c.items.iter().map(|i| i.id).max().unwrap_or(0);
            let turn = c.items.iter().map(|i| i.turn).max().unwrap_or(0) + 1;
            c.items.push(Arc::new(ChatItem { id: id + 1, turn, kind: ItemKind::User(question.to_string()) }));
            c.items.push(Arc::new(ChatItem { id: id + 2, turn, kind: ItemKind::Text { text: answer.to_string(), streaming: false } }));
        });
    }

    /// Debug entry: run one assistant tool with JSON arguments, as the engine would.
    /// Returns the text the model would see.
    pub fn call_tool(&self, name: &str, args_json: &str) -> Result<String, String> {
        let args: serde_json::Value = serde_json::from_str(if args_json.trim().is_empty() { "{}" } else { args_json })
            .map_err(|e| format!("bad JSON arguments: {e}"))?;
        tools::call(&self.inner, name, &args).map(|out| out.text)
    }
}
