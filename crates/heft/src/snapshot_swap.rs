//! A root opened from its snapshot is rescanned in the background; when the
//! fresh tree is complete it replaces the snapshot. Expanded folders, the
//! selection and the map root are carried over by path (node ids differ
//! between trees), the scroll position stays. The findings are checked
//! against the change: paths gone are dropped, a real change under them
//! offers a new analysis.

use crate::ai_host::find_path;
use crate::app::{HeftApp, P_AI, P_ALL, P_TOOLBAR};
use gpui_kit::*;
use heft_ai::AiState;
use heft_core::{NodeId, NodeKind, Tree};
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

/// A change smaller than this never counts (build folders and caches move by
/// tens of megabytes with every build; that is not worth a new analysis).
const BIG: u64 = 256 << 20;

/// What the refresh did to the paths the findings rely on.
#[derive(Default)]
struct Diff {
    removed: Vec<PathBuf>,
    changed: bool,
}

fn same_name(a: &str, b: &str) -> bool {
    if cfg!(windows) { a.to_lowercase() == b.to_lowercase() } else { a == b }
}

fn compare(old: &Tree, new: &Tree, st: &AiState) -> Diff {
    let mut paths: Vec<&PathBuf> = st.suggestions.iter().filter(|s| !s.dismissed).flat_map(|s| &s.paths).collect();
    paths.extend(st.highlights.iter().map(|h| &h.path));
    paths.extend(st.summary.iter().filter_map(|l| l.path.as_ref()));
    paths.extend(st.tips.iter().filter_map(|t| t.path.as_ref()));
    let mut seen = HashSet::new();
    let mut d = Diff::default();
    for p in paths {
        if !seen.insert(p) {
            continue;
        }
        // Not in the snapshot either: nothing to compare with.
        let Some(o) = find_path(old, p) else { continue };
        let Some(n) = find_path(new, p) else {
            d.removed.push(p.clone());
            continue;
        };
        let (a, b) = (old.get(o).allocated, new.get(n).allocated);
        let delta = a.abs_diff(b);
        if delta >= BIG && delta * 5 >= a {
            eprintln!("[snapshot] changed under the findings: {} {a} -> {b} bytes", p.display());
            d.changed = true;
        }
        if new.get(n).kind == NodeKind::Dir && !d.changed {
            let before: Vec<&str> = old.children_iter(o).map(|c| old.get(c).name).collect();
            if let Some(c) = new.children_iter(n).find(|&c| {
                let x = new.get(c);
                x.allocated >= BIG && !before.iter().any(|b| same_name(b, x.name))
            }) {
                eprintln!("[snapshot] new under the findings: {}", new.path(c).display());
                d.changed = true;
            }
        }
    }
    d.changed |= !d.removed.is_empty();
    d
}

/// Old node ids to the same paths in the new tree.
struct Carried {
    expanded: HashSet<NodeId>,
    selected: Option<NodeId>,
    map_root: Option<NodeId>,
    diff: Diff,
}

impl HeftApp {
    /// Part of the 100 ms timer: start the swap once the refresh is complete.
    pub fn snap_tick(&mut self, cx: &mut Context<Self>) {
        let Some(fresh) = &self.snap.refresh else { return };
        if self.snap.swapping || !fresh.is_finished() {
            return;
        }
        if fresh.progress().cancelled {
            crate::app::drop_in_background(self.snap.refresh.take());
            return;
        }
        let Some(scan) = &self.scan else { return };
        self.snap.swapping = true;
        let (old, new, remover) = (scan.tree().clone(), fresh.tree().clone(), fresh.remover());
        let removed = std::mem::take(&mut self.snap.removed);
        let (expanded, selected, map_root) = (self.expanded.clone(), self.selected, self.map_root);
        let (st, epoch, t0) = (Arc::new(self.ai.hub.state()), self.scan_epoch, Instant::now());
        let task = cx.background_spawn(async move {
            // Deleted while the refresh ran, after it had listed them.
            for p in &removed {
                let id = find_path(&new.read(), p);
                if let Some(id) = id {
                    remover.remove(id, p);
                }
            }
            let (o, n) = (old.read(), new.read());
            let mut memo: HashMap<NodeId, Option<NodeId>> = HashMap::new();
            let mut carry = |id: NodeId| *memo.entry(id).or_insert_with(|| find_path(&n, &o.path(id)));
            let expanded: HashSet<NodeId> = expanded.iter().filter_map(|&id| carry(id)).chain([n.root()]).collect();
            let selected = selected.and_then(&mut carry).or(Some(n.root()));
            let map_root = map_root.and_then(&mut carry);
            Carried { expanded, selected, map_root, diff: compare(&o, &n, &st) }
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let c = task.await;
            let _ = this.update(cx, |this, cx| {
                this.snap.swapping = false;
                if this.scan_epoch == epoch && this.snap.refresh.is_some() {
                    this.swap_in(c, t0, cx);
                }
            });
        })
        .detach();
    }

    fn swap_in(&mut self, c: Carried, t0: Instant, cx: &mut Context<Self>) {
        let Some(fresh) = self.snap.refresh.take() else { return };
        eprintln!(
            "[snapshot] refresh scan {:.1} s, carried over in {} ms, {} findings paths gone, offer: {}",
            fresh.progress().elapsed.as_secs_f64(),
            t0.elapsed().as_millis(),
            c.diff.removed.len(),
            c.diff.changed
        );
        self.progress = fresh.progress();
        crate::app::drop_in_background(self.scan.replace(fresh));
        self.snap.shown = None;
        self.snap.taken = crate::snapshot::now();
        self.snap.no_anim = true;
        self.expanded = Arc::new(c.expanded);
        self.selected = c.selected;
        self.sel_ix = None;
        self.map_root = c.map_root;
        // Results of jobs on the old tree are dropped by the epoch.
        self.scan_epoch += 1;
        self.rows_cache = Arc::default();
        self.legend_cache = Arc::default();
        self.seen.clear();
        self.vis.clear();
        self.stats_sig = None;
        self.ai.marks = Arc::default();
        self.ai_sync_scan();
        if !c.diff.removed.is_empty() {
            self.ai_removed(&c.diff.removed);
        }
        if c.diff.changed {
            self.snap.offer = true;
        }
        self.request_marks(cx);
        self.request_disk(cx);
        self.request_rows(cx);
        self.request_map(cx);
        self.refresh_stats(cx);
        self.save_snapshot();
        self.save_findings();
        self.touch(P_ALL, cx);
    }

    /// The finished tree shown now becomes the snapshot of its root.
    pub fn save_snapshot(&self) {
        let (Some(scan), Some(root)) = (&self.scan, &self.root_path) else { return };
        let p = scan.progress();
        if p.finished && !p.cancelled {
            crate::snapshot::save_tree(root, scan.tree().clone(), self.snap.taken, p.elapsed.as_millis() as u64);
        }
    }

    /// Keep the findings with the snapshot (on a thread; unchanged ones are not written).
    pub fn save_findings(&self) {
        if let Some(root) = &self.root_path {
            crate::snapshot::save_findings(root.clone(), Arc::new(self.ai.hub.state()), self.snap.offer);
        }
    }

    /// "Update the analysis" after the disk changed under the findings.
    pub fn reanalyze(&mut self, cx: &mut Context<Self>) {
        self.snap.offer = false;
        if self.ai.demo {
            self.ai_fill_demo(cx);
        } else {
            self.ai.hub.analyze();
            if self.ai.cu.snap.key == heft_ai::KeyState::Missing {
                self.chat_sheet(crate::ai_chat::Sheet::Settings, cx);
            }
        }
        self.save_findings();
        self.touch(P_AI | P_TOOLBAR, cx);
    }

    pub fn dismiss_offer(&mut self, cx: &mut Context<Self>) {
        self.snap.offer = false;
        self.save_findings();
        self.touch(P_AI | P_TOOLBAR, cx);
    }
}
