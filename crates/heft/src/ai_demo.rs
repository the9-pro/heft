//! Dev switch HEFT_AI_DEMO=1: fill the assistant state with realistic fake
//! findings picked from the scanned tree (real folders, so every path
//! resolves), to see the UI before the engine answers. HEFT_AI_DEMO=working
//! also shows a running turn.

use crate::app::HeftApp;
use crate::i18n::{Arg, t, tf};
use gpui_kit::*;
use heft_ai::{AiState, AiStatus, Highlight, Phase, Suggestion, SummaryLine, Tip, Verdict};
use heft_core::{NodeId, NodeKind, Tree};
use std::collections::HashSet;

struct Group {
    names: &'static [&'static str],
    /// Names its texts in the catalog (`texts`).
    key: &'static str,
    verdict: Verdict,
    category: &'static str,
    source: Option<&'static str>,
}

const GROUPS: &[Group] = &[
    Group { names: &["target"], key: "rust", verdict: Verdict::Safe, category: "build", source: Some("https://doc.rust-lang.org/cargo/commands/cargo-clean.html") },
    Group {
        names: &["__pycache__", ".pytest_cache", ".mypy_cache", ".ruff_cache", ".cache", ".next", ".turbo", ".parcel-cache"],
        key: "tools",
        verdict: Verdict::Safe,
        category: "cache",
        source: None,
    },
    Group { names: &["node_modules"], key: "node", verdict: Verdict::ProbablySafe, category: "build", source: Some("https://docs.npmjs.com/cli/commands/npm-install") },
    Group { names: &[".venv", "venv"], key: "venv", verdict: Verdict::ProbablySafe, category: "build", source: None },
    Group { names: &["dist", "build", "out"], key: "dist", verdict: Verdict::Review, category: "build", source: None },
    Group { names: &[".git"], key: "git", verdict: Verdict::Keep, category: "other", source: None },
];

/// Title, reason and consequence of a demo group in the UI language.
fn texts(key: &str) -> (&'static str, &'static str, &'static str) {
    match key {
        "rust" => (t("demo-rust-title"), t("demo-rust-reason"), t("demo-rust-consequence")),
        "tools" => (t("demo-tools-title"), t("demo-tools-reason"), t("demo-tools-consequence")),
        "node" => (t("demo-node-title"), t("demo-node-reason"), t("demo-node-consequence")),
        "venv" => (t("demo-venv-title"), t("demo-venv-reason"), t("demo-venv-consequence")),
        "dist" => (t("demo-dist-title"), t("demo-dist-reason"), t("demo-dist-consequence")),
        _ => (t("demo-git-title"), t("demo-git-reason"), ""),
    }
}

/// Walk the arena once: the largest folders of each group, nested ones skipped.
fn demo_state(t: &Tree, working: bool) -> AiState {
    let mut found: Vec<Vec<(u64, NodeId)>> = vec![Vec::new(); GROUPS.len()];
    let mut biggest_file: Option<(u64, NodeId)> = None;
    for i in 1..t.len() as u32 {
        let id = NodeId(i);
        if t.is_removed(id) {
            continue;
        }
        let n = t.get(id);
        if n.kind != NodeKind::Dir {
            if biggest_file.is_none_or(|b| n.allocated > b.0) {
                biggest_file = Some((n.allocated, id));
            }
            continue;
        }
        if let Some(g) = GROUPS.iter().position(|g| g.names.contains(&n.name)) {
            if n.allocated >= 1 << 20 {
                found[g].push((n.allocated, id));
            }
        }
    }
    let mut taken: HashSet<NodeId> = HashSet::new();
    let mut st = AiState::default();
    for (g, mut list) in GROUPS.iter().zip(found) {
        list.sort_by(|a, b| b.0.cmp(&a.0));
        let mut paths = Vec::new();
        let mut bytes = 0;
        for (size, id) in list {
            // Inside something already suggested: it goes with that.
            let mut cur = Some(id);
            let mut inside = false;
            while let Some(c) = cur {
                if taken.contains(&c) {
                    inside = true;
                    break;
                }
                cur = t.get(c).parent;
            }
            if inside || paths.len() >= 14 {
                continue;
            }
            taken.insert(id);
            paths.push(t.path(id));
            bytes += size;
        }
        if paths.is_empty() {
            continue;
        }
        let (title, reason, consequence) = texts(g.key);
        st.suggestions.push(Suggestion {
            id: st.suggestions.len() as u64 + 1,
            title: title.into(),
            verdict: g.verdict,
            reason: reason.into(),
            consequence: consequence.into(),
            category: g.category.into(),
            paths,
            bytes,
            source_url: g.source.map(String::from),
            dismissed: false,
            detect: None,
        });
    }
    let root = t.root();
    let total = t.get(root).allocated.max(1);
    let mut kids: Vec<NodeId> = t.children_iter(root).filter(|&c| !t.is_removed(c)).collect();
    kids.sort_by_key(|&c| std::cmp::Reverse(t.get(c).allocated));
    for &c in kids.iter().take(4) {
        let n = t.get(c);
        let pct = crate::i18n::percent_value(n.allocated as f64 * 100. / total as f64, 0);
        st.summary.push(SummaryLine {
            text: tf("demo-summary-share", &[("name", Arg::Str(n.name)), ("share", Arg::Str(&pct))]),
            path: Some(t.path(c)),
            bytes: n.allocated,
        });
    }
    let build: u64 = st.suggestions.iter().filter(|s| s.category == "build").map(|s| s.bytes).sum();
    let projects: usize = st.suggestions.iter().filter(|s| s.category == "build").map(|s| s.paths.len()).sum();
    if build > 0 {
        st.summary.push(SummaryLine {
            text: tf("demo-summary-build", &[("n", projects.into())]),
            path: None,
            bytes: build,
        });
    }
    if let Some((_, id)) = biggest_file {
        st.highlights.push(Highlight {
            path: t.path(id),
            label: crate::i18n::t("demo-largest-label").into(),
            color: "purple".into(),
            note: crate::i18n::t("demo-largest-note").into(),
        });
    }
    if let Some(s) = st.suggestions.first() {
        st.tips.push(Tip {
            id: 1,
            text: tf("demo-tip-first", &[("title", Arg::Str(&s.title)), ("size", Arg::Str(&crate::ai_panel::size_text(s.bytes)))]),
            path: s.paths.first().cloned(),
        });
    }
    st.tips.push(Tip { id: 2, text: crate::i18n::t("demo-tip-sort").into(), path: None });
    st.status = if working {
        AiStatus { phase: Phase::Working, text: crate::i18n::t("demo-status").into(), steps: 7 }
    } else {
        AiStatus { phase: Phase::Idle, text: String::new(), steps: 0 }
    };
    st
}

impl HeftApp {
    pub fn ai_fill_demo(&mut self, cx: &mut Context<Self>) {
        let Some(scan) = &self.scan else { return };
        let tree = scan.tree().clone();
        let epoch = self.scan_epoch;
        let working = std::env::var("HEFT_AI_DEMO").is_ok_and(|v| v == "working");
        let task = cx.background_spawn(async move { demo_state(&tree.read(), working) });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let st = task.await;
            let _ = this.update(cx, |this, _| {
                if this.scan_epoch == epoch {
                    // Picked up by the next tick, like real findings.
                    this.ai.hub.set_state(st);
                }
            });
        })
        .detach();
    }
}
