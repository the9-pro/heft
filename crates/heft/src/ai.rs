//! The assistant in the app: owns the `AiHub`, polls it on the 100 ms timer
//! and keeps the snapshot every AI view draws from. Marks (which tree nodes a
//! suggestion or highlight points at) are resolved by a background job, so
//! the table, the map and the panel only do hash lookups while painting.

use crate::app::{HeftApp, P_AI, P_HOVER, P_ROOT, P_TABLE, P_TOOLBAR};
use crate::ai_host::{HeftHost, find_path};
use crate::theme::Pal;
use gpui_kit::*;
use heft_ai::{AiHub, AiState, Phase, Verdict};
use heft_core::{NodeId, Tree};
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Colour family of a mark.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Tone {
    Safe,
    Prob,
    Review,
    Keep,
    Blue,
    Red,
    Purple,
}

impl Tone {
    pub fn of(v: Verdict) -> Tone {
        match v {
            Verdict::Safe => Tone::Safe,
            Verdict::ProbablySafe => Tone::Prob,
            Verdict::Review => Tone::Review,
            Verdict::Keep => Tone::Keep,
        }
    }
    fn named(c: &str) -> Tone {
        match c {
            "green" => Tone::Safe,
            "amber" => Tone::Review,
            "red" => Tone::Red,
            "purple" => Tone::Purple,
            "gray" | "grey" => Tone::Keep,
            _ => Tone::Blue,
        }
    }
    pub fn color(self, p: &Pal) -> Hsla {
        match self {
            Tone::Safe => p.v_safe,
            Tone::Prob => p.v_prob,
            Tone::Review => p.v_review,
            Tone::Keep => p.v_keep,
            Tone::Blue => p.accent,
            Tone::Red => p.danger,
            Tone::Purple => p.v_purple,
        }
    }
    /// Lit by the map spotlight: something that can be freed.
    pub fn freeable(self) -> bool {
        matches!(self, Tone::Safe | Tone::Prob | Tone::Review)
    }
}

pub fn verdict_label(v: Verdict) -> &'static str {
    crate::i18n::t(match v {
        Verdict::Safe => "verdict-safe",
        Verdict::ProbablySafe => "verdict-probably-safe",
        Verdict::Review => "verdict-review",
        Verdict::Keep => "verdict-keep",
    })
}

pub struct Mark {
    pub tone: Tone,
    pub label: SharedString,
    /// Title and reason (suggestion) or label and note (highlight).
    pub title: SharedString,
    pub note: SharedString,
}

/// Marks resolved against one tree.
#[derive(Default)]
pub struct MarkSet {
    pub list: Vec<Mark>,
    pub by_node: HashMap<NodeId, u16>,
    /// Marked nodes and all their ancestors: the "Findings only" filter.
    pub keep: Arc<HashSet<NodeId>>,
    /// Looked up in a finished tree: a path without a node will not turn up later.
    pub complete: bool,
    /// Nodes of each suggestion, for "Show" and clicks on paths.
    pub by_sugg: HashMap<u64, Vec<NodeId>>,
    pub node_of: HashMap<PathBuf, NodeId>,
}

impl MarkSet {
    pub fn get(&self, id: NodeId) -> Option<&Mark> {
        self.by_node.get(&id).map(|&i| &self.list[i as usize])
    }
}

pub(crate) fn build_marks(tree: &Tree, st: &AiState) -> MarkSet {
    let mut m = MarkSet::default();
    let mut keep = HashSet::new();
    let mut put = |m: &mut MarkSet, path: &PathBuf, mark: u16| -> Option<NodeId> {
        let id = find_path(tree, path)?;
        m.node_of.insert(path.clone(), id);
        m.by_node.entry(id).or_insert(mark);
        let mut cur = Some(id);
        while let Some(c) = cur {
            if !keep.insert(c) {
                break;
            }
            cur = tree.get(c).parent;
        }
        Some(id)
    };
    for s in st.suggestions.iter().filter(|s| !s.dismissed) {
        let ix = m.list.len() as u16;
        m.list.push(Mark {
            tone: Tone::of(s.verdict),
            label: verdict_label(s.verdict).into(),
            title: s.title.clone().into(),
            note: s.reason.clone().into(),
        });
        let ids: Vec<NodeId> = s.paths.iter().filter_map(|p| put(&mut m, p, ix)).collect();
        m.by_sugg.insert(s.id, ids);
    }
    for h in &st.highlights {
        let ix = m.list.len() as u16;
        m.list.push(Mark { tone: Tone::named(&h.color), label: h.label.clone().into(), title: h.label.clone().into(), note: h.note.clone().into() });
        put(&mut m, &h.path, ix);
    }
    m.keep = Arc::new(keep);
    m
}

/// A cheap fingerprint of what the marks depend on.
pub(crate) fn marks_sig(st: &AiState) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for s in &st.suggestions {
        (s.id, s.dismissed, s.verdict, &s.paths, &s.title).hash(&mut h);
    }
    for x in &st.highlights {
        (&x.path, &x.label, &x.color).hash(&mut h);
    }
    h.finish()
}

fn status_sig(st: &AiState) -> (Phase, String, u32) {
    (st.status.phase, st.status.text.clone(), st.status.steps)
}

pub struct AiUi {
    pub hub: AiHub,
    pub host: Arc<HeftHost>,
    pub st: Arc<AiState>,
    seen_gen: u64,
    marks_sig: u64,
    marks_seq: u64,
    pub demo: bool,
    pub marks: Arc<MarkSet>,
    /// Suggestion cards ticked for removal.
    pub checked: HashSet<u64>,
    pub open_reason: HashSet<u64>,
    pub open_paths: HashSet<u64>,
    pub keep_open: bool,
    /// The list of hidden groups is open.
    pub hidden_open: bool,
    /// Suggestion whose paths are outlined on the map ("Show").
    pub show: Option<u64>,
    /// The chat is shown in the panel instead of the insights.
    pub chat: bool,
    pub cu: crate::ai_chat::ChatUi,
    /// Tips hidden locally right away (the hub learns too).
    pub tips_gone: HashSet<u64>,
    /// The tip fading out, and since when.
    pub tip_closing: Option<(u64, Instant)>,
    pub pulse: u8,
    pulse_at: Instant,
    pub drag: Option<(f32, f32)>,
    /// Dev switch HEFT_AI_VIEW=confirm: the removal dialog, opened once the demo findings are in.
    pub dev_confirm: bool,
    /// Dev switches HEFT_AI_SCRIPT / HEFT_AI_ASK / HEFT_AI_VIEW: steps run once the scan ends.
    pub script: Option<crate::ai_dev::Script>,
}

impl AiUi {
    pub fn new(window: &mut Window, cx: &mut Context<HeftApp>) -> (AiUi, Vec<Subscription>) {
        let host = Arc::new(HeftHost::default());
        let demo = std::env::var_os("HEFT_AI_DEMO").is_some();
        // The demo fills fake findings and needs no engine.
        let hub = if demo { AiHub::offline(host.clone()) } else { AiHub::start(host.clone()) };
        let (cu, subs) = crate::ai_chat::ChatUi::new(window, cx);
        let ui = AiUi {
            hub,
            host,
            st: Arc::default(),
            seen_gen: 0,
            marks_sig: 0,
            marks_seq: 0,
            demo,
            marks: Arc::default(),
            checked: HashSet::new(),
            open_reason: HashSet::new(),
            open_paths: HashSet::new(),
            keep_open: false,
            hidden_open: false,
            show: None,
            chat: false,
            cu,
            tips_gone: HashSet::new(),
            tip_closing: None,
            pulse: 0,
            pulse_at: Instant::now(),
            drag: None,
            dev_confirm: std::env::var("HEFT_AI_VIEW").is_ok_and(|v| v == "confirm"),
            script: crate::ai_dev::Script::from_env(),
        };
        (ui, subs)
    }

    pub fn working(&self) -> bool {
        self.st.status.phase == Phase::Working
    }

    /// Sum that can be freed: safe and probably safe, not dismissed.
    pub fn freeable(&self) -> u64 {
        self.st.reclaimable(Verdict::Safe) + self.st.reclaimable(Verdict::ProbablySafe)
    }

    /// The tip to show now: the first one not dismissed.
    pub fn current_tip(&self) -> Option<&heft_ai::Tip> {
        self.st.tips.iter().find(|t| !self.tips_gone.contains(&t.id))
    }
}

impl HeftApp {
    /// Part of the 100 ms timer: notify only what changed.
    pub fn ai_tick(&mut self, cx: &mut Context<Self>) {
        let g = self.ai.hub.generation();
        if g != self.ai.seen_gen {
            self.ai.seen_gen = g;
            let st = Arc::new(self.ai.hub.state());
            if let Some(root) = &self.root_path {
                crate::snapshot::save_findings(root.clone(), st.clone(), self.snap.offer);
            }
            self.ai_set_state(st, cx);
        }
        if self.ai.working() && self.ai.pulse_at.elapsed() >= Duration::from_millis(400) {
            self.ai.pulse_at = Instant::now();
            self.ai.pulse = self.ai.pulse.wrapping_add(1);
            self.touch(P_TOOLBAR | P_AI, cx);
        }
        if let Some((id, at)) = self.ai.tip_closing {
            if at.elapsed() >= Duration::from_millis(240) {
                self.ai.tip_closing = None;
                self.ai.tips_gone.insert(id);
                self.ai.hub.dismiss_tip(id);
                self.touch(P_ROOT | P_AI, cx);
            }
        }
    }

    /// Swap a new snapshot in and notify the parts it touches.
    pub fn ai_set_state(&mut self, st: Arc<AiState>, cx: &mut Context<Self>) {
        let old = std::mem::replace(&mut self.ai.st, st);
        let mut parts = 0;
        if status_sig(&old) != status_sig(&self.ai.st) {
            parts |= P_TOOLBAR | P_AI;
        }
        let sig = marks_sig(&self.ai.st);
        if sig != self.ai.marks_sig {
            self.ai.marks_sig = sig;
            // A tick is for what the person saw: not for a card that says "careful" by now, or holds more.
            let before: HashMap<u64, &heft_ai::Suggestion> = old.suggestions.iter().map(|s| (s.id, s)).collect();
            let same = |s: &heft_ai::Suggestion| {
                before.get(&s.id).is_some_and(|b| {
                    let had: HashSet<&PathBuf> = b.paths.iter().collect();
                    s.verdict as u8 <= b.verdict as u8 && s.paths.iter().all(|p| had.contains(p))
                })
            };
            let live: HashSet<u64> = self.ai.st.suggestions.iter().filter(|s| !s.dismissed && s.verdict != Verdict::Keep && same(s)).map(|s| s.id).collect();
            self.ai.checked.retain(|id| live.contains(id));
            self.request_marks(cx);
        }
        // Summary, sizes, sources: cheap to redraw the panel on any change.
        parts |= P_AI | P_TOOLBAR;
        let tip = |s: &AiState| s.tips.iter().map(|t| t.id).collect::<Vec<_>>();
        if tip(&old) != tip(&self.ai.st) {
            parts |= P_ROOT;
        }
        self.touch(parts, cx);
    }

    /// Resolve the paths of suggestions and highlights to nodes, in the background.
    pub fn request_marks(&mut self, cx: &mut Context<Self>) {
        let Some(scan) = &self.scan else { return };
        self.ai.marks_seq += 1;
        let (seq, epoch) = (self.ai.marks_seq, self.scan_epoch);
        let tree = scan.tree().clone();
        let st = self.ai.st.clone();
        let complete = scan.is_finished();
        let task = cx.background_spawn(async move { crate::crash::guard(|| MarkSet { complete, ..build_marks(&tree.read(), &st) }) });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let Some(marks) = task.await else { return };
            let _ = this.update(cx, |this, cx| {
                if this.ai.marks_seq != seq || this.scan_epoch != epoch {
                    return;
                }
                this.ai.marks = Arc::new(marks);
                if this.settings.findings_only {
                    this.request_rows(cx);
                }
                this.request_map(cx);
                let root = if this.ai.dev_confirm { P_ROOT } else { 0 };
                this.touch(P_TABLE | P_HOVER | P_AI | P_TOOLBAR | root, cx);
            });
        })
        .detach();
    }

    /// Another folder is opened: nothing ticked, unfolded or hidden for the last one stays.
    pub fn ai_forget(&mut self) {
        let ai = &mut self.ai;
        ai.checked.clear();
        ai.open_reason.clear();
        ai.open_paths.clear();
        ai.tips_gone.clear();
        ai.tip_closing = None;
        ai.show = None;
    }

    /// Keep the hub's tree in sync: scan start, finish, home.
    pub fn ai_sync_scan(&mut self) {
        let tree = self.scan.as_ref().map(|s| s.tree().clone());
        let finished = self.scan.as_ref().is_some_and(|s| s.is_finished());
        *self.ai.host.tree.lock() = tree.clone();
        self.ai.hub.show_scan(tree.as_ref().and(self.root_path.clone()), tree, finished);
    }

    /// The scan just ended (or a snapshot was opened): the demo fills its
    /// fake findings now, unless findings were kept from the last run.
    pub fn ai_scan_finished(&mut self, cx: &mut Context<Self>) {
        self.ai_sync_scan();
        self.ai_start_script(cx);
        if self.ai.demo && self.ai.hub.state().suggestions.is_empty() {
            self.ai_fill_demo(cx);
        } else if !self.ai.marks.by_node.is_empty() || !self.ai.st.suggestions.is_empty() || !self.ai.st.highlights.is_empty() {
            // Node ids of a rescan differ: resolve again.
            self.request_marks(cx);
        }
    }

    pub fn toggle_ai_panel(&mut self, cx: &mut Context<Self>) {
        self.settings.ai_panel = !self.settings.ai_panel;
        self.settings.save();
        self.touch(P_ROOT | P_TOOLBAR | P_AI, cx);
    }

    pub fn open_ai_panel(&mut self, cx: &mut Context<Self>) {
        if !self.settings.ai_panel {
            self.toggle_ai_panel(cx);
        }
    }

    /// "Ask AI": send the question and show the chat, where the answer streams in.
    pub fn ai_ask(&mut self, prompt: &str, about: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) {
        self.ai.hub.ask(prompt, about.as_deref());
        self.open_ai_panel(cx);
        self.ai_open_chat(window, cx);
    }

    pub fn ai_ask_path(&mut self, path: PathBuf, window: &mut Window, cx: &mut Context<Self>) {
        self.ai_ask(crate::i18n::t("ask-folder"), Some(path), window, cx);
    }

    pub fn ai_dismiss(&mut self, id: u64, cx: &mut Context<Self>) {
        self.ai.hub.dismiss_suggestion(id);
        self.ai.checked.remove(&id);
        if self.ai.show == Some(id) {
            self.ai.show = None;
        }
        self.touch(P_AI | P_TOOLBAR, cx);
    }

    /// Select a path in the tree (expanding to it), resolving it if the marks do not know it.
    pub fn ai_reveal(&mut self, path: &std::path::Path, cx: &mut Context<Self>) {
        if let Some(&id) = self.ai.marks.node_of.get(path) {
            return self.reveal_in_tree(id, cx);
        }
        let (path, epoch) = (path.to_path_buf(), self.scan_epoch);
        let Some(task) = self.read_tree(cx, move |t| find_path(t, &path)) else { return };
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            if let Some(id) = task.await {
                let _ = this.update(cx, |this, cx| {
                    if this.scan_epoch == epoch {
                        this.reveal_in_tree(id, cx);
                    }
                });
            }
        })
        .detach();
    }

    /// The person removed these: tell the hub.
    pub fn ai_removed(&mut self, paths: &[PathBuf]) {
        self.ai.hub.paths_removed(paths);
    }
}
