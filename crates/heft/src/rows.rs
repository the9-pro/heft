//! Flattening the tree into the visible rows. Runs on a background thread;
//! the sorted child order of every expanded directory is cached, so a rebuild
//! after a scan update re-sorts only the directories whose totals changed.

use parking_lot::RwLockReadGuard;
use gpui_kit::SharedString;
use heft_core::{NodeId, NodeInfo, NodeKind, SortKey, Tree};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Row {
    pub id: NodeId,
    pub depth: u16,
    pub expandable: bool,
    pub expanded: bool,
}

#[derive(Clone, PartialEq)]
pub struct RowsOpts {
    pub sort: SortKey,
    pub descending: bool,
    pub show_files: bool,
    /// Lowercase name filter; empty means none.
    pub filter: String,
    /// "Findings only": these nodes (marked ones and their ancestors), the name filter aside.
    pub only: Option<Arc<HashSet<NodeId>>>,
}

/// Everything a table row shows, copied out of the tree so that painting never needs the lock.
#[derive(Clone, PartialEq)]
pub struct RowData {
    pub row: Row,
    pub name: SharedString,
    pub is_dir: bool,
    pub error: bool,
    pub pending: bool,
    pub size: u64,
    pub allocated: u64,
    pub files: u64,
    pub dirs: u64,
    pub mtime: i64,
    /// Totals of the parent (the node's own for the root).
    pub parent_size: u64,
    pub parent_allocated: u64,
    pub parent_files: u64,
}

impl RowData {
    pub fn new(tree: &Tree, row: Row) -> Option<RowData> {
        if row.id.0 as usize >= tree.len() || tree.is_removed(row.id) {
            return None;
        }
        let n = tree.get(row.id);
        let p = n.parent.map(|p| tree.get(p));
        Some(RowData {
            row,
            name: SharedString::from(n.name.to_string()),
            is_dir: n.kind == NodeKind::Dir,
            error: n.flags.error,
            pending: n.flags.pending,
            size: n.size,
            allocated: n.allocated,
            files: n.files,
            dirs: n.dirs,
            mtime: n.mtime,
            parent_size: p.map_or(n.size, |p| p.size),
            parent_allocated: p.map_or(n.allocated, |p| p.allocated),
            parent_files: p.map_or(n.files, |p| p.files),
        })
    }

    /// Shown while the tree is locked and the row was never seen before.
    pub fn placeholder(row: Row) -> RowData {
        RowData {
            row,
            name: SharedString::from("…"),
            is_dir: row.expandable,
            error: false,
            pending: false,
            size: 0,
            allocated: 0,
            files: 0,
            dirs: 0,
            mtime: 0,
            parent_size: 0,
            parent_allocated: 0,
            parent_files: 0,
        }
    }
}

type Kids = Arc<Vec<(NodeId, bool)>>;

struct CachedKids {
    /// Totals of the directory when its children were sorted: any change below it changes them.
    sig: (u64, u64, u64, u64, u32),
    kids: Kids,
}

/// Sorted children per expanded directory. Lives across rebuilds.
#[derive(Default)]
pub struct SortCache {
    key: Option<(SortKey, bool, bool)>,
    dirs: HashMap<NodeId, CachedKids>,
}

pub struct RowsOut {
    pub rows: Vec<Row>,
    /// Row of the selection, or of its nearest visible ancestor.
    pub sel_ix: Option<usize>,
    pub root_size: u64,
}

fn expandable(n: &NodeInfo, show_files: bool) -> bool {
    n.child_count > 0 && (show_files || n.dirs > 0)
}

fn sort_children(tree: &Tree, id: NodeId, o: &RowsOpts, keep: impl Fn(NodeId) -> bool) -> Vec<(NodeId, bool)> {
    let mut v: Vec<(u64, NodeId, bool)> = tree
        .children_iter(id)
        .filter_map(|c| {
            let n = tree.get(c);
            if (!o.show_files && n.kind != NodeKind::Dir) || !keep(c) {
                return None;
            }
            let key = match o.sort {
                SortKey::Name => 0,
                SortKey::Size => n.size,
                SortKey::Allocated => n.allocated,
                SortKey::Files => n.files,
                SortKey::Dirs => n.dirs,
                SortKey::Modified => n.mtime.max(0) as u64,
            };
            Some((key, c, expandable(&n, o.show_files)))
        })
        .collect();
    if o.sort == SortKey::Name {
        v.sort_by(|a, b| heft_core::cmp_names(tree.get(a.1).name, tree.get(b.1).name));
        if o.descending {
            v.reverse();
        }
    } else if o.descending {
        v.sort_by(|a, b| b.0.cmp(&a.0));
    } else {
        v.sort_by(|a, b| a.0.cmp(&b.0));
    }
    v.into_iter().map(|x| (x.1, x.2)).collect()
}

struct Walk<'a> {
    tree: &'a Tree,
    o: &'a RowsOpts,
    expanded: &'a HashSet<NodeId>,
    cache: &'a mut SortCache,
    /// The cached order may be reused (not while a scan changes modification times under us).
    reuse: bool,
    cancelled: &'a dyn Fn() -> bool,
    out: Vec<Row>,
}

impl Walk<'_> {
    fn kids(&mut self, id: NodeId) -> Kids {
        let n = self.tree.get(id);
        let sig = (n.size, n.allocated, n.files, n.dirs, n.child_count);
        if self.reuse {
            if let Some(c) = self.cache.dirs.get(&id) {
                if c.sig == sig {
                    return c.kids.clone();
                }
            }
        }
        let kids: Kids = Arc::new(sort_children(self.tree, id, self.o, |_| true));
        self.cache.dirs.insert(id, CachedKids { sig, kids: kids.clone() });
        kids
    }

    /// Emit the children of an expanded directory.
    fn children(&mut self, id: NodeId, depth: u16) -> bool {
        if (self.cancelled)() {
            return false;
        }
        let kids = self.kids(id);
        for &(c, can_expand) in kids.iter() {
            let open = can_expand && self.expanded.contains(&c);
            self.out.push(Row { id: c, depth, expandable: can_expand, expanded: open });
            if open && !self.children(c, depth + 1) {
                return false;
            }
        }
        true
    }
}

/// Case-insensitive substring test; `needle` is already lowercase.
fn contains_ci(name: &str, needle: &str) -> bool {
    if name.is_ascii() && needle.is_ascii() {
        let (h, n) = (name.as_bytes(), needle.as_bytes());
        n.is_empty() || h.windows(n.len()).any(|w| w.eq_ignore_ascii_case(n))
    } else {
        name.to_lowercase().contains(needle)
    }
}

/// One linear pass over the arena: mark every matching node and its
/// ancestors. The pass takes a while on millions of nodes, so every few
/// thousand it lets a waiting scanner write (a queued writer would otherwise
/// also turn away every other reader, the UI included) and gives up when a
/// newer request exists. Nodes added meanwhile are picked up by the next build.
fn mark_matches(guard: &mut RwLockReadGuard<'_, Tree>, o: &RowsOpts, cancelled: &dyn Fn() -> bool) -> Option<Vec<bool>> {
    let len = guard.len();
    let mut keep = vec![false; len];
    keep[0] = true;
    for i in 1..len as u32 {
        if i % (1 << 14) == 0 {
            if cancelled() {
                return None;
            }
            RwLockReadGuard::bump(guard);
        }
        let tree: &Tree = guard;
        let id = NodeId(i);
        if keep[i as usize] || tree.is_removed(id) {
            continue;
        }
        let n = tree.get(id);
        if (!o.show_files && n.kind != NodeKind::Dir) || !contains_ci(n.name, &o.filter) {
            continue;
        }
        keep[i as usize] = true;
        let mut cur = n.parent;
        while let Some(p) = cur {
            if keep[p.0 as usize] {
                break;
            }
            keep[p.0 as usize] = true;
            cur = tree.get(p).parent;
        }
    }
    Some(keep)
}

/// With a filter every branch holding a match is shown expanded.
fn walk_filtered(tree: &Tree, id: NodeId, depth: u16, o: &RowsOpts, keep: &[bool], out: &mut Vec<Row>) {
    let kids = sort_children(tree, id, o, |c| keep.get(c.0 as usize).copied().unwrap_or(false));
    out.push(Row { id, depth, expandable: expandable(&tree.get(id), o.show_files), expanded: !kids.is_empty() });
    for (c, _) in kids {
        walk_filtered(tree, c, depth + 1, o, keep, out);
    }
}

/// Ancestors of `id` up to the root (excluding `id`).
pub fn ancestors(tree: &Tree, id: NodeId) -> Vec<NodeId> {
    let mut v = Vec::new();
    if id.0 as usize >= tree.len() {
        return v;
    }
    let mut cur = tree.get(id).parent;
    while let Some(p) = cur {
        v.push(p);
        cur = tree.get(p).parent;
    }
    v
}

/// Flatten the visible part of the tree. `None` when cancelled.
pub fn build(
    guard: &mut RwLockReadGuard<'_, Tree>,
    o: &RowsOpts,
    expanded: &HashSet<NodeId>,
    selected: Option<NodeId>,
    cache: &mut SortCache,
    scanning: bool,
    cancelled: &dyn Fn() -> bool,
) -> Option<RowsOut> {
    let root = guard.root();
    let key = (o.sort, o.descending, o.show_files);
    if cache.key != Some(key) {
        cache.dirs.clear();
        cache.key = Some(key);
    }
    let rows = if let Some(only) = &o.only {
        let tree: &Tree = guard;
        let mut keep = vec![false; tree.len()];
        keep[0] = true;
        let len = keep.len();
        for id in only.iter().filter(|id| (id.0 as usize) < len && !tree.is_removed(**id)) {
            keep[id.0 as usize] = true;
        }
        let mut out = Vec::new();
        walk_filtered(tree, root, 0, o, &keep, &mut out);
        out
    } else if o.filter.is_empty() {
        let tree: &Tree = guard;
        let n = tree.get(root);
        let can = expandable(&n, o.show_files);
        let open = can && expanded.contains(&root);
        let reuse = !(scanning && o.sort == SortKey::Modified);
        let mut w = Walk { tree, o, expanded, cache, reuse, cancelled, out: Vec::new() };
        w.out.push(Row { id: root, depth: 0, expandable: can, expanded: open });
        if open && !w.children(root, 1) {
            return None;
        }
        let rows = w.out;
        if cache.dirs.len() > expanded.len() + 64 {
            cache.dirs.retain(|id, _| expanded.contains(id));
        }
        rows
    } else {
        let keep = mark_matches(guard, o, cancelled)?;
        let mut out = Vec::new();
        walk_filtered(guard, root, 0, o, &keep, &mut out);
        out
    };
    let tree: &Tree = guard;
    let sel_ix = selected.and_then(|sel| {
        let anc = ancestors(tree, sel);
        let mut best: Option<(usize, u16)> = None;
        for (ix, r) in rows.iter().enumerate() {
            if r.id == sel {
                return Some(ix);
            }
            if r.expandable && best.is_none_or(|b| r.depth > b.1) && anc.contains(&r.id) {
                best = Some((ix, r.depth));
            }
        }
        best.map(|b| b.0)
    });
    Some(RowsOut { rows, sel_ix, root_size: tree.get(root).size })
}
