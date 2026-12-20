//! The engine in-process: the DeepSeek Harness bundle compiled into Heft
//! (vendor/dsh-engine) runs on QuickJS through `dsh_qjs`, and one driver
//! thread owns it. Every `AiHub` call is a `Cmd` on the driver's channel;
//! turn events arrive on the same channel from small forwarder threads, so
//! the driver is a single-threaded state machine and the UI never waits.
//! Turns through a coding agent (Claude Code, Codex) go through the same
//! driver: `harness::drive` starts them and feeds their events in here.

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
const KEY_REF: &str = "DSH_NATIVE_API_KEY";
const PRESET: &str = "heft";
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
}

pub enum Msg {
    Cmd(Cmd),
    Ready(Result<ReadyInfo, String>),
    Event(u64, Timed),
    Done(u64, Result<TurnOutcome, String>),
    /// Re-read the conversation list (titles arrive after the turn ends).
    RefreshChats,
    KeyChecked(KeyCheck),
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
    engine: Option<Engine>,
    handle: Arc<OnceLock<Handle>>,
    ready: bool,
    /// The agents were looked for (Auto waits for it).
    pub detected: bool,
    pending: Vec<Cmd>,
    pub turn: Option<Running>,
    pub seq: u64,
    pub item_id: u64,
    queue_id: u64,
    pub turn_no: u64,
    pub prefs: Prefs,
    pub last_prompt: Option<String>,
    /// The tool bridge agents reach Heft through (started at the first agent turn).
    pub bridge: Option<crate::harness::Bridge>,
}

impl Driver {
    fn new(inner: Arc<Inner>, tx: Sender<Msg>, rx: Receiver<Msg>, prefs: Prefs) -> Driver {
        Driver {
            inner, tx, rx, engine: None, handle: Arc::default(), ready: false, detected: false, pending: Vec::new(), turn: None, seq: 0, item_id: 0, queue_id: 0, turn_no: 0, prefs,
            last_prompt: None, bridge: None,
        }
    }

    fn run(mut self) {
        // Look for Claude Code and Codex off this thread: a few short commands.
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(Msg::Detected(crate::harness::detect::detect(crate::harness::app())));
        });
        // Boot a moment after start, or right away when the first command comes.
        match self.rx.recv_timeout(BOOT_DELAY) {
            Ok(m) => {
                self.guarded(|d| d.boot());
                self.guarded(|d| d.handle(m));
            }
            Err(RecvTimeoutError::Timeout) => self.guarded(|d| d.boot()),
            Err(RecvTimeoutError::Disconnected) => return,
        }
        while let Ok(m) = self.rx.recv() {
            self.guarded(|d| d.handle(m));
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
            Msg::Cmd(c) if !self.can_go() && needs_engine(&c) => {
                // Shown at once, sent when the engine is up.
                if let Cmd::Ask(text) = &c {
                    self.show_user(text);
                }
                self.pending.push(c);
            }
            Msg::Cmd(c) => self.command(c),
            Msg::Event(seq, ev) => self.on_event(seq, ev),
            Msg::Done(seq, out) => self.on_done(seq, out),
            Msg::RefreshChats => self.refresh_chats(),
            Msg::Detected(found) => {
                for h in &found {
                    eprintln!("heft-ai: found {} {} at {} (signed in: {:?})", h.via.label(), h.version, h.exe.display(), h.signed_in);
                }
                self.detected = true;
                // Lists not kept for this version are asked for in the background; the fallback shows meanwhile.
                let stale: Vec<Via> = found.iter().filter(|h| h.supported && !h.models_fresh).map(|h| h.via).collect();
                self.inner.chat_edit(|c| {
                    c.harnesses = found;
                    c.detecting = false;
                });
                for v in stale {
                    self.ask_models(v);
                }
                self.refresh_via();
                self.flush_pending();
            }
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
            Msg::KeyChecked(r) => {
                // The question that waited for the key goes out unless DeepSeek refused the key.
                let go = r != KeyCheck::Rejected && matches!(self.inner.chat.read().items.last().map(|i| &i.kind), Some(ItemKind::Error { kind: ErrorKind::NoKey, .. }));
                self.inner.chat_edit(|c| {
                    c.key_check = r;
                    if go {
                        c.items.pop();
                    }
                });
                if let Some(p) = self.last_prompt.clone().filter(|_| go && self.turn.is_none()) {
                    self.start_turn(p, true);
                }
            }
        }
    }

    // ---- boot

    fn boot(&mut self) {
        let t0 = Instant::now();
        self.inner.chat_edit(|c| c.engine = EngineState::Starting);
        self.inner.refresh_status();
        prefs::prune_looks(100);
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
        // Development: the key from the environment is stored like one typed in the settings.
        if let Some(k) = env_key() {
            let _ = self.engine().rpc("credentials/set", json!({ "ref": KEY_REF, "value": k })).wait();
        }
        let api = self.inner.chat.read().api.clone();
        if let Err(e) = crate::api::apply(&self.engine().handle(), &api) {
            eprintln!("heft-ai: API route not set: {}", first_line(&e));
        }
        self.refresh_key();
        self.load_models();
        self.refresh_chats();
        // Reopen the conversation of the last run, unless something was asked already.
        let asked = self.pending.iter().any(|c| matches!(c, Cmd::Ask(_)));
        if let Some(last) = self.prefs.last_session.clone().filter(|_| !asked) {
            if self.inner.chat.read().chats.iter().any(|c| c.id == last) {
                self.open(&last);
            }
        }
        self.inner.chat_edit(|c| c.engine = EngineState::Ready);
        self.refresh_via();
        self.flush_pending();
    }

    /// Questions can go: the engine is up, and the agent search is done unless it cannot matter (the key
    /// is chosen, or Auto with a key: the key wins anyway).
    fn can_go(&self) -> bool {
        if !self.ready {
            return false;
        }
        let c = self.inner.chat.read();
        self.detected || c.backend == Backend::Key || (c.backend == Backend::Auto && matches!(c.key, KeyState::Present { .. }))
    }

    /// Commands that waited for the engine and the agent search, once both are done.
    fn flush_pending(&mut self) {
        if !self.can_go() {
            return;
        }
        for c in std::mem::take(&mut self.pending) {
            match c {
                // Already shown when it was queued.
                Cmd::Ask(text) => self.ask(text, false),
                c => self.command(c),
            }
        }
    }

    fn engine(&self) -> &Engine {
        self.engine.as_ref().expect("engine booted")
    }

    /// The selected provider's credential reference.
    fn key_ref(&self) -> &'static str {
        self.inner.chat.read().api.provider.info().key_ref
    }

    fn refresh_key(&mut self) {
        let r = self.key_ref();
        let configured = self
            .engine()
            .rpc("credentials/describe", json!({ "refs": [r] }))
            .wait()
            .map(|v| v[r]["configured"].as_bool() == Some(true))
            .unwrap_or(false);
        let hint = if r == KEY_REF {
            env_key().map(|k| last4(&k)).filter(|h| !h.is_empty()).unwrap_or_else(|| self.prefs.key_hint.clone())
        } else {
            self.prefs.key_hints.get(r).cloned().unwrap_or_default()
        };
        self.inner.chat_edit(|c| c.key = if configured { KeyState::Present { hint } } else { KeyState::Missing });
        self.refresh_via();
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
    fn load_models(&mut self) {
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

    fn command(&mut self, c: Cmd) {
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
                if let Some(p) = self.last_prompt.clone().filter(|_| self.turn.is_none()) {
                    self.inner.chat_edit(|c| {
                        if matches!(c.items.last().map(|i| &i.kind), Some(ItemKind::Error { .. })) {
                            c.items.pop();
                        }
                    });
                    self.start_turn(p, false);
                }
            }
            Cmd::NewChat => {
                if self.turn.is_none() {
                    self.inner.chat_edit(|c| {
                        c.epoch += 1;
                        c.items.clear();
                        c.session = None;
                        c.chat_via = None;
                        c.agent_model = None;
                        c.title = None;
                        c.context = 0.;
                        c.queue.clear();
                        c.queue_held = false;
                    });
                    self.prefs.last_session = None;
                    self.prefs.save();
                    self.refresh_via();
                }
            }
            Cmd::Open(id) => {
                if self.turn.is_none() {
                    self.open(&id);
                }
            }
            Cmd::Rename(id, title) => {
                let title = title.trim().to_string();
                let agent = dsh_agents::chats::via(crate::harness::app(), &id).is_some();
                if agent && !title.is_empty() {
                    dsh_agents::chats::rename(crate::harness::app(), &id, &title);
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
                if current && self.turn.is_none() {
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
            Cmd::SetKey(k) => {
                if k.is_empty() {
                    return;
                }
                let r = self.key_ref();
                match self.engine().rpc("credentials/set", json!({ "ref": r, "value": k })).wait() {
                    Ok(_) => {
                        self.set_hint(r, last4(&k));
                        self.load_models();
                        self.inner.run.lock().error = None;
                        self.inner.chat_edit(|c| c.key_check = KeyCheck::Checking);
                        let tx = self.tx.clone();
                        let api = self.inner.chat.read().api.clone();
                        std::thread::spawn(move || {
                            let r = crate::api::check(&api, &k);
                            let ok = matches!(r, KeyCheck::Ok(_));
                            let _ = tx.send(Msg::KeyChecked(r));
                            // A working key: the provider's model list for the model field.
                            if ok {
                                let _ = tx.send(Msg::ApiModels(api.provider, crate::api::models(&api, &k)));
                            }
                        });
                    }
                    Err(e) => eprintln!("heft-ai: storing the key failed: {}", first_line(&e)),
                }
                self.refresh_key();
            }
            Cmd::ClearKey => {
                let r = self.key_ref();
                let _ = self.engine().rpc("credentials/unset", json!({ "ref": r })).wait();
                self.set_hint(r, String::new());
                self.inner.chat_edit(|c| c.key_check = KeyCheck::None);
                self.refresh_key();
                self.load_models();
            }
            Cmd::SetBackend(b) => {
                self.prefs.backend = b;
                self.prefs.save();
                self.inner.chat_edit(|c| c.backend = b);
                self.restart_chat_if_moved();
                // A question that waited for a key goes out through the agent now chosen.
                let waiting = matches!(self.inner.chat.read().items.last().map(|i| &i.kind), Some(ItemKind::Error { kind: ErrorKind::NoKey, .. }));
                if waiting && matches!(self.inner.chat.read().via, Some(Via::Claude | Via::Codex)) {
                    self.inner.chat_edit(|c| {
                        c.items.pop();
                    });
                    if let Some(p) = self.last_prompt.clone().filter(|_| self.turn.is_none()) {
                        self.start_turn(p, true);
                    }
                }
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
            Cmd::RefreshModels(via) => self.ask_models(via),
            Cmd::SetApi(api) => {
                let provider_changed = api.provider != self.inner.chat.read().api.provider;
                self.prefs.api = api.clone();
                self.prefs.save();
                let cached = crate::harness::models::api_cached(crate::harness::app(), provider_key(api.provider));
                self.inner.chat_edit(|c| {
                    c.api = api.clone();
                    c.key_check = KeyCheck::None;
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
            }
        }
    }

    /// Ask an agent for its models on a thread (`Msg::AgentModels` brings them).
    fn ask_models(&mut self, via: Via) {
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

    fn set_hint(&mut self, key_ref: &str, hint: String) {
        if key_ref == KEY_REF {
            self.prefs.key_hint = hint;
        } else if hint.is_empty() {
            self.prefs.key_hints.remove(key_ref);
        } else {
            self.prefs.key_hints.insert(key_ref.to_string(), hint);
        }
        self.prefs.save();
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
            self.command(Cmd::NewChat);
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

    fn show_user(&mut self, text: &str) {
        self.turn_no += 1;
        let (turn, text) = (self.turn_no, text.to_string());
        self.item_id += 1;
        let id = self.item_id;
        self.inner.chat_edit(|c| c.items.push(Arc::new(crate::ChatItem { id, turn, kind: ItemKind::User(text) })));
    }

    /// A message from the person: queued while a turn runs, else a new turn. `show`: add the user bubble.
    fn ask(&mut self, text: String, show: bool) {
        if self.turn.is_some() {
            self.queue_id += 1;
            let id = self.queue_id;
            self.inner.chat_edit(|c| c.queue.push(Queued { id, text }));
            return;
        }
        if show {
            self.show_user(&text);
        }
        self.start_turn(text, true);
    }

    pub fn start_turn(&mut self, prompt: String, shown: bool) {
        self.last_prompt = Some(prompt.clone());
        if !shown {
            self.show_user(&prompt);
        }
        let via = self.inner.chat.read().via;
        if let Some(v @ (Via::Claude | Via::Codex)) = via {
            self.agent_turn(v, prompt);
            return;
        }
        if self.inner.chat.read().key == KeyState::Missing {
            self.item_id += 1;
            let (id, turn) = (self.item_id, self.turn_no);
            self.inner.chat_edit(|c| {
                c.items.push(Arc::new(crate::ChatItem { id, turn, kind: ItemKind::Error { kind: ErrorKind::NoKey, text: "no DeepSeek API key".into() } }))
            });
            return;
        }
        let current = self.inner.chat.read().session.clone();
        let session = match current {
            Some(s) => s,
            None => match self.engine().create_session(SessionOptions { preset: Some(PRESET.into()), cwd: None, model: Some(self.model_choice()) }).wait() {
                Ok(s) => {
                    self.inner.chat_edit(|c| {
                        c.session = Some(s.clone());
                        c.chat_via = Some(Via::Engine);
                    });
                    self.prefs.last_session = Some(s.clone());
                    self.prefs.save();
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
        let sent = crate::lang::mark(&prompt);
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
        self.mark_working();
    }

    /// The run state and the chat say a turn runs.
    pub fn mark_working(&mut self) {
        {
            let mut r = self.inner.run.lock();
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
        let text = first_line(e);
        self.item_id += 1;
        let (id, turn) = (self.item_id, self.turn_no);
        let kind = transcript::classify(&text);
        self.inner.chat_edit(|c| c.items.push(Arc::new(crate::ChatItem { id, turn, kind: ItemKind::Error { kind, text: text.clone() } })));
        self.inner.run.lock().error = Some(text);
        self.inner.refresh_status();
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
        let Some(t) = &mut self.turn else {
            self.ask(q.text, true);
            return;
        };
        if t.agent.is_some() {
            // An agent run headless takes no message mid-turn: it stays first in the queue.
            self.inner.chat_edit(|c| c.queue.insert(0, q));
            return;
        }
        let sent = crate::lang::mark(&q.text);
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
        if self.turn.is_some() {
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
            a.events.push(ev.event.clone());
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

    fn open(&mut self, id: &str) {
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
                let fresh = transcript::from_history(&events, budget, &look_image);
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
                });
                self.prefs.last_session = Some(id.to_string());
                self.prefs.save();
                self.refresh_via();
                self.select_model();
                // The meter's figure, which also knows about compactions since the last request.
                self.refresh_chats();
            }
            Err(e) => {
                eprintln!("heft-ai: history of {id} failed: {}", first_line(&e));
                self.inner.chat_edit(|c| c.loading = false);
            }
        }
    }
}

fn needs_engine(c: &Cmd) -> bool {
    !matches!(c, Cmd::SetDetails(_) | Cmd::Unqueue(_) | Cmd::RefreshModels(_))
}

/// An API provider's name in the model cache.
fn provider_key(p: backend::ApiProvider) -> &'static str {
    p.info().key_ref
}

pub(crate) fn first_line(e: &str) -> String {
    let l = e.lines().find(|l| !l.trim().is_empty()).unwrap_or(e).trim();
    l.chars().take(300).collect()
}

fn env_key() -> Option<String> {
    std::env::var("DEEPSEEK_API_KEY").ok().map(|k| k.trim().to_string()).filter(|k| !k.is_empty())
}

fn last4(k: &str) -> String {
    let c: Vec<char> = k.chars().collect();
    if c.len() < 8 { String::new() } else { c[c.len() - 4..].iter().collect() }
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
            let out = out?;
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
    let models = Driver::model_catalog(&engine).unwrap();
    let model = models.iter().find(|m| m.id == DEFAULT_MODEL).unwrap();
    let id = engine.create_session(SessionOptions {
        preset: Some(PRESET.into()),
        model: Some(json!({ "provider": model.provider, "model": model.id })),
        ..Default::default()
    }).wait().unwrap();
    assert!(engine.list_sessions().wait().unwrap().iter().any(|s| s.id == id));
    assert!(engine.history(&id).wait().unwrap().is_empty());
}
