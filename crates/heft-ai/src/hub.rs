//! Shared state behind `AiHub`: the findings the UI draws, the conversation,
//! the scan in use, the channel to the engine driver and what the run looks like.

use crate::engine::{Cmd, Msg};
use crate::tools::common::{resolve, sort_by_size, sum_allocated};
use crate::{AiState, AiStatus, ChatState, EngineState, Host, Phase, Suggestion, Via};
use heft_core::Tree;
use parking_lot::{Mutex, RwLock};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::Sender;

/// What the running engine and turn look like; `AiStatus` is derived from it.
#[derive(Default)]
pub struct Run {
    /// A driver exists (false for `AiHub::offline`).
    pub live: bool,
    pub working: bool,
    /// Short label of the tool that runs now.
    pub tool: Option<String>,
    /// Set by the model through the `status` tool.
    pub model_status: String,
    pub steps: u32,
    pub error: Option<String>,
}

#[derive(Default)]
pub struct ScanRef {
    pub tree: Option<Arc<RwLock<Tree>>>,
    pub finished: bool,
    pub root: Option<PathBuf>,
}

pub struct Inner {
    pub host: Arc<dyn Host>,
    pub state: RwLock<AiState>,
    generation: AtomicU64,
    next_id: AtomicU64,
    pub scan: RwLock<ScanRef>,
    pub chat: RwLock<Arc<ChatState>>,
    chat_gen: AtomicU64,
    pub driver: Mutex<Option<Sender<Msg>>>,
    pub run: Mutex<Run>,
    pub sql: crate::tools::sql::SqlCache,
}

impl Inner {
    pub fn new(host: Arc<dyn Host>) -> Inner {
        Inner {
            host,
            state: RwLock::new(AiState::default()),
            generation: AtomicU64::new(1),
            next_id: AtomicU64::new(1),
            scan: RwLock::new(ScanRef::default()),
            chat: RwLock::new(Arc::default()),
            chat_gen: AtomicU64::new(1),
            driver: Mutex::new(None),
            run: Mutex::new(Run::default()),
            sql: Default::default(),
        }
    }

    pub fn generation(&self) -> u64 {
        self.generation.load(Ordering::Acquire)
    }

    pub fn bump(&self) {
        self.generation.fetch_add(1, Ordering::AcqRel);
    }

    pub fn chat_generation(&self) -> u64 {
        self.chat_gen.load(Ordering::Acquire)
    }

    pub fn next_id(&self) -> u64 {
        self.next_id.fetch_add(1, Ordering::Relaxed)
    }

    /// Ids from `at` on (after findings with ids below it were restored).
    pub fn bump_ids(&self, at: u64) {
        self.next_id.fetch_max(at, Ordering::Relaxed);
    }

    pub fn edit<R>(&self, f: impl FnOnce(&mut AiState) -> R) -> R {
        let r = f(&mut self.state.write());
        self.bump();
        r
    }

    /// Forget all suggestions, highlights, tips and the summary.
    pub fn clear(&self) {
        self.edit(|s| {
            s.suggestions.clear();
            s.highlights.clear();
            s.tips.clear();
            s.summary.clear();
        });
    }

    /// Change the conversation (copy on write: snapshots held by the UI stay as they were).
    pub fn chat_edit<R>(&self, f: impl FnOnce(&mut ChatState) -> R) -> R {
        let r = f(Arc::make_mut(&mut self.chat.write()));
        self.chat_gen.fetch_add(1, Ordering::AcqRel);
        r
    }

    /// A command for the engine driver; dropped by an offline hub.
    pub fn send(&self, cmd: Cmd) {
        if let Some(tx) = &*self.driver.lock() {
            let _ = tx.send(Msg::Cmd(cmd));
        }
    }

    /// Current tree, if any, and whether its scan finished.
    pub fn tree(&self) -> Option<(Arc<RwLock<Tree>>, bool)> {
        let s = self.scan.read();
        s.tree.clone().map(|t| (t, s.finished))
    }

    pub fn set_scan(&self, tree: Option<Arc<RwLock<Tree>>>, finished: bool) {
        let root = tree.as_ref().map(|t| t.read().root_path().to_path_buf());
        let changed_root = {
            let mut s = self.scan.write();
            let changed = s.root != root;
            *s = ScanRef { tree: tree.clone(), finished, root };
            changed
        };
        if changed_root {
            self.clear();
        } else if finished {
            self.recompute_bytes();
        }
        if finished {
            crate::tools::sql::invalidate(self);
        }
        self.bump();
    }

    /// Re-sum `bytes` of suggestions and summary lines from the current tree.
    pub fn recompute_bytes(&self) {
        let Some((tree, _)) = self.tree() else { return };
        let t = tree.read();
        let mut st = self.state.write();
        for s in &mut st.suggestions {
            sort_by_size(&t, &mut s.paths);
            s.bytes = sum_allocated(&t, &s.paths);
        }
        for l in &mut st.summary {
            if let Some(p) = &l.path {
                l.bytes = resolve(&t, &p.to_string_lossy()).map(|id| t.get(id).allocated).unwrap_or(0);
            }
        }
        drop(st);
        self.bump();
    }

    pub fn paths_removed(&self, removed: &[PathBuf]) {
        let gone = |p: &PathBuf| removed.iter().any(|r| p.starts_with(r));
        self.edit(|s| {
            for sg in &mut s.suggestions {
                sg.paths.retain(|p| !gone(p));
            }
            s.suggestions.retain(|sg: &Suggestion| !sg.paths.is_empty());
            s.highlights.retain(|h| !gone(&h.path));
            s.summary.retain(|l| !l.path.as_ref().is_some_and(gone));
            s.tips.retain(|t| !t.path.as_ref().is_some_and(gone));
        });
        self.recompute_bytes();
    }

    pub fn set_model_status(&self, text: &str) {
        self.run.lock().model_status = text.chars().take(60).collect();
        self.refresh_status();
    }

    /// Derive `AiStatus` from the run and the chat; bump the generation when it changed.
    pub fn refresh_status(&self) {
        let st = {
            let chat = self.chat.read();
            compute_status(&self.run.lock(), &chat)
        };
        let mut s = self.state.write();
        if s.status.phase != st.phase || s.status.text != st.text || s.status.steps != st.steps {
            s.status = st;
            drop(s);
            self.bump();
        }
    }
}

fn compute_status(r: &Run, c: &ChatState) -> AiStatus {
    if !r.live {
        return AiStatus { phase: Phase::Offline, text: heft_i18n::t("ai-status-offline").into(), steps: 0 };
    }
    if r.working {
        let text = if !r.model_status.is_empty() {
            r.model_status.clone()
        } else if let Some(t) = &r.tool {
            t.clone()
        } else {
            String::new()
        };
        return AiStatus { phase: Phase::Working, text, steps: r.steps };
    }
    // An agent does not need the engine.
    let agent = matches!(c.via, Some(Via::Claude | Via::Codex));
    match &c.engine {
        EngineState::Idle | EngineState::Starting if !agent || c.detecting => {
            return AiStatus { phase: Phase::Starting, text: heft_i18n::t("ai-status-starting").into(), steps: 0 };
        }
        EngineState::Failed(e) if !agent => return AiStatus { phase: Phase::Error, text: e.clone(), steps: 0 },
        _ => {}
    }
    if let Some(e) = &r.error {
        return AiStatus { phase: Phase::Error, text: e.clone(), steps: r.steps };
    }
    if c.needs_key() {
        return AiStatus { phase: Phase::Starting, text: heft_i18n::t("ai-status-nokey").into(), steps: 0 };
    }
    AiStatus { phase: Phase::Idle, text: String::new(), steps: r.steps }
}
