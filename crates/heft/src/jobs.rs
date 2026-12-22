//! Background jobs: flattening the visible rows and laying out the treemap.
//! Each request is stamped; only the latest result is swapped in.

use crate::app::{HeftApp, P_HOVER, P_MAP, P_TABLE, Tab};
use crate::rows::{self, RowData, RowsOpts, RowsOut};
use crate::tm_layout::{self, TmLayout};
use crate::tm_anim::{self, TmAnim};
use crate::tm_raster;
use gpui_kit::*;
use heft_core::{NodeId, NodeKind};
use std::collections::HashSet;
use std::ops::Range;
use std::sync::Arc;
use std::sync::atomic::Ordering;
use std::time::Instant;

impl HeftApp {
    pub(crate) fn rows_opts(&self) -> RowsOpts {
        RowsOpts {
            sort: self.settings.sort,
            descending: self.settings.descending,
            show_files: self.settings.show_files,
            filter: self.filter_text.clone(),
            only: self.only_findings(),
            toggled: self.toggled.clone(),
        }
    }

    /// The nodes "Findings only" shows. During a rescan, and until the findings are looked up in
    /// the new tree, there are none yet: the whole tree is shown meanwhile. An empty set: nothing is
    /// flagged, or nothing flagged is left in the tree.
    fn only_findings(&self) -> Option<Arc<HashSet<NodeId>>> {
        let st = &self.ai.st;
        let nothing = || st.highlights.is_empty() && st.suggestions.iter().all(|s| s.dismissed);
        let none = || self.progress.finished && (self.ai.marks.complete || nothing());
        let keep = &self.ai.marks.keep;
        (self.settings.findings_only && (!keep.is_empty() || none())).then(|| keep.clone())
    }

    /// The table shows what a search or "Findings only" picked, not the tree as it is expanded.
    pub fn filtered(&self) -> bool {
        !self.filter_text.is_empty() || self.only_findings().is_some()
    }

    /// Rebuild the visible rows in the background; an older build still running gives up.
    pub fn request_rows(&mut self, cx: &mut Context<Self>) {
        let Some(scan) = &self.scan else { return };
        self.rows_seq += 1;
        let seq = self.rows_seq;
        self.rows_latest.store(seq, Ordering::Relaxed);
        self.rows_at = Instant::now();
        let tree = scan.tree().clone();
        let scanning = !scan.is_finished();
        let latest = self.rows_latest.clone();
        let cache = self.rows_cache.clone();
        let expanded = self.expanded.clone();
        let opts = self.rows_opts();
        let selected = self.selected;
        let epoch = self.scan_epoch;
        let task = cx.background_spawn(async move {
            let stale = || latest.load(Ordering::Relaxed) != seq;
            let mut cache = cache.lock().unwrap_or_else(|e| e.into_inner());
            if stale() {
                return None;
            }
            let mut tree = tree.read();
            let t0 = Instant::now();
            // A panic leaves the rows as they were; the next request builds again.
            let out = crate::crash::guard(|| rows::build(&mut tree, &opts, &expanded, selected, &mut cache, scanning, &stale)).flatten();
            crate::perf::rows(t0.elapsed());
            out
        });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            if let Some(out) = task.await {
                let _ = this.update(cx, |this, cx| this.rows_arrived(seq, epoch, selected, !scanning, out, cx));
            }
        })
        .detach();
    }

    /// `built_for`: the selection the job looked up `out.sel_ix` for. `done`: the scan was over.
    fn rows_arrived(&mut self, seq: u64, epoch: u64, built_for: Option<NodeId>, done: bool, mut out: RowsOut, cx: &mut Context<Self>) {
        let _slow = crate::perf::Slow::new("rows_arrived");
        if epoch != self.scan_epoch || seq != self.rows_seq {
            return;
        }
        if built_for != self.selected {
            // The selection moved while the job ran (a click does not start a
            // rebuild): its index is for the old one. Keep ours when it still
            // points at the selected row, else build again.
            if self.sel_ix.is_some_and(|ix| out.rows.get(ix).map(|r| r.id) == self.selected) {
                out.sel_ix = self.sel_ix;
            } else {
                self.request_rows(cx);
            }
        }
        if std::mem::take(&mut self.snap.log_shown) {
            eprintln!("[snapshot] tree shown {} ms after start", crate::snapshot::since_start().as_millis());
        }
        let range = self.vis_range.clone();
        let mut dirty = out.rows.len() != self.rows.len() || out.rows.get(range.clone()) != self.rows.get(range.clone());
        dirty |= out.sel_ix != self.sel_ix || done != self.rows_done;
        self.rows_done = done;
        self.rows = Arc::new(out.rows);
        self.sel_ix = out.sel_ix;
        self.root_totals = out.root;
        if let Some(ix) = self.sel_ix {
            if let Some(strategy) = self.scroll_to_sel.take() {
                self.scroll.scroll_to_item(ix, strategy);
                dirty = true;
            }
        }
        if !dirty {
            // Same rows in the same order: repaint only when a visible number changed.
            let rows = self.rows.clone();
            let fresh = self.try_tree(|t| {
                let slice = rows.get(range).unwrap_or(&[]);
                slice.len() != self.vis.len() || slice.iter().zip(&self.vis).any(|(r, old)| RowData::new(t, *r).as_ref() != Some(old))
            });
            dirty = fresh.unwrap_or(true);
        }
        if dirty {
            self.touch(P_TABLE, cx);
        }
    }

    /// Display data of the rows in `range`. Never blocks: when the tree is
    /// locked the rows painted last are reused and the table refreshes later.
    pub fn row_data(&mut self, range: Range<usize>) -> Vec<RowData> {
        let rows = self.rows.clone();
        let slice = &rows[range.start.min(rows.len())..range.end.min(rows.len())];
        let fresh = self
            .try_tree(|t| slice.iter().map(|r| RowData::new(t, *r).unwrap_or_else(|| RowData::placeholder(*r))).collect::<Vec<_>>());
        let data = match fresh {
            Some(data) => {
                // Node ids are stable within a scan, so this stays valid until the next one.
                if self.seen.len() > 20_000 {
                    self.seen.clear();
                }
                for d in &data {
                    self.seen.insert(d.row.id, d.clone());
                }
                data
            }
            None => {
                self.need_fill = true;
                slice
                    .iter()
                    .map(|r| match self.seen.get(&r.id) {
                        Some(d) => RowData { row: *r, ..d.clone() },
                        None => RowData::placeholder(*r),
                    })
                    .collect()
            }
        };
        self.vis = data.clone();
        self.vis_range = range;
        data
    }

    /// Lay the treemap out again in the background. One job at a time: a
    /// request made while one runs starts when it returns, and every finished
    /// layout is shown, so the map follows a splitter or window drag instead
    /// of waiting for the pointer to stop.
    pub fn request_map(&mut self, cx: &mut Context<Self>) {
        let Some(scan) = &self.scan else { return };
        let Some(b) = self.tm_bounds else { return };
        if !self.settings.treemap || self.tab != Tab::Tree {
            return;
        }
        let (w, h) = (f32::from(b.size.width).floor(), f32::from(b.size.height).floor());
        if w < 8. || h < 8. {
            return;
        }
        if self.tm_busy {
            self.tm_again = true;
            return;
        }
        self.tm_busy = true;
        self.tm_at = Instant::now();
        let tree = scan.tree().clone();
        let finished = scan.is_finished();
        let (root, mode, unit, epoch) = (self.map_root, self.settings.mode, self.settings.unit, self.scan_epoch);
        let (scale, pal, legends) = (self.scale, crate::theme::pal(cx), self.legend_cache.clone());
        // After a snapshot was replaced the shown map's ids are of the old tree: no transition.
        let old = if std::mem::take(&mut self.snap.no_anim) { None } else { self.tm.clone() };
        let order = self.tm_order.clone();
        let (marks, spotlight) = (self.ai.marks.clone(), self.settings.spotlight);
        let task = cx.background_spawn(async move { crate::crash::guard(move || {
            let mut order = order.lock().unwrap_or_else(|e| e.into_inner());
            let tree = tree.read();
            let t0 = Instant::now();
            let root = map_root_of(&tree, root);
            // Exact legend totals need a walk of the subtree, which never
            // delays the map: they come from the cache, or the legend is
            // approximate until `request_legend` has walked.
            let key = (root, tree.generation());
            let cached = legends.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|c| c.0 == key).map(|c| c.1);
            let exact = cached.filter(|_| finished).map(|all| {
                all[match mode {
                    crate::state::Mode::Size => 0,
                    crate::state::Mode::Allocated => 1,
                    crate::state::Mode::Files => 2,
                }]
            });
            // Blocks keep their places while the scan runs; a new root or
            // mode, or the end of the scan, sorts by size again.
            let key = Some((epoch, root, mode));
            if finished || order.key != key {
                order.dirs.clear();
                order.key = key;
            }
            let stable = (!finished).then_some(&mut *order);
            let mut layout = tm_layout::build(&tree, root, w, h, mode, unit, exact, !finished, stable);
            drop(tree);
            drop(order);
            layout.ai = tm_raster::mark_rects(&layout, &marks);
            layout.ai_marks = Some(marks);
            layout.image = tm_raster::raster(&layout, scale, &pal, spotlight);
            let plan = old.as_ref().and_then(|old| tm_anim::plan(old, &layout));
            crate::perf::treemap(t0.elapsed());
            (layout, plan, finished && exact.is_none())
        }) });
        let shown = self.tm.as_ref().map(Arc::as_ptr);
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            // `None`: the job panicked; the shown map stays and the next request draws again.
            let done = task.await;
            let _ = this.update(cx, |this, cx| {
                this.tm_busy = false;
                if let Some((layout, plan, need_legend)) = done.filter(|_| epoch == this.scan_epoch) {
                    // The plan is from the map shown when the job started.
                    let same = shown.is_some() && this.tm.as_ref().map(Arc::as_ptr) == shown;
                    this.set_tm(Some(Arc::new(layout)), plan.filter(|_| same), cx);
                    if need_legend {
                        this.request_legend(cx);
                    }
                }
                if std::mem::take(&mut this.tm_again) {
                    this.request_map(cx);
                }
            });
        })
        .detach();
    }

    /// Walk the map root's subtree for the exact legend totals (about half a
    /// second on a whole disk), keep them per (root, tree generation) and
    /// have the map drawn again with them.
    fn request_legend(&mut self, cx: &mut Context<Self>) {
        let Some(scan) = &self.scan else { return };
        if self.legend_busy || !scan.is_finished() {
            return;
        }
        self.legend_busy = true;
        let tree = scan.tree().clone();
        let (root, epoch, legends) = (self.map_root, self.scan_epoch, self.legend_cache.clone());
        let task = cx.background_spawn(async move { crate::crash::guard(move || {
            let tree = tree.read();
            let root = map_root_of(&tree, root);
            let key = (root, tree.generation());
            if legends.lock().unwrap_or_else(|e| e.into_inner()).iter().any(|c| c.0 == key) {
                return;
            }
            let totals = tm_layout::legend_exact(&tree, root);
            drop(tree);
            let mut cache = legends.lock().unwrap_or_else(|e| e.into_inner());
            if cache.len() >= 8 {
                cache.remove(0);
            }
            cache.push((key, totals));
        }) });
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            // A panicked walk does not ask for the map again (it would ask for the walk again).
            let ok = task.await.is_some();
            let _ = this.update(cx, |this, cx| {
                this.legend_busy = false;
                if ok && epoch == this.scan_epoch {
                    this.request_map(cx);
                }
            });
        })
        .detach();
    }

    /// Swap the map layout in. With a `plan` the previous map stays alive
    /// as the start of the transition; else its image's texture is released.
    pub fn set_tm(&mut self, layout: Option<Arc<TmLayout>>, plan: Option<tm_anim::Plan>, cx: &mut Context<Self>) {
        let _slow = crate::perf::Slow::new("set_tm");
        let prev = std::mem::replace(&mut self.tm, layout);
        // A transition still running is cut short: its start is not painted any more.
        if let Some(img) = self.tm_anim.take().and_then(|a| a.old.image.clone()) {
            release_image(img, cx);
        }
        // What the pointer rests on may be another block of the new map.
        let same_size = self.tm.as_ref().zip(prev.as_ref()).is_some_and(|(a, b)| (a.w, a.h) == (b.w, b.h));
        match (prev, plan) {
            (Some(old), Some(plan)) if self.tm.is_some() => self.tm_anim = Some(TmAnim { old, plan, start: Instant::now() }),
            (Some(old), _) => {
                if let Some(img) = old.image.clone() {
                    release_image(img, cx);
                }
            }
            _ => {}
        }
        self.snap.map_stale = false;
        let at = self.hover.take().filter(|_| same_size).map(|h| h.1);
        self.hover_at(at, cx);
        self.touch(P_MAP | P_HOVER, cx);
    }

    /// Called from the map's paint with its current bounds.
    pub fn map_bounds(&mut self, b: Bounds<Pixels>, cx: &mut Context<Self>) {
        let old = self.tm_bounds.replace(b);
        let size = |b: Bounds<Pixels>| (f32::from(b.size.width).floor(), f32::from(b.size.height).floor());
        if old.map(size) != Some(size(b)) {
            self.request_map(cx);
        }
    }

    /// Zoom the map into a directory (`None`: the scan root).
    pub fn set_map_root(&mut self, id: Option<NodeId>, cx: &mut Context<Self>) {
        if self.snap.map_stale {
            return;
        }
        self.map_root = id;
        self.hover = None;
        self.request_map(cx);
        self.touch(P_HOVER, cx);
    }
}

/// Free the texture of a map image that is not painted any more. Deferred: while the window draws or
/// handles an event it is not in the app's list, and `drop_image` would silently do nothing.
pub fn release_image(img: Arc<RenderImage>, cx: &mut App) {
    cx.defer(move |cx| cx.drop_image(img, None));
}

/// The directory the map shows: the requested one while it exists, else the scan root.
fn map_root_of(tree: &heft_core::Tree, root: Option<NodeId>) -> NodeId {
    let ok = |r: &NodeId| (r.0 as usize) < tree.len() && !tree.is_removed(*r) && tree.get(*r).kind == NodeKind::Dir;
    root.filter(ok).unwrap_or(tree.root())
}
