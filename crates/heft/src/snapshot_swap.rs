//! A root opened from its snapshot is rescanned in the background; when the
//! fresh tree is complete it replaces the snapshot. Expanded folders (also
//! those opened or closed under a filter), the selection and the map root are
//! carried over by path (node ids differ between trees), the scroll position
//! stays. The findings are checked against the change: paths gone are dropped,
//! a real change under them offers a new analysis. What could not be read is
//! neither gone nor changed, and a refresh that did not even reach its root
//! replaces nothing.

use crate::ai::{MarkSet, build_marks, marks_sig};
use crate::ai_host::find_path;
use crate::app::{Elev, HeftApp, P_AI, P_ALL, P_STATUS, P_TOOLBAR, Stats};
use crate::removal::drop_gone;
use crate::rows::{self, RowsOpts, RowsOut, SortCache};
use gpui_kit::*;
use heft_ai::AiState;
use heft_core::{NodeId, NodeKind, Tree, platform, same_name};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Instant, SystemTime};

/// A change smaller than this never counts (build folders and caches move by
/// tens of megabytes with every build; that is not worth a new analysis).
const BIG: u64 = 256 << 20;

fn unix(at: SystemTime) -> u64 {
    at.duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// What the refresh did to the paths the findings rely on.
#[derive(Default)]
struct Diff {
    removed: Vec<PathBuf>,
    changed: bool,
}

/// Everything the findings point at, each path once.
fn finding_paths(st: &AiState) -> HashSet<&PathBuf> {
    let mut paths: HashSet<&PathBuf> = st.suggestions.iter().filter(|s| !s.dismissed).flat_map(|s| &s.paths).collect();
    paths.extend(st.highlights.iter().map(|h| &h.path));
    paths.extend(st.summary.iter().filter_map(|l| l.path.as_ref()));
    paths.extend(st.tips.iter().filter_map(|t| t.path.as_ref()));
    paths
}

/// `path` is not in `tree`. Is it gone, or was a folder above it just not readable (without
/// administrator rights, or on a drive that went away)?
fn really_gone(tree: &Tree, path: &Path) -> bool {
    path.ancestors().skip(1).find_map(|a| find_path(tree, a)).is_some_and(|id| {
        // Pending: the denied folders are being read once more.
        let f = tree.get(id).flags;
        !f.error && !f.pending
    })
}

/// `less_read`: the new scan was refused more folders than the old one, so sizes can be smaller
/// without anything having changed.
fn compare(old: &Tree, new: &Tree, st: &AiState, less_read: bool) -> Diff {
    let mut d = Diff::default();
    for p in finding_paths(st) {
        let was = find_path(old, p);
        let Some(n) = find_path(new, p) else {
            if really_gone(new, p) {
                d.changed |= was.is_some();
                d.removed.push(p.clone());
            }
            continue;
        };
        // Not in the snapshot: nothing to compare with. Not readable now: nothing to say.
        let Some(o) = was.filter(|_| !new.get(n).flags.error) else { continue };
        let (a, b) = (old.get(o).allocated, new.get(n).allocated);
        let delta = a.abs_diff(b);
        if delta >= BIG && delta * 5 >= a && !(less_read && b < a) {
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
    d
}

/// The fresh tree made ready to be shown at once: old node ids turned into those of the same paths,
/// and everything the window draws from it.
struct Carried {
    expanded: HashSet<NodeId>,
    toggled: Arc<HashMap<NodeId, bool>>,
    selected: Option<NodeId>,
    map_root: Option<NodeId>,
    diff: Diff,
    marks: MarkSet,
    rows: Option<RowsOut>,
    cache: SortCache,
    stats: Stats,
}

/// How often the swap is prepared again when the person unfolds or selects something meanwhile.
const RETRIES: u8 = 3;

impl HeftApp {
    /// Part of the 100 ms timer: start the swap once the refresh is complete.
    pub fn snap_tick(&mut self, cx: &mut Context<Self>) {
        let Some(fresh) = &self.snap.refresh else { return };
        if self.snap.swapping || !fresh.is_finished() {
            return;
        }
        if fresh.progress().cancelled {
            return self.drop_refresh(cx);
        }
        let Some(scan) = &self.scan else { return };
        self.snap.swapping = true;
        let (old, new, remover) = (scan.tree().clone(), fresh.tree().clone(), fresh.remover());
        let less_read = fresh.progress().errors > scan.progress().errors;
        let removed = std::mem::take(&mut self.snap.removed);
        let view = (self.expanded.clone(), self.selected, self.map_root);
        let opts = RowsOpts { only: None, ..self.rows_opts() };
        let findings_only = self.settings.findings_only;
        let (st, epoch, t0) = (Arc::new(self.ai.hub.state()), self.scan_epoch, Instant::now());
        let (seen, job_opts, job_st) = (view.clone(), opts.clone(), st.clone());
        let task = cx.background_spawn(async move {
            crate::crash::guard(move || {
                // The drive was unplugged or the share went away: nothing here is worth the snapshot.
                if !heft_core::snapshot::reached(&new) {
                    return None;
                }
                // Deleted while the refresh ran, after it had listed them.
                for p in removed.iter().filter(|p| platform::gone(p)) {
                    drop_gone(&new, &remover, p);
                }
                let (expanded, selected, map_root) = view;
                let (o, mut n) = (old.read(), new.read());
                let mut memo: HashMap<NodeId, Option<NodeId>> = HashMap::new();
                let mut carry = |id: NodeId| *memo.entry(id).or_insert_with(|| find_path(&n, &o.path(id)));
                let expanded: HashSet<NodeId> = expanded.iter().filter_map(|&id| carry(id)).chain([n.root()]).collect();
                let toggled: Arc<HashMap<NodeId, bool>> = Arc::new(job_opts.toggled.iter().filter_map(|(&id, &open)| Some((carry(id)?, open))).collect());
                let selected = selected.and_then(&mut carry).or(Some(n.root()));
                let map_root = map_root.and_then(&mut carry);
                let diff = compare(&o, &n, &job_st, less_read);
                drop(o);
                let marks = MarkSet { complete: true, ..build_marks(&n, &job_st) };
                let opts = RowsOpts { only: findings_only.then(|| marks.keep.clone()), toggled: toggled.clone(), ..job_opts };
                let mut cache = SortCache::default();
                let rows = rows::build(&mut n, &opts, &expanded, selected, &mut cache, false, &|| false);
                let stats = crate::app::stats(&n);
                Some(Carried { expanded, toggled, selected, map_root, diff, marks, rows, cache, stats })
            })
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let done = task.await;
            let _ = this.update(cx, |this, cx| {
                this.snap.swapping = false;
                if this.scan_epoch != epoch || this.snap.refresh.is_none() {
                    return;
                }
                let now = RowsOpts { only: None, ..this.rows_opts() };
                let same_filter = (&opts.filter, findings_only) == (&now.filter, this.settings.findings_only);
                let same = Arc::ptr_eq(&seen.0, &this.expanded) && (seen.1, seen.2) == (this.selected, this.map_root) && same_filter && opts == now;
                match done {
                    // The next tick prepares it again, for what is unfolded and selected now.
                    Some(Some(_)) if !same && this.snap.retries < RETRIES => this.snap.retries += 1,
                    Some(Some(mut c)) => {
                        // Opened or closed under a filter that is gone by now.
                        if !same_filter {
                            c.toggled = Arc::default();
                        }
                        this.swap_in(c, &st, same, t0, cx)
                    }
                    Some(None) => {
                        eprintln!("[snapshot] the folder is not available, the snapshot stays");
                        this.snap.lost = true;
                        this.drop_refresh(cx);
                    }
                    // The job panicked: trying again would end the same.
                    None => this.drop_refresh(cx),
                }
            });
        })
        .detach();
    }

    /// The refresh came to nothing: the snapshot stays shown.
    fn drop_refresh(&mut self, cx: &mut Context<Self>) {
        crate::app::drop_in_background(self.snap.refresh.take());
        self.snap.removed.clear();
        self.touch(P_TOOLBAR | P_STATUS, cx);
    }

    /// `st`: the findings `c` was prepared for. `same`: nothing in the view changed since.
    fn swap_in(&mut self, c: Carried, st: &AiState, same: bool, t0: Instant, cx: &mut Context<Self>) {
        let Some(fresh) = self.snap.refresh.take() else { return };
        eprintln!(
            "[snapshot] refresh scan {:.1} s, carried over in {} ms, {} findings paths gone, offer: {}",
            fresh.progress().elapsed.as_secs_f64(),
            t0.elapsed().as_millis(),
            c.diff.removed.len(),
            c.diff.changed
        );
        self.progress = fresh.progress();
        self.snap.taken = unix(fresh.ended());
        crate::app::drop_in_background(self.scan.replace(fresh));
        self.snap.shown = None;
        self.snap.lost = false;
        self.root_missing = false;
        self.snap.no_anim = true;
        // Until the map is drawn again a click on it would hit something else.
        self.snap.map_stale = true;
        self.expanded = Arc::new(c.expanded);
        self.toggled = c.toggled;
        self.selected = c.selected;
        self.map_root = c.map_root;
        // Results of jobs on the old tree are dropped by the epoch.
        self.scan_epoch += 1;
        self.rows_cache = Arc::new(Mutex::new(c.cache));
        self.legend_cache = Arc::default();
        self.seen.clear();
        self.vis.clear();
        self.hover = None;
        match c.rows {
            Some(out) => {
                self.rows = Arc::new(out.rows);
                self.sel_ix = out.sel_ix;
                self.root_totals = out.root;
                self.rows_done = true;
            }
            None => self.sel_ix = None,
        }
        let p = &self.progress;
        self.stats_sig = Some((p.files, p.dirs, p.errors, p.finished));
        (self.top_files, self.exts) = c.stats;
        self.ai.marks = Arc::new(c.marks);
        self.deleting.clear();
        self.mark_deleting(cx);
        self.ai_sync_scan();
        if !c.diff.removed.is_empty() {
            self.ai_removed(&c.diff.removed);
        }
        if c.diff.changed {
            self.snap.offer = true;
        }
        if marks_sig(st) != marks_sig(&self.ai.st) || !c.diff.removed.is_empty() {
            self.request_marks(cx);
        }
        self.request_disk(cx);
        if !same {
            self.request_rows(cx);
        }
        self.request_map(cx);
        self.save_snapshot();
        self.save_findings();
        // Deleted while the swap was prepared.
        let late = std::mem::take(&mut self.snap.removed);
        if !late.is_empty() {
            self.drop_removed(late, cx);
        }
        // The access was given for the tree that is gone now: this one was read without it.
        if matches!(self.elev, Elev::Queued | Elev::Reading | Elev::Done) && self.progress.errors > 0 {
            self.read_denied(cx);
        }
        self.touch(P_ALL, cx);
    }

    /// The scan shown just ended (or a second attempt on its denied folders).
    pub fn scan_ended(&mut self, cx: &mut Context<Self>) {
        self.ai_scan_finished(cx);
        self.request_disk(cx);
        let late = std::mem::take(&mut self.snap.removed);
        if self.progress.cancelled {
            return;
        }
        let Some(scan) = &self.scan else { return };
        if self.snap.shown.is_none() {
            self.snap.taken = unix(scan.ended());
        }
        self.save_snapshot();
        if self.snap.refresh.is_some() {
            // The refresh answers the rest, for its own tree.
            self.snap.removed = late;
            return;
        }
        // Deleted here while the scan ran, or elsewhere since the findings were made.
        let (tree, st, epoch) = (scan.tree().clone(), self.ai.hub.state(), self.scan_epoch);
        let task = cx.background_spawn(async move {
            let late: Vec<PathBuf> = late.into_iter().filter(|p| platform::gone(p)).collect();
            let gone = if heft_core::snapshot::reached(&tree) {
                let t = tree.read();
                finding_paths(&st).into_iter().filter(|p| find_path(&t, p).is_none() && really_gone(&t, p)).cloned().collect()
            } else {
                Vec::new()
            };
            (late, gone)
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let (late, gone) = task.await;
            let _ = this.update(cx, |this, cx| {
                if this.scan_epoch != epoch {
                    return;
                }
                if !gone.is_empty() {
                    this.ai_removed(&gone);
                }
                if !late.is_empty() {
                    this.drop_removed(late, cx);
                }
            });
        })
        .detach();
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
            if self.ai.cu.snap.needs_key() {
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
