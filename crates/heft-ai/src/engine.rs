//! The engine in-process: the DeepSeek Harness bundle compiled into Heft
//! (vendor/dsh-engine) runs on QuickJS through `dsh_qjs`, and one driver
//! thread owns it. Every `AiHub` call is a `Cmd` on the driver's channel;
//! turn events arrive on the same channel from small forwarder threads, so
//! the driver is a single-threaded state machine and the UI never waits.
//! Turns through a coding agent (Claude Code, Codex) go through the same
//! driver: `harness::drive` starts them and feeds their events in here.

use crate::claim::Claim;
use crate::hub::Inner;
use crate::prefs::{self, Prefs};
use crate::transcript::{self, Reducer};
use crate::backend::{self, ApiConf, Backend, Harness, Via};
use crate::{ChatEntry, EngineState, ErrorKind, ItemKind, KeyCheck, KeyState, ModelInfo, Queued};
use dsh_qjs::{AppServer, Config, Engine, Handle, ReadyInfo, SessionOptions, Timed, TurnOutcome};
use serde_json::{Value, json};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};

use dsh_app::bundle::{ENGINE_VERSION, IMAGE, WORKER};

/// The engine boots this long after the hub starts (or at the first command), off the window's way.
const BOOT_DELAY: Duration = Duration::from_millis(1200);
/// The credential the official DeepSeek route reads (dsh-base sets `apiKeyEnv: DSH_NATIVE_API_KEY` for llm-deepseek);
/// a key stored under any other name leaves that route without models. (`backend::PROVIDERS` lists it for DeepSeek.)
pub const KEY_REF: &str = "DSH_NATIVE_API_KEY";
const PRESET: &str = "heft";
/// Pictures of `look` kept, on disk and in the engine.
const LOOKS_KEPT: usize = 100;
const DEFAULT_MODEL: &str = "deepseek-flash";
const DEFAULT_WINDOW: u64 = 1_000_000;

pub enum Cmd {
    Ask(String),
    Stop,
    Steer(u64),
    Unqueue(u64),
    SendQueue,
    Retry,
    NewChat,
    Open(String),
    Rename(String, String),
    Hide(String),
    Unhide(String),
    SetModel(String),
    SetEffort(String),
    SetDetails(bool),
    SetKey(String),
    ClearKey,
    SetBackend(Backend),
    SetAgentModel(Via, String),
    SetApi(ApiConf),
    RefreshModels(Via),
    /// Look for the agents again.
    Detect,
}

pub enum Msg {
    Cmd(Cmd),
    Ready(Result<ReadyInfo, String>),
    Event(u64, Timed),
    Done(u64, Result<TurnOutcome, String>),
    /// Re-read the conversation list (titles arrive after the turn ends).
    RefreshChats,
    /// What the provider said, for the key saved as number `key_seq`.
    KeyChecked(u64, KeyCheck),
    /// The agents found on this computer.
    Detected(Vec<Harness>),
    /// A line of a running agent's output (turn seq, what it means, ms since the start).
    Agent(u64, crate::harness::Out, u64),
    /// An agent's own model list (None: it could not tell), for its version.
    AgentModels(Via, String, Option<Vec<crate::AgentModel>>),
    /// An API provider's model ids.
    ApiModels(backend::ApiProvider, Vec<String>),
}

pub fn start(inner: &Arc<Inner>) {
    let (tx, rx) = mpsc::channel();
    *inner.driver.lock() = Some(tx.clone());
    inner.run.lock().live = true;
    let mut prefs = Prefs::load();
    // HEFT_AI_VIA=auto|claude|codex|key: the backend for this run (development, examples), not saved.
    if let Some(b) = std::env::var("HEFT_AI_VIA").ok().and_then(|v| Backend::parse(&v)) {
        prefs.backend = b;
    }
    inner.chat_edit(|c| {
        c.model = if prefs.model.is_empty() { DEFAULT_MODEL.into() } else { prefs.model.clone() };
        c.effort = prefs.effort.clone();
        c.details = prefs.details;
        c.backend = prefs.backend;
        c.claude_model = prefs.claude_model.clone();
        c.codex_model = prefs.codex_model.clone();
        c.api = prefs.api.clone();
        c.api_models = crate::harness::models::api_cached(crate::harness::app(), provider_key(prefs.api.provider));
        c.detecting = true;
    });
    inner.refresh_status();
    let weak = Arc::downgrade(inner);
    std::thread::Builder::new()
        .name("heft-ai-driver".into())
        .spawn(move || {
            let Some(inner) = weak.upgrade() else { return };
            Driver::new(inner, tx, rx, prefs).run();
        })
        .expect("spawn assistant driver");
}

pub(crate) struct Running {
    pub seq: u64,
    /// Engine session; for an agent, its session once it said (empty before).
    pub session: String,
    pub started: Instant,
    pub stop_requested: bool,
    pub red: Reducer,
    /// Set when an agent runs the turn.
    pub agent: Option<crate::harness::drive::AgentTurn>,
}

pub(crate) struct Driver {
    pub inner: Arc<Inner>,
    pub tx: Sender<Msg>,
    rx: Receiver<Msg>,
    pub engine: Option<Engine>,
    handle: Arc<OnceLock<Handle>>,
    ready: bool,
    /// The agents were looked for (Auto waits for it).
    pub detected: bool,
    pub looking: crate::harness::recheck::Looking,
    pub pending: Vec<Cmd>,
    pub turn: Option<Running>,
    pub seq: u64,
    pub item_id: u64,
    queue_id: u64,
    pub turn_no: u64,
    pub prefs: Prefs,
    /// The open conversation as this window's own.
    claim: Option<Claim>,
    /// Number of the last key saved or left: answers about earlier ones are dropped.
    pub key_seq: u64,
    /// The reasons behind `ChatState::not_saved` as last shown: records tried again, and keys that are not.
    pub unsaved: (Option<String>, Option<String>),
    pub last_prompt: Option<String>,
    /// The error card of `last_prompt`, when that never went out: its agent could not run.
    pub unsent: Option<u64>,
    /// The tool bridge agents reach Heft through (started at the first agent turn).
    pub bridge: Option<crate::harness::Bridge>,
}

impl Driver {
    fn new(inner: Arc<Inner>, tx: Sender<Msg>, rx: Receiver<Msg>, prefs: Prefs) -> Driver {
        Driver {
            inner, tx, rx, engine: None, handle: Arc::default(), ready: false, detected: false, looking: Default::default(), pending: Vec::new(), turn: None, seq: 0, item_id: 0, queue_id: 0, turn_no: 0, prefs,
            claim: None, key_seq: 0, unsaved: (None, None), last_prompt: None, unsent: None, bridge: None,
        }
    }

    fn run(mut self) {
        self.look_for_agents();
        // Boot a moment after start, or right away when the first command comes.
        match self.rx.recv_timeout(BOOT_DELAY) {
            Ok(m) => {
                self.guarded(|d| d.boot());
                self.guarded(|d| d.handle(m));
            }
            Err(RecvTimeoutError::Timeout) => self.guarded(|d| d.boot()),
            Err(RecvTimeoutError::Disconnected) => return,
        }
        loop {
            // Woken now and then to see whether what could not be saved is saved by now.
            match self.rx.recv_timeout(Duration::from_secs(5)) {
                Ok(m) => self.guarded(|d| d.handle(m)),
                Err(RecvTimeoutError::Timeout) => {}
                Err(RecvTimeoutError::Disconnected) => return,
            }
            self.show_unsaved();
        }
    }

    /// A panic in one message ends the running turn with an error (or shows
    /// one) and the driver goes on with the next message.
    fn guarded(&mut self, f: impl FnOnce(&mut Self)) {
        use std::panic::{AssertUnwindSafe, catch_unwind};
        let Err(p) = catch_unwind(AssertUnwindSafe(|| f(self))) else { return };
        let text = p.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| p.downcast_ref::<String>().cloned()).unwrap_or_default();
        let e = format!("internal error: {}", first_line(&text));
        let _ = catch_unwind(AssertUnwindSafe(|| match self.turn.as_ref().map(|t| t.seq) {
            Some(seq) => self.on_done(seq, Err(e)),
            None => self.fail_now(&e),
        }));
    }

    fn handle(&mut self, m: Msg) {
        match m {
            Msg::Ready(r) => self.on_ready(r),
            Msg::Cmd(Cmd::Stop) if self.turn.is_none() && (self.looking.holds() || self.parked().is_some()) => self.drop_held(),
            Msg::Cmd(Cmd::Ask(text)) if self.analysing(&text) => {}
            // One question waits already: the next goes behind it.
            Msg::Cmd(Cmd::Ask(text)) if !self.can_go() && self.parked().is_some() => self.queue(text),
            Msg::Cmd(c) if self.must_wait(&c) => {
                // Shown at once, sent when the engine is up.
                if let Cmd::Ask(text) = &c {
                    self.show_user(text);
                }
                self.pending.push(c);
            }
            Msg::Cmd(c) => {
                if self.inner.chat.read().notice.is_some() {
                    self.inner.chat_edit(|c| c.notice = None);
                }
                self.command(c);
                // A key or another choice may have settled what a waiting question goes through.
                self.flush_pending();
            }
            Msg::Event(seq, ev) => self.on_event(seq, ev),
            Msg::Done(seq, out) => self.on_done(seq, out),
            Msg::RefreshChats => self.refresh_chats(),
            Msg::Detected(found) => self.on_detected(found),
            Msg::Agent(seq, out, at) => self.on_agent(seq, out, at),
            Msg::AgentModels(via, version, list) => {
                eprintln!("heft-ai: {} model list: {}", via.label(), list.as_ref().map_or("not available".to_string(), |l| format!("{} models", l.len())));
                if let Some(l) = &list {
                    crate::harness::models::save(crate::harness::app(), via, &version, l);
                }
                self.inner.chat_edit(|c| {
                    c.refreshing.retain(|v| *v != via);
                    if let (Some(l), Some(h)) = (list, c.harnesses.iter_mut().find(|h| h.via == via && h.version == version)) {
                        h.models = l;
                        h.models_fresh = true;
                    }
                });
            }
            Msg::ApiModels(p, ids) => {
                if !ids.is_empty() {
                    crate::harness::models::api_save(crate::harness::app(), provider_key(p), &ids);
                    self.inner.chat_edit(|c| {
                        if c.api.provider == p {
                            c.api_models = ids;
                        }
                    });
                }
            }
            Msg::KeyChecked(seq, r) => self.key_checked(seq, r),
        }
        let waiting = self.parked().is_some();
        if self.inner.chat.read().waiting != waiting {
            self.inner.chat_edit(|c| c.waiting = waiting);
        }
    }

    // ---- boot

    fn boot(&mut self) {
        let t0 = Instant::now();
        self.inner.chat_edit(|c| c.engine = EngineState::Starting);
        self.inner.refresh_status();
        prefs::prune_looks(LOOKS_KEPT);
        let mut cfg = Config::new(WORKER, IMAGE, prefs::engine_dir());
        cfg.overlays = vec![crate::overlay::build()];
        cfg.app = AppServer { name: "heft".into(), instructions: Some(crate::tools::SERVER_INSTRUCTIONS.into()), tools: app_tools(&self.inner, &self.handle) };
        let mut engine = Engine::start(cfg);
        let _ = self.handle.set(engine.handle());
        let ready = engine.ready();
        self.engine = Some(engine);
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let r = ready.wait();
            if let Ok(info) = &r {
                eprintln!("heft-ai: engine {} ready in {:.0} ms (boot {:.0} ms)", ENGINE_VERSION.trim(), t0.elapsed().as_secs_f64() * 1e3, info.boot_ms);
            }
            let _ = tx.send(Msg::Ready(r));
        });
    }

    fn on_ready(&mut self, r: Result<ReadyInfo, String>) {
        self.ready = true;
        if let Err(e) = r {
            // The agents still work: questions go on, a key cannot be stored.
            eprintln!("heft-ai: engine failed to start: {e}");
            self.inner.chat_edit(|c| {
                c.engine = EngineState::Failed(first_line(&e));
                c.key = KeyState::Missing;
            });
            self.refresh_via();
            self.flush_pending();
            return;
        }
        self.store_env_key();
        let api = self.inner.chat.read().api.clone();
        if let Err(e) = crate::api::apply(&self.engine().handle(), &api) {
            eprintln!("heft-ai: API route not set: {}", first_line(&e));
        }
        self.refresh_key();
        self.load_models();
        self.refresh_chats();
        // Reopen the conversation of the last run, unless something was asked already.
        let asked = !self.inner.chat.read().items.is_empty();
        if let Some(last) = self.prefs.last_session.clone().filter(|_| !asked) {
            let known = self.inner.chat.read().chats.iter().any(|c| c.id == last);
            if known && self.used_elsewhere(&last).is_none() {
                self.open(&last);
            }
        }
        self.prune_looks();
        self.inner.chat_edit(|c| c.engine = EngineState::Ready);
        self.refresh_via();
        self.flush_pending();
    }

    /// The engine keeps its own copy of each picture `look` made and loads them all at every start: the
    /// newest stay, like those on disk (`prefs::prune_looks`).
    fn prune_looks(&self) {
        let h = self.engine().handle();
        std::thread::spawn(move || {
            let mut files = h.list_files("workspace/heft/look-").wait().unwrap_or_default();
            files.sort();
            let old = files.len().saturating_sub(LOOKS_KEPT);
            for f in &files[..old] {
                let _ = h.drop_file(f).wait();
            }
        });
    }

    /// Questions can go: the engine is up, and the agent search is done unless it cannot matter (the key
    /// is chosen, or Auto with a key: the key wins anyway). While one is held they go too, into the queue.
    fn can_go(&self) -> bool {
        if !self.ready {
            return false;
        }
        let c = self.inner.chat.read();
        self.detected || self.looking.holds() || c.backend == Backend::Key || (c.backend == Backend::Auto && matches!(c.key, KeyState::Present { .. }))
    }

    /// Questions wait until it is known what they go through; the rest needs only the engine, so a slow
    /// agent search cannot block the settings.
    fn must_wait(&self, c: &Cmd) -> bool {
        match c {
            // (Retry asks its question anew, and that one waits.)
            Cmd::SetDetails(_) | Cmd::Unqueue(_) | Cmd::RefreshModels(_) | Cmd::Detect | Cmd::Retry => false,
            Cmd::Ask(_) | Cmd::SendQueue | Cmd::Steer(_) => !self.can_go(),
            _ => !self.ready,
        }
    }

    /// The question that waits for the engine or the first agent search (shown in the chat already).
    pub fn parked(&self) -> Option<String> {
        self.pending.iter().find_map(|c| if let Cmd::Ask(t) = c { Some(t.clone()) } else { None })
    }

    /// A turn runs, or its question waits for the agent search.
    fn busy(&self) -> bool {
        self.turn.is_some() || self.looking.holds()
    }

    /// The open conversation: this window's own, and reopened at the next start.
    pub fn remember(&mut self, id: Option<String>) {
        if self.claim.as_ref().map(|c| &c.id) != id.as_ref() {
            self.claim = id.as_deref().and_then(Claim::take);
        }
        self.prefs.last_session = id;
        self.prefs.save();
    }

    /// The commands with nothing more to wait for, in their order: the settings go with the engine up, ahead
    /// of later ones, while questions may still wait for the agent search.
    pub fn flush_pending(&mut self) {
        while let Some(i) = self.pending.iter().position(|c| !self.must_wait(c)) {
            match self.pending.remove(i) {
                // Already shown when it was queued.
                Cmd::Ask(text) => self.ask(text, false),
                c => self.command(c),
            }
        }
    }

    pub fn engine(&self) -> &Engine {
        self.engine.as_ref().expect("engine booted")
    }

    /// What the next turn runs through, from the open conversation, the choice, the key and the agents.
    pub fn refresh_via(&mut self) {
        self.inner.chat_edit(|c| {
            c.via = match (c.session.is_some(), c.chat_via) {
                (true, Some(v)) => Some(v),
                _ => backend::resolve(c.backend, matches!(c.key, KeyState::Present { .. }), &c.harnesses),
            };
        });
        self.inner.refresh_status();
    }

    fn model_catalog(engine: &Engine) -> Result<Vec<ModelInfo>, String> {
        let mut cat = engine.rpc("models/catalog", json!({})).wait()?;
        // The sub-agent route lists the same model IDs under its own key, which Heft never sets: a model
        // taken from it fails the turn at once, so that route is left out.
        if let Some(groups) = cat["groups"].as_array_mut() {
            groups.retain(|g| g["id"] != "deepseek-agents");
            groups.sort_by_key(|g| g["id"] != "deepseek-official");
        }
        let mut models = Vec::new();
        for g in cat["groups"].as_array().into_iter().flatten() {
            let provider = g["id"].as_str().unwrap_or("").to_string();
            for m in g["models"].as_array().into_iter().flatten() {
                let id = m["id"].as_str().unwrap_or("").to_string();
                // The catalog lists the sub-agent route's copy of each model too.
                if id.is_empty() || models.iter().any(|m: &ModelInfo| m.id == id) {
                    continue;
                }
                models.push(ModelInfo {
                    provider: provider.clone(),
                    label: m["name"].as_str().unwrap_or(&id).to_string(),
                    efforts: m["reasoning"]["efforts"].as_array().into_iter().flatten().filter_map(|e| e["id"].as_str().or(e.as_str()).map(str::to_string)).collect(),
                    context_window: m["contextWindow"].as_u64().unwrap_or(DEFAULT_WINDOW),
                    id,
                });
            }
        }
        Ok(models)
    }

    /// The selected provider's models (the engine's catalog lists every route's).
    pub fn load_models(&mut self) {
        let Ok(mut models) = Self::model_catalog(self.engine()) else { return };
        let api = self.inner.chat.read().api.clone();
        let route = crate::api::route(&api);
        models.retain(|m| m.provider == route);
        self.inner.chat_edit(|c| {
            if !models.iter().any(|m| m.id == c.model) {
                if let Some(m) = models.iter().find(|m| route != crate::api::DEEPSEEK_ROUTE || m.id == DEFAULT_MODEL).or(models.first()) {
                    c.model = m.id.clone();
                }
            }
            c.models = models;
        });
    }

    fn model_choice(&self) -> Value {
        let c = self.inner.chat.read();
        let m = c.models.iter().find(|m| m.id == c.model);
        let mut v = json!({ "provider": m.map_or(crate::api::route(&c.api), |m| m.provider.as_str()), "model": c.model });
        if !c.effort.is_empty() && m.is_some_and(|m| m.efforts.contains(&c.effort)) {
            v["reasoningEffort"] = json!(c.effort);
        }
        v
    }

    /// Tokens at which the engine compacts by itself (compaction-basic's threshold for the chosen model).
    fn budget(&self) -> u64 {
        let c = self.inner.chat.read();
        let window = c.models.iter().find(|m| m.id == c.model).map_or(DEFAULT_WINDOW, |m| m.context_window);
        (window as f64 * crate::overlay::compact_ratio()) as u64
    }

    // ---- commands

    pub fn command(&mut self, c: Cmd) {
        match c {
            Cmd::Ask(text) => self.ask(text, true),
            Cmd::Stop => self.stop(),
            Cmd::Steer(id) => self.steer(id),
            Cmd::Unqueue(id) => self.inner.chat_edit(|c| {
                c.queue.retain(|q| q.id != id);
                if c.queue.is_empty() {
                    c.queue_held = false;
                }
            }),
            Cmd::SendQueue => {
                self.inner.chat_edit(|c| c.queue_held = false);
                self.next_queued();
            }
            Cmd::Retry => {
                // In a reopened conversation: its last question.
                let last = self.last_prompt.clone().or_else(|| {
                    self.inner.chat.read().items.iter().rev().find_map(|i| if let ItemKind::User(t) = &i.kind { Some(t.clone()) } else { None })
                });
                if let Some(p) = last.filter(|_| !self.busy() && self.parked().is_none()) {
                    self.inner.chat_edit(|c| {
                        if matches!(c.items.last().map(|i| &i.kind), Some(ItemKind::Error { .. })) {
                            c.items.pop();
                        }
                    });
                    self.handle(Msg::Cmd(Cmd::Ask(p)));
                }
            }
            Cmd::NewChat => {
                if !self.busy() {
                    self.new_chat();
                }
            }
            Cmd::Open(id) => {
                if !self.busy() {
                    self.open(&id);
                }
            }
            Cmd::Rename(id, title) => {
                let title = title.trim().to_string();
                let agent = dsh_agents::chats::via(crate::harness::app(), &id).is_some();
                if agent && !title.is_empty() {
                    dsh_agents::chats::rename(crate::harness::app(), &id, &title);
                }
                // The engine writes a title into the conversation itself.
                if let Some(why) = self.used_elsewhere(&id).filter(|_| !agent) {
                    self.inner.chat_edit(|c| c.notice = Some(why));
                    return;
                }
                if !title.is_empty() && (agent || self.engine().rpc("session/rename", json!({ "request": { "sessionId": id, "title": title } })).wait().is_ok()) {
                    self.inner.chat_edit(|c| {
                        if c.session.as_deref() == Some(id.as_str()) {
                            c.title = Some(title.clone());
                        }
                    });
                    self.refresh_chats();
                }
            }
            Cmd::Hide(id) => {
                if !self.prefs.hidden.contains(&id) {
                    self.prefs.hidden.push(id.clone());
                    self.prefs.save();
                }
                let current = self.inner.chat.read().session.as_deref() == Some(id.as_str());
                if current && !self.busy() {
                    self.command(Cmd::NewChat);
                }
                self.refresh_chats();
            }
            Cmd::Unhide(id) => {
                self.prefs.hidden.retain(|h| *h != id);
                self.prefs.save();
                self.refresh_chats();
            }
            Cmd::SetModel(m) => {
                self.inner.chat_edit(|c| c.model = m.clone());
                self.prefs.model = m;
                self.prefs.save();
                self.select_model();
            }
            Cmd::SetEffort(e) => {
                self.inner.chat_edit(|c| c.effort = e.clone());
                self.prefs.effort = e;
                self.prefs.save();
                self.select_model();
            }
            Cmd::SetDetails(on) => {
                self.inner.chat_edit(|c| c.details = on);
                self.prefs.details = on;
                self.prefs.save();
            }
            Cmd::SetKey(k) => self.set_key(k),
            Cmd::ClearKey => self.clear_key(),
            Cmd::SetBackend(b) => {
                self.prefs.backend = b;
                self.prefs.save();
                self.inner.chat_edit(|c| c.backend = b);
                self.restart_chat_if_moved();
                let runs = {
                    let c = self.inner.chat.read();
                    c.via.is_some_and(|v| v == Via::Engine || c.agent_problem(v).is_none())
                };
                if !runs {
                    self.look_for_agents();
                }
                // A question that waited for a key goes out through the agent now chosen.
                self.send_waiting();
            }
            Cmd::SetAgentModel(via, m) => {
                match via {
                    Via::Claude => self.prefs.claude_model = Some(m.clone()),
                    Via::Codex => self.prefs.codex_model = Some(m.clone()),
                    Via::Engine => return,
                }
                self.prefs.save();
                self.inner.chat_edit(|c| match via {
                    Via::Claude => c.claude_model = Some(m),
                    _ => c.codex_model = Some(m),
                });
            }
            Cmd::RefreshModels(via) => {
                let runs = self.inner.chat.read().agent_problem(via).is_none();
                // One that cannot run has no list to give: maybe it can by now (its list follows then).
                if runs { self.ask_models(via) } else { self.look_for_agents() }
            }
            Cmd::Detect => self.look_again(),
            Cmd::SetApi(api) => {
                let (provider_changed, moved, was_reachable) = {
                    let c = self.inner.chat.read();
                    let changed = api.provider != c.api.provider;
                    (changed, changed || api.base() != c.api.base(), crate::keys::reachable(&c.api))
                };
                if moved {
                    // A check still running was for the other address.
                    self.key_seq += 1;
                }
                self.prefs.api = api.clone();
                self.prefs.save();
                let cached = crate::harness::models::api_cached(crate::harness::app(), provider_key(api.provider));
                self.inner.chat_edit(|c| {
                    c.api = api.clone();
                    c.key_check = KeyCheck::None;
                    c.key_error = None;
                    c.api_models = cached;
                });
                if let Err(e) = crate::api::apply(&self.engine().handle(), &api) {
                    eprintln!("heft-ai: API route not set: {}", first_line(&e));
                }
                self.refresh_key();
                self.load_models();
                if provider_changed || api.provider != backend::ApiProvider::DeepSeek {
                    // The new route's model for the open conversation too.
                    self.select_model();
                }
                self.restart_chat_if_moved();
                // The question that waited for a key goes to the provider just chosen, if that one has a key,
                // or once the address and model typed for it are complete.
                let has_key = matches!(self.inner.chat.read().key, KeyState::Present { .. });
                if has_key && crate::keys::reachable(&api) && (provider_changed || !was_reachable) {
                    self.resend_waiting();
                }
            }
        }
    }

    /// Ask an agent for its models on a thread (`Msg::AgentModels` brings them).
    pub fn ask_models(&mut self, via: Via) {
        let Some(h) = self.inner.chat.read().harness(via).cloned() else { return };
        if self.inner.chat.read().refreshing.contains(&via) {
            return;
        }
        self.inner.chat_edit(|c| c.refreshing.push(via));
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let list = crate::harness::models::fetch(crate::harness::app(), &h);
            let _ = tx.send(Msg::AgentModels(via, h.version.clone(), list));
        });
    }

    /// A question still waiting goes out in the new chat, and those queued behind it follow.
    fn new_chat(&mut self) {
        let waiting = self.looking.held().or_else(|| self.parked());
        self.inner.chat_edit(|c| {
            c.epoch += 1;
            c.items.clear();
            c.session = None;
            c.chat_via = None;
            c.agent_model = None;
            c.title = None;
            c.context = 0.;
            c.failed.clear();
            if waiting.is_none() {
                c.queue.clear();
                c.queue_held = false;
            }
        });
        self.remember(None);
        self.refresh_via();
        if let Some(t) = waiting {
            self.show_user(&t);
        }
    }

    /// After the backend changed: a conversation held through something else starts over.
    fn restart_chat_if_moved(&mut self) {
        let (open, chat_via) = {
            let c = self.inner.chat.read();
            (c.session.is_some(), c.chat_via)
        };
        self.inner.chat_edit(|c| c.chat_via = None);
        let now = self.inner.chat.read().clone();
        let next = backend::resolve(now.backend, matches!(now.key, KeyState::Present { .. }), &now.harnesses);
        if open && chat_via.is_some() && next.is_some() && next != chat_via && self.turn.is_none() {
            // What the person wrote and nobody has read yet comes along.
            let asked = self.waiting_question().or_else(|| self.unsent_question());
            let queue = (now.queue.clone(), now.queue_held);
            self.new_chat();
            self.inner.chat_edit(|c| (c.queue, c.queue_held) = queue);
            if let Some(p) = asked {
                self.show_user(&p);
                self.start_turn(p);
            }
        } else {
            self.inner.chat_edit(|c| c.chat_via = chat_via);
            self.refresh_via();
        }
    }

    fn select_model(&mut self) {
        let Some(sid) = self.inner.chat.read().session.clone() else { return };
        if !self.ready || self.inner.chat.read().chat_via != Some(Via::Engine) {
            return;
        }
        let mut req = self.model_choice();
        req["sessionId"] = json!(sid);
        if let Err(e) = self.engine().rpc("session/selectModel", json!({ "request": req })).wait() {
            eprintln!("heft-ai: selectModel failed: {}", first_line(&e));
        }
    }

    pub fn show_user(&mut self, text: &str) {
        self.turn_no += 1;
        let (turn, text) = (self.turn_no, text.to_string());
        self.item_id += 1;
        let id = self.item_id;
        self.inner.chat_edit(|c| c.items.push(Arc::new(crate::ChatItem { id, turn, kind: ItemKind::User(text) })));
    }

    fn queue(&mut self, text: String) {
        self.queue_id += 1;
        let id = self.queue_id;
        self.inner.chat_edit(|c| c.queue.push(Queued { id, text }));
    }

    /// A message from the person: queued while a turn runs or its question is held, else a new turn.
    /// `show`: add the user bubble.
    fn ask(&mut self, text: String, show: bool) {
        if self.busy() {
            return self.queue(text);
        }
        if show {
            self.show_user(&text);
        }
        self.start_turn(text);
    }

    /// Run a question the chat shows already.
    pub fn start_turn(&mut self, prompt: String) {
        self.last_prompt = Some(prompt.clone());
        self.unsent = None;
        let via = self.inner.chat.read().via;
        if let Some(v @ (Via::Claude | Via::Codex)) = via {
            self.agent_turn(v, prompt);
            return;
        }
        if self.inner.chat.read().key == KeyState::Missing {
            // No agent either: one may have been set up just now.
            if via.is_none() && self.hold(&prompt) {
                return;
            }
            self.push_error(ErrorKind::NoKey, crate::trouble::KEY_MISSING.into());
            return;
        }
        // Opening a conversation takes a second or two: the click is answered now.
        self.mark_working();
        let current = self.inner.chat.read().session.clone();
        let session = match current {
            Some(s) => s,
            None => match self.engine().create_session(SessionOptions { preset: Some(PRESET.into()), cwd: None, model: Some(self.model_choice()) }).wait() {
                Ok(s) => {
                    self.inner.chat_edit(|c| {
                        c.session = Some(s.clone());
                        c.chat_via = Some(Via::Engine);
                    });
                    self.remember(Some(s.clone()));
                    s
                }
                Err(e) => {
                    self.fail_now(&e);
                    return;
                }
            },
        };
        self.seq += 1;
        let seq = self.seq;
        let mut red = transcript::reducer(self.turn_no, self.budget());
        let sent = crate::lang::mark(&prompt, self.inner.scan.read().root.as_deref());
        red.echoes.push(sent.clone());
        let turn = self.engine().ask(&session, &sent);
        let tx = self.tx.clone();
        std::thread::Builder::new()
            .name("heft-ai-turn".into())
            .spawn(move || {
                for e in turn.events.iter() {
                    if tx.send(Msg::Event(seq, e)).is_err() {
                        return;
                    }
                }
                let _ = tx.send(Msg::Done(seq, turn.done.wait()));
            })
            .ok();
        self.turn = Some(Running { seq, session, started: Instant::now(), stop_requested: false, red, agent: None });
    }

    /// The run state and the chat say a turn runs.
    pub fn mark_working(&mut self) {
        {
            let root = self.inner.scan.read().root.clone();
            let mut r = self.inner.run.lock();
            r.root = root;
            r.working = true;
            r.error = None;
            r.steps = 0;
            r.tool = None;
            r.model_status.clear();
        }
        self.inner.chat_edit(|c| c.working = true);
        self.inner.refresh_status();
    }

    /// A turn that could not even start.
    pub fn fail_now(&mut self, e: &str) {
        // An agent's failure never waits for a key.
        let agent = matches!(self.inner.chat.read().via, Some(Via::Claude | Via::Codex));
        self.fail_with(if agent { ErrorKind::Other } else { transcript::classify(&first_line(e)) }, e);
    }

    pub fn fail_with(&mut self, kind: ErrorKind, e: &str) {
        let text = first_line(e);
        self.push_error(kind, text.clone());
        self.inner.chat_edit(|c| c.working = false);
        {
            let mut r = self.inner.run.lock();
            r.working = false;
            r.error = Some(text);
        }
        self.inner.refresh_status();
    }

    fn push_error(&mut self, kind: ErrorKind, text: String) {
        self.item_id += 1;
        let (id, turn) = (self.item_id, self.turn_no);
        self.inner.chat_edit(|c| {
            c.items.push(Arc::new(crate::ChatItem { id, turn, kind: ItemKind::Error { kind, text } }));
            c.failed.push((id, c.api.provider));
        });
    }

    fn stop(&mut self) {
        let Some(t) = &mut self.turn else { return };
        t.stop_requested = true;
        let sid = t.session.clone();
        self.inner.chat_edit(|c| c.queue_held = !c.queue.is_empty());
        if let Some(a) = &t.agent {
            // The agent with everything it started; its output ends and the turn closes as stopped.
            a.tree.kill();
            return;
        }
        // Cancel off this thread: the reply comes after the engine unwinds the step.
        let h = self.engine().handle();
        std::thread::spawn(move || {
            let _ = h.cancel(&sid).wait();
        });
    }

    fn steer(&mut self, id: u64) {
        let Some(q) = self.inner.chat.read().queue.iter().find(|q| q.id == id).cloned() else { return };
        self.inner.chat_edit(|c| c.queue.retain(|x| x.id != id));
        // An agent run headless takes no message mid-turn, and a held question has no turn yet: it stays
        // first in the queue.
        if self.looking.holds() || self.turn.as_ref().is_some_and(|t| t.agent.is_some()) {
            self.inner.chat_edit(|c| c.queue.insert(0, q));
            return;
        }
        let Some(t) = &mut self.turn else {
            self.ask(q.text, true);
            return;
        };
        let sent = crate::lang::mark(&q.text, self.inner.scan.read().root.as_deref());
        t.red.echoes.push(sent.clone());
        let (turn, sid) = (t.red.turn, t.session.clone());
        self.item_id += 1;
        let item = self.item_id;
        self.inner.chat_edit(|c| c.items.push(Arc::new(crate::ChatItem { id: item, turn, kind: ItemKind::User(q.text.clone()) })));
        if let Err(e) = self.engine().steer(&sid, &sent).wait() {
            eprintln!("heft-ai: steer failed: {}", first_line(&e));
        }
    }

    fn next_queued(&mut self) {
        if self.busy() {
            return;
        }
        let next = self.inner.chat_edit(|c| if c.queue_held || c.queue.is_empty() { None } else { Some(c.queue.remove(0)) });
        if let Some(q) = next {
            self.ask(q.text, true);
        }
    }

    // ---- turn events

    pub fn on_event(&mut self, seq: u64, ev: Timed) {
        let Some(t) = self.turn.as_mut().filter(|t| t.seq == seq) else { return };
        if let Some(a) = &mut t.agent {
            a.record(&ev.event);
        }
        if matches!(ev.event, dsh_qjs::Event::TurnEnd { .. }) {
            // Handled with the outcome (on_done), which also knows about Stop.
            return;
        }
        if std::env::var_os("HEFT_AI_TRACE_TOOLS").is_some() {
            match &ev.event {
                dsh_qjs::Event::ToolResult { name, output, .. } => eprintln!("[result] {name}: {}", output.chars().take(600).collect::<String>()),
                dsh_qjs::Event::Assistant { text, .. } if !text.is_empty() => eprintln!("[answer] {text}"),
                _ => {}
            }
        }
        let mut id = self.item_id;
        let red = &mut t.red;
        self.inner.chat_edit(|c| red.apply(c, &mut id, &ev.event, Some(ev.at_ms), &look_image));
        self.item_id = id;
        let (steps, tool) = (red.tool_calls, red.last_tool.clone());
        let changed = {
            let mut r = self.inner.run.lock();
            let changed = r.steps != steps || r.tool != tool;
            r.steps = steps;
            r.tool = tool;
            changed
        };
        if changed {
            self.inner.refresh_status();
        }
    }

    pub fn on_done(&mut self, seq: u64, out: Result<TurnOutcome, String>) {
        if self.turn.as_ref().is_none_or(|t| t.seq != seq) {
            return;
        }
        let mut t = self.turn.take().unwrap();
        let (reason, error) = match &out {
            Ok(o) => (o.reason.clone(), o.error.clone()),
            Err(e) => ("error".to_string(), Some(e.clone())),
        };
        let mut id = self.item_id;
        let stopped = t.stop_requested;
        let error = error.map(|e| first_line(&e));
        self.inner.chat_edit(|c| {
            t.red.end(c, &mut id, &reason, if stopped { None } else { error.as_deref() }, stopped);
            if t.agent.is_some() {
                transcript::not_about_keys(c.items.last_mut());
            } else if let Some(ItemKind::Error { .. }) = c.items.last().map(|i| &i.kind) {
                c.failed.push((id, c.api.provider));
            }
            c.working = false;
        });
        self.item_id = id;
        if let Some(a) = t.agent.take() {
            self.agent_done(a, if stopped { "cancelled" } else { &reason }, if stopped { None } else { error.as_deref() });
        }
        let why = error.as_deref().map(|e| format!(": {e}")).unwrap_or_default();
        eprintln!("heft-ai: turn {} after {:.1} s ({} tool calls){}{why}", reason, t.started.elapsed().as_secs_f64(), t.red.tool_calls, if stopped { ", stopped" } else { "" });
        {
            let mut r = self.inner.run.lock();
            r.working = false;
            r.tool = None;
            r.model_status.clear();
            r.error = if stopped { None } else { error.clone().or((reason == "error").then(|| heft_i18n::t("ai-status-failed").into())) };
        }
        self.inner.refresh_status();
        // The harness titles a conversation after its first turn.
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(4));
            let _ = tx.send(Msg::RefreshChats);
        });
        self.refresh_chats();
        self.next_queued();
    }

    // ---- conversations

    pub fn refresh_chats(&mut self) {
        if !self.ready {
            return;
        }
        // Engine conversations (none when the engine is down) and the agents' ones.
        let list = self.engine().list_sessions().wait().unwrap_or_default();
        let budget = self.budget();
        let current = self.inner.chat.read().session.clone();
        // The open chat's figure from the token meter, the number compaction decides by. Not while a turn
        // runs: there each request's usage updates it.
        let context = list.iter().find(|s| Some(&s.id) == current.as_ref()).and_then(|s| s.context_tokens).filter(|_| self.turn.is_none());
        let mut chats: Vec<ChatEntry> = list
            .into_iter()
            // Without a model-made title the engine takes the first words, which are Heft's language note.
            .map(|s| ChatEntry { id: s.id, title: s.title.filter(|t| !t.starts_with("(Heft:")), updated: s.updated_at.as_ref().and_then(time_ms), via: Via::Engine })
            .chain(crate::harness::chats::list())
            .filter(|s| !self.prefs.hidden.contains(&s.id))
            .collect();
        chats.sort_by(|a, b| b.updated.unwrap_or(0.).total_cmp(&a.updated.unwrap_or(0.)));
        self.inner.chat_edit(|c| {
            if let Some(s) = &c.session {
                if let Some(e) = chats.iter().find(|e| e.id == *s) {
                    c.title = e.title.clone();
                }
            }
            if let Some(t) = context {
                c.context = transcript::share(t, budget);
            }
            c.chats = chats;
        });
    }

    /// Why this window must leave a conversation alone: both would write the whole of it, each from its
    /// own copy.
    fn used_elsewhere(&self, id: &str) -> Option<String> {
        if self.claim.as_ref().is_some_and(|c| c.id == id) {
            return None;
        }
        if Claim::take(id).is_none() {
            return Some(heft_i18n::t("chat-open-elsewhere").into());
        }
        let changed = self.engine().changed_elsewhere(id).wait() == Ok(true);
        changed.then(|| heft_i18n::t("chat-changed-elsewhere").into())
    }

    fn open(&mut self, id: &str) {
        if let Some(why) = self.used_elsewhere(id) {
            self.inner.chat_edit(|c| c.notice = Some(why));
            return;
        }
        self.inner.chat_edit(|c| c.loading = true);
        let agent = dsh_agents::chats::load(crate::harness::app(), id);
        let chat_via = agent.as_ref().map_or(Via::Engine, |a| a.0);
        let events = match agent {
            Some((_, ev)) => Ok(ev),
            None => self.engine().history(id).wait(),
        };
        let budget = self.budget();
        match events {
            Ok(events) => {
                let mut fresh = transcript::from_history(&events, budget, &look_image);
                if chat_via != Via::Engine {
                    transcript::not_about_keys(&mut fresh.items);
                }
                // A question still waiting belonged to the conversation being left.
                self.pending.retain(|c| !matches!(c, Cmd::Ask(_)));
                self.item_id = fresh.items.last().map_or(0, |i| i.id);
                self.turn_no = fresh.items.last().map_or(0, |i| i.turn);
                self.last_prompt = None;
                let title = self.inner.chat.read().chats.iter().find(|c| c.id == id).and_then(|c| c.title.clone());
                self.inner.chat_edit(|c| {
                    c.epoch += 1;
                    c.items = fresh.items;
                    c.context = fresh.context;
                    c.session = Some(id.to_string());
                    c.chat_via = Some(chat_via);
                    c.agent_model = None;
                    c.title = title;
                    c.loading = false;
                    c.queue.clear();
                    c.queue_held = false;
                    c.failed.clear();
                });
                self.remember(Some(id.to_string()));
                self.refresh_via();
                self.select_model();
                // The meter's figure, which also knows about compactions since the last request.
                self.refresh_chats();
            }
            Err(e) => {
                eprintln!("heft-ai: history of {id} failed: {}", first_line(&e));
                let why = heft_i18n::tf("chat-open-failed", &[("error", heft_i18n::Arg::Str(&first_line(&e)))]);
                self.inner.chat_edit(|c| {
                    c.loading = false;
                    c.notice = Some(why);
                });
            }
        }
    }
}

/// An API provider's name in the model cache.
fn provider_key(p: backend::ApiProvider) -> &'static str {
    p.info().key_ref
}

pub(crate) fn first_line(e: &str) -> String {
    let l = e.lines().find(|l| !l.trim().is_empty()).unwrap_or(e).trim();
    l.chars().take(300).collect()
}

fn time_ms(v: &Value) -> Option<f64> {
    v.as_f64().or_else(|| v.as_str().and_then(|s| s.parse().ok()))
}

// ---- tools

fn look_image(result: &str) -> Option<Arc<Vec<u8>>> {
    crate::looks::image(result)
}

/// Heft's tools as engine app tools. Read-only ones run in parallel within a step; the ones that
/// change Heft's findings (flag, unflag, highlight, summary, tip, status, clear) stay in order.
fn app_tools(inner: &Arc<Inner>, handle: &Arc<OnceLock<Handle>>) -> Vec<Arc<dsh_qjs::AppTool>> {
    let mut out = Vec::new();
    for t in crate::tools::schemas().as_array().into_iter().flatten() {
        let name = t["name"].as_str().unwrap_or("").to_string();
        let desc = t["description"].as_str().unwrap_or("").to_string();
        let weak = Arc::downgrade(inner);
        let handle = handle.clone();
        let n = name.clone();
        out.push(dsh_qjs::tool(&name, &desc, t["inputSchema"].clone(), !crate::tools::WRITES.contains(&name.as_str()), move |args| {
            let inner = weak.upgrade().ok_or("Heft is closing")?;
            // HEFT_AI_TRACE_TOOLS: start and end of every tool call, to see which ran together.
            let trace = std::env::var_os("HEFT_AI_TRACE_TOOLS").is_some();
            let t0 = trace_clock();
            if trace {
                eprintln!("[tool] {n} start +{t0} ms");
            }
            let out = crate::tools::call(&inner, &n, &args);
            if trace {
                eprintln!("[tool] {n} end +{} ms", trace_clock());
            }
            let mut out = out?;
            out.text.insert_str(0, crate::harness::DATA_NOTE);
            match out.image {
                Some(png) => save_look(handle.get().ok_or("the engine is not up")?, png, out.text),
                None => Ok(out.text),
            }
        }));
    }
    out
}

fn trace_clock() -> u128 {
    static T0: OnceLock<Instant> = OnceLock::new();
    T0.get_or_init(Instant::now).elapsed().as_millis()
}

/// The picture goes into the VFS for read_image and to disk for the chat.
fn save_look(h: &Handle, png: Vec<u8>, text: String) -> Result<String, String> {
    let file_png = png.clone();
    let n = crate::looks::store(png);
    let file = format!("workspace/heft/look-{n}.png");
    h.write_file(&file, file_png).wait()?;
    Ok(format!("{text}\nThe picture is saved as /dsh/{file}. To see it call read_image with file_path \"/dsh/{file}\"."))
}

#[test]
fn bundled_engine_opens_heft_session() {
    let dir = tempfile::tempdir().unwrap();
    let mut cfg = Config::new(WORKER, IMAGE, dir.path());
    cfg.overlays.push(crate::overlay::build());
    cfg.app.name = PRESET.into();
    let mut engine = Engine::start(cfg);
    engine.ready().wait().unwrap();
    // Without a key no route has a model a session could take.
    Driver::model_catalog(&engine).unwrap();
    let id = engine.create_session(SessionOptions {
        preset: Some(PRESET.into()),
        ..Default::default()
    }).wait().unwrap();
    assert!(engine.list_sessions().wait().unwrap().iter().any(|s| s.id == id));
    assert!(engine.history(&id).wait().unwrap().is_empty());
}
