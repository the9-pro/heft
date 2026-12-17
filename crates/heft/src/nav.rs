//! Expansion, sorting, selection and keyboard navigation of the tree table.

use crate::actions::*;
use crate::app::{HeftApp, P_ALL, P_HOVER, P_MAP, P_TABLE, P_TOOLBAR, Tab};
use crate::rows;
use crate::state::Mode;
use gpui_kit::*;
use heft_core::{NodeId, SortKey};
use std::collections::HashSet;
use std::sync::Arc;

impl HeftApp {
    pub fn toggle(&mut self, id: NodeId, cx: &mut Context<Self>) {
        let e = Arc::make_mut(&mut self.expanded);
        if !e.remove(&id) {
            e.insert(id);
        }
        self.request_rows(cx);
    }

    pub fn collapse_all(&mut self, cx: &mut Context<Self>) {
        self.expanded = Arc::new(self.rows.first().map(|r| r.id).into_iter().collect::<HashSet<_>>());
        self.request_rows(cx);
    }

    pub fn set_mode(&mut self, m: Mode, cx: &mut Context<Self>) {
        self.settings.mode = m;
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

    /// Select a node anywhere in the tree: expand its ancestors and scroll to it.
    pub fn reveal_in_tree(&mut self, id: NodeId, cx: &mut Context<Self>) {
        let Some(anc) = self.with_tree(|t| rows::ancestors(t, id)) else { return };
        Arc::make_mut(&mut self.expanded).extend(anc);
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
        if row.expanded && self.filter_text.is_empty() {
            self.toggle(row.id, cx);
        } else if let Some(parent) = self.rows[..ix].iter().rposition(|r| r.depth < row.depth) {
            self.select_ix(parent, cx);
        }
    }

    fn on_right(&mut self, cx: &mut Context<Self>) {
        let Some(ix) = self.sel_ix else { return };
        let Some(row) = self.rows.get(ix).copied() else { return };
        if row.expandable && !row.expanded && self.filter_text.is_empty() {
            self.toggle(row.id, cx);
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
            self.toggle(row.id, cx);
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
                if let Some(id) = this.selected {
                    this.confirm_remove(id, false, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &CopyPath, _, cx| {
                if let Some(id) = this.selected {
                    this.copy_path(id, cx);
                }
            }))
    }
}
