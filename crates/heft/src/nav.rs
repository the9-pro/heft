//! Expansion, sorting, selection and keyboard navigation of the tree table.

use crate::actions::*;
use crate::app::{HeftApp, P_ALL, P_HOVER, P_MAP, P_TABLE, P_TOOLBAR, Tab};
use crate::rows::{self, Row};
use crate::state::Mode;
use gpui_kit::*;
use heft_core::{NodeId, NodeKind, SortKey, Tree};
use std::collections::HashSet;
use std::sync::Arc;

impl HeftApp {
    /// Open or close a folder. Under a filter that is kept apart, so it does not change the full tree.
    pub fn toggle(&mut self, row: Row, cx: &mut Context<Self>) {
        if self.filtered() {
            // A second click may come before the rows are rebuilt: `row` is then out of date.
            let open = Arc::make_mut(&mut self.toggled).entry(row.id).or_insert(row.expanded);
            *open = !*open;
        } else {
            let set = Arc::make_mut(&mut self.expanded);
            if !set.remove(&row.id) {
                set.insert(row.id);
            }
        }
        // A selection inside the closed folder would stay out of sight, with the keys still acting on it.
        if row.expanded {
            let inside = self.selected.is_some_and(|sel| self.with_tree(|t| rows::ancestors(t, sel).contains(&row.id)).unwrap_or(false));
            if inside {
                self.selected = Some(row.id);
                self.touch(P_TABLE | P_HOVER, cx);
            }
        }
        self.request_rows(cx);
    }

    /// The search text or "Findings only" changed: folders opened under the old filter do not count.
    pub fn refilter(&mut self, cx: &mut Context<Self>) {
        self.toggled = Arc::default();
        self.request_rows(cx);
    }

    /// Empty the search box. Its text needs the window, which not every caller has.
    fn clear_search(&mut self, cx: &mut Context<Self>) {
        self.filter_text.clear();
        let input = self.filter.clone();
        cx.defer(move |cx| {
            for win in cx.windows() {
                let input = input.clone();
                let _ = win.update(cx, |_, window, cx| input.update(cx, |s, cx| s.set_value("", window, cx)));
            }
        });
    }

    /// The selected row, when the table shows it: Delete and Copy never act on a row out of sight.
    fn visible_selection(&self) -> Option<NodeId> {
        self.sel_ix.and_then(|ix| self.rows.get(ix)).map(|r| r.id).filter(|id| self.selected == Some(*id))
    }

    pub fn collapse_all(&mut self, cx: &mut Context<Self>) {
        self.expanded = Arc::new(self.rows.first().map(|r| r.id).into_iter().collect::<HashSet<_>>());
        self.request_rows(cx);
    }

    pub fn set_mode(&mut self, m: Mode, cx: &mut Context<Self>) {
        let old = std::mem::replace(&mut self.settings.mode, m);
        // The table was ordered by what the old mode measures: keep it so for the new one.
        if self.settings.sort == old.sort_key() && old != m {
            self.settings.sort = m.sort_key();
            self.request_rows(cx);
        }
        self.settings.save();
        self.request_map(cx);
        self.touch(P_TOOLBAR | P_TABLE | P_MAP, cx);
    }

    pub fn set_tab(&mut self, tab: Tab, cx: &mut Context<Self>) {
        self.tab = tab;
        self.request_map(cx);
        self.touch(P_ALL, cx);
    }

    pub fn sort_by(&mut self, key: SortKey, cx: &mut Context<Self>) {
        if self.settings.sort == key {
            self.settings.descending = !self.settings.descending;
        } else {
            self.settings.sort = key;
            self.settings.descending = key != SortKey::Name;
        }
        self.settings.save();
        self.request_rows(cx);
        self.touch(P_TABLE, cx);
    }

    /// Select the row at `ix` (a click, or the keyboard).
    pub fn select_row(&mut self, ix: usize, cx: &mut Context<Self>) {
        let Some(r) = self.rows.get(ix) else { return };
        self.selected = Some(r.id);
        self.sel_ix = Some(ix);
        self.touch(P_TABLE | P_HOVER, cx);
    }

    fn select_ix(&mut self, ix: usize, cx: &mut Context<Self>) {
        let ix = ix.min(self.rows.len().saturating_sub(1));
        self.select_row(ix, cx);
        self.scroll.scroll_to_item(ix, ScrollStrategy::Nearest);
    }

    /// Select a node anywhere in the tree: expand its ancestors and scroll to it. A filter that
    /// hides it is taken off; while files are hidden the folder of a file stands for it.
    pub fn reveal_in_tree(&mut self, id: NodeId, cx: &mut Context<Self>) {
        let (files, filter) = (self.settings.show_files, self.filter_text.clone());
        let locate = move |t: &Tree| {
            if id.0 as usize >= t.len() {
                return None;
            }
            let n = t.get(id);
            let id = if files || n.kind == NodeKind::Dir { id } else { n.parent? };
            Some((id, rows::ancestors(t, id), rows::contains_ci(t.get(id).name, &filter)))
        };
        if let Some(found) = self.with_tree(locate.clone()) {
            return self.revealed(found, cx);
        }
        // The scan holds the tree: go on when it lets go.
        let epoch = self.scan_epoch;
        let Some(task) = self.read_tree(cx, locate) else { return };
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            let found = task.await;
            let _ = this.update(cx, |this, cx| {
                if this.scan_epoch == epoch {
                    this.revealed(found, cx);
                }
            });
        })
        .detach();
    }

    /// `found`: the node, its ancestors, and whether its name matches the search.
    fn revealed(&mut self, found: Option<(NodeId, Vec<NodeId>, bool)>, cx: &mut Context<Self>) {
        let Some((id, anc, named)) = found else { return };
        if self.settings.findings_only && !self.ai.marks.keep.contains(&id) {
            self.settings.findings_only = false;
            self.toggled = Arc::default();
            self.touch(P_TOOLBAR, cx);
        }
        if !named {
            self.clear_search(cx);
            self.toggled = Arc::default();
        }
        if self.filtered() {
            Arc::make_mut(&mut self.toggled).retain(|t, _| !anc.contains(t));
        } else {
            Arc::make_mut(&mut self.expanded).extend(anc);
        }
        self.selected = Some(id);
        self.scroll_to_sel = Some(ScrollStrategy::Center);
        if self.tab != Tab::Tree {
            self.set_tab(Tab::Tree, cx);
        }
        self.request_rows(cx);
        self.touch(P_HOVER, cx);
    }

    fn move_by(&mut self, delta: isize, cx: &mut Context<Self>) {
        let cur = self.sel_ix.unwrap_or(0) as isize;
        self.select_ix((cur + delta).max(0) as usize, cx);
    }

    fn on_left(&mut self, cx: &mut Context<Self>) {
        let Some(ix) = self.sel_ix else { return };
        let Some(row) = self.rows.get(ix).copied() else { return };
        if row.expanded {
            self.toggle(row, cx);
        } else if let Some(parent) = self.rows[..ix].iter().rposition(|r| r.depth < row.depth) {
            self.select_ix(parent, cx);
        }
    }

    fn on_right(&mut self, cx: &mut Context<Self>) {
        let Some(ix) = self.sel_ix else { return };
        let Some(row) = self.rows.get(ix).copied() else { return };
        if row.expandable && !row.expanded {
            self.toggle(row, cx);
        } else if row.expanded {
            self.select_ix(ix + 1, cx);
        }
    }

    fn page(&self) -> isize {
        (self.vis_range.len() as isize - 1).max(1)
    }

    fn activate(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(row) = self.sel_ix.and_then(|ix| self.rows.get(ix).copied()) else { return };
        if row.expandable {
            self.toggle(row, cx);
        } else if self.vis.iter().any(|d| d.row.id == row.id && !d.is_dir) {
            self.open_node(row.id, window, cx);
        }
    }

    pub fn register_actions<E: InteractiveElement>(&self, el: E, cx: &mut Context<Self>) -> E {
        el.on_action(cx.listener(|this, _: &SelectUp, _, cx| this.move_by(-1, cx)))
            .on_action(cx.listener(|this, _: &SelectDown, _, cx| this.move_by(1, cx)))
            .on_action(cx.listener(|this, _: &SelectPageUp, _, cx| this.move_by(-this.page(), cx)))
            .on_action(cx.listener(|this, _: &SelectPageDown, _, cx| this.move_by(this.page(), cx)))
            .on_action(cx.listener(|this, _: &SelectHome, _, cx| this.select_ix(0, cx)))
            .on_action(cx.listener(|this, _: &SelectEnd, _, cx| this.select_ix(usize::MAX, cx)))
            .on_action(cx.listener(|this, _: &SelectLeft, _, cx| this.on_left(cx)))
            .on_action(cx.listener(|this, _: &SelectRight, _, cx| this.on_right(cx)))
            .on_action(cx.listener(|this, _: &Activate, window, cx| this.activate(window, cx)))
            .on_action(cx.listener(|this, _: &TrashSelected, window, cx| {
                if let Some(id) = this.visible_selection() {
                    this.confirm_remove(id, false, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &CopyPath, _, cx| {
                if let Some(id) = this.visible_selection() {
                    this.copy_path(id, cx);
                }
            }))
    }
}
