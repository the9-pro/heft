//! Shared state behind `AiHub`: the findings the UI draws, the conversation,
//! the scan in use, the channel to the engine driver and what the run looks like.

use crate::engine::{Cmd, Msg};
use crate::tools::common::resolve;
use crate::{AiState, AiStatus, ChatState, EngineState, Host, Phase, Suggestion, Via};
use heft_core::Tree;
use parking_lot::{Mutex, RwLock, RwLockReadGuard};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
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
    /// The scan root the last turn started on (`None`: there was no scan): its findings are about that one.
    pub root: Option<PathBuf>,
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
    /// `resum` requests its thread has not answered yet.
    resum: AtomicU64,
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
            resum: AtomicU64::new(0),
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
        let r = Self::edit_in(&mut self.state.write(), f);
        self.bump();
        r
    }

    fn edit_in<R>(s: &mut AiState, f: impl FnOnce(&mut AiState) -> R) -> R {
        let r = f(s);
        s.retotal();
        r
    }

    /// An edit by the model's tools: refused once another folder is open than the one the turn is
    /// about. `show_scan` changes the root before it clears the findings, so under the state lock
    /// this either sees the new root or is cleared right after.
    pub fn model_edit<R>(&self, f: impl FnOnce(&mut AiState) -> R) -> Result<R, String> {
        let mut st = self.state.write();
        let turn = self.run.lock().root.clone();
        if turn.is_some() && turn != self.scan.read().root {
            return Err("The person opened another folder in Heft: this turn is about the previous one and cannot change the findings any more. Stop here.".into());
        }
        let r = Self::edit_in(&mut st, f);
        drop(st);
        self.bump();
        Ok(r)
    }

    /// Forget all suggestions, highlights, tips and the summary.
    pub fn clear(&self) {
        self.edit(AiState::clear);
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

    /// `show_scan` for callers off the UI thread: asks the tree for its root.
    pub fn set_scan(self: &Arc<Self>, tree: Option<Arc<RwLock<Tree>>>, finished: bool) {
        let root = tree.as_ref().map(|t| t.read().root_path().to_path_buf());
        self.show_scan(root, tree, finished);
    }

    /// `root` is the root path of `tree`. Never waits for the tree: sums are taken on a thread.
    pub fn show_scan(self: &Arc<Self>, root: Option<PathBuf>, tree: Option<Arc<RwLock<Tree>>>, finished: bool) {
        let changed_root = {
            let mut s = self.scan.write();
            let changed = s.root != root;
            *s = ScanRef { tree, finished, root };
            changed
        };
        if changed_root {
            self.clear();
            // The turn is about the previous folder. (With no scan before it is about none.)
            let r = self.run.lock();
            if r.working && r.root.is_some() {
                self.send(Cmd::Stop);
            }
        }
        crate::tools::sql::invalidate(self);
        if finished {
            self.resum();
        }
        self.bump();
    }

    /// Sum the findings again from the current finished tree, on a thread: it looks up every flagged
    /// path by name. One thread at a time; requests made meanwhile are answered by another round.
    pub fn resum(self: &Arc<Self>) {
        if self.resum.fetch_add(1, Ordering::AcqRel) > 0 {
            return;
        }
        let me = self.clone();
        std::thread::spawn(move || {
            let mut seen = me.resum.load(Ordering::Acquire);
            loop {
                let ok = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| me.resum_now()));
                match me.resum.compare_exchange(seen, 0, Ordering::AcqRel, Ordering::Acquire) {
                    Err(newer) if ok.is_ok() => seen = newer,
                    Err(_) => return me.resum.store(0, Ordering::Release),
                    Ok(_) => return,
                }
            }
        });
    }

    fn resum_now(&self) {
        let Some((tree, true)) = self.tree() else { return };
        let (paths, old) = {
            let st = self.state.read();
            let mut paths: HashSet<PathBuf> = st.suggestions.iter().flat_map(|s| s.paths.iter().cloned()).collect();
            paths.extend(st.summary.iter().filter_map(|l| l.path.clone()));
            (paths, st.sizes.clone())
        };
        let mut sizes: HashMap<PathBuf, u64> = HashMap::with_capacity(paths.len());
        {
            let mut t = tree.read();
            for (i, p) in paths.iter().enumerate() {
                if i % 64 == 63 {
                    // A writer waiting here would turn away every other reader, the window included.
                    RwLockReadGuard::bump(&mut t);
                }
                match resolve(&t, &p.to_string_lossy()) {
                    Some(id) => {
                        sizes.insert(p.clone(), t.get(id).allocated);
                    }
                    // Not readable now: what is known of it stays.
                    None if unread(&t, p) => {
                        if let Some(&b) = old.get(p) {
                            sizes.insert(p.clone(), b);
                        }
                    }
                    None => {
                        sizes.insert(p.clone(), 0);
                    }
                }
            }
        }
        // Another tree meanwhile: its own request follows.
        if self.scan.read().tree.as_ref().is_none_or(|t| !Arc::ptr_eq(t, &tree)) {
            return;
        }
        self.edit(|st| {
            for s in &mut st.suggestions {
                // A path not measured (unreadable, or flagged since) leaves the card's sum alone.
                if s.paths.iter().all(|p| sizes.contains_key(p)) {
                    s.paths.sort_by_key(|p| std::cmp::Reverse(sizes[p]));
                    s.bytes = crate::totals::union(&s.paths, &sizes);
                }
            }
            for l in &mut st.summary {
                if let Some(&b) = l.path.as_ref().and_then(|p| sizes.get(p)) {
                    l.bytes = b;
                }
            }
            // Keep what was flagged while this ran.
            for (p, &b) in st.sizes.iter().filter(|(p, _)| !paths.contains(*p)) {
                sizes.insert(p.clone(), b);
            }
            st.sizes = Arc::new(sizes);
        });
    }

    /// The person removed these: findings about them or about anything inside go at once.
    pub fn paths_removed(self: &Arc<Self>, removed: &[PathBuf]) {
        let removed: HashSet<&Path> = removed.iter().map(PathBuf::as_path).collect();
        let gone = |p: &PathBuf| p.ancestors().any(|a| removed.contains(a));
        self.edit(|s| {
            for sg in &mut s.suggestions {
                sg.paths.retain(|p| !gone(p));
            }
            s.suggestions.retain(|sg: &Suggestion| !sg.paths.is_empty());
            s.highlights.retain(|h| !gone(&h.path));
            s.summary.retain(|l| !l.path.as_ref().is_some_and(gone));
            s.tips.retain(|t| !t.path.as_ref().is_some_and(gone));
        });
        self.resum();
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

/// `path` is not in the tree because a folder above it could not be read, or is being read again
/// with administrator rights.
fn unread(t: &Tree, path: &Path) -> bool {
    path.ancestors().skip(1).find_map(|a| resolve(t, &a.to_string_lossy())).is_none_or(|id| {
        let f = t.get(id).flags;
        f.error || f.pending
    })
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
        let text = match c.api.provider {
            crate::ApiProvider::DeepSeek => heft_i18n::t("ai-status-nokey").to_string(),
            p => heft_i18n::tf("ai-status-nokey-api", &[("provider", heft_i18n::Arg::Str(crate::trouble::provider_name(p)))]),
        };
        return AiStatus { phase: Phase::Starting, text, steps: 0 };
    }
    AiStatus { phase: Phase::Idle, text: String::new(), steps: r.steps }
}
