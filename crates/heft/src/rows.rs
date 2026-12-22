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
    /// Name filter (see `heft_core::fold_name`); empty means none.
    pub filter: String,
    /// "Findings only": these nodes (marked ones and their ancestors); the name filter picks among them.
    pub only: Option<Arc<HashSet<NodeId>>>,
    /// With a filter: folders the person opened (true) or closed (see `walk_filtered`).
    pub toggled: Arc<HashMap<NodeId, bool>>,
}

/// What the modes measure (`Mode::pick`).
#[derive(Copy, Clone, Default, PartialEq)]
pub struct Totals {
    pub size: u64,
    pub allocated: u64,
    pub files: u64,
}

/// Everything a table row shows, copied out of the tree so that painting never needs the lock.
#[derive(Clone, PartialEq)]
pub struct RowData {
    pub row: Row,
    pub name: SharedString,
    pub is_dir: bool,
    pub error: bool,
    pub pending: bool,
    /// A file with several names (hard links): its size is shown at one of them.
    pub shared: bool,
    pub size: u64,
    pub allocated: u64,
    pub files: u64,
    pub dirs: u64,
    pub mtime: i64,
    /// Totals of the parent (the node's own for the root).
    pub parent: Totals,
}

impl RowData {
    pub fn new(tree: &Tree, row: Row) -> Option<RowData> {
        if row.id.0 as usize >= tree.len() || tree.is_removed(row.id) {
            return None;
        }
        let n = tree.get(row.id);
        let p = n.parent.map_or(n, |p| tree.get(p));
        Some(RowData {
            row,
            name: crate::i18n::shown(n.name).into_owned().into(),
            is_dir: n.kind == NodeKind::Dir,
            error: n.flags.error,
            pending: n.flags.pending,
            shared: n.flags.shared && n.kind == NodeKind::File,
            size: n.size,
            allocated: n.allocated,
            files: n.files,
            dirs: n.dirs,
            mtime: n.mtime,
            parent: Totals { size: p.size, allocated: p.allocated, files: p.files },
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
            shared: false,
            size: 0,
            allocated: 0,
            files: 0,
            dirs: 0,
            mtime: 0,
            parent: Totals::default(),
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
    /// Generation of the finished tree the order was made for.
    settled: Option<u64>,
    dirs: HashMap<NodeId, CachedKids>,
}

pub struct RowsOut {
    pub rows: Vec<Row>,
    /// Row of the selection, or of its nearest visible ancestor.
    pub sel_ix: Option<usize>,
    pub root: Totals,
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

/// Flatten depth first with a stack of our own: a chain of folders thousands of levels deep would
/// overflow a thread's. `open` gives the children listed below a folder, `None` when it is closed.
/// `None` when cancelled.
fn walk(root: NodeId, can: bool, cancelled: &dyn Fn() -> bool, mut open: impl FnMut(NodeId, bool) -> Option<Kids>) -> Option<Vec<Row>> {
    let kids = open(root, can);
    let mut out = vec![Row { id: root, depth: 0, expandable: can, expanded: kids.is_some() }];
    let mut stack: Vec<(Kids, usize)> = kids.map(|k| (k, 0)).into_iter().collect();
    while !stack.is_empty() {
        let depth = stack.len();
        let (kids, next) = &mut stack[depth - 1];
        let Some(&(id, can)) = kids.get(*next) else {
            stack.pop();
            continue;
        };
        *next += 1;
        let below = if can { open(id, can) } else { None };
        out.push(Row { id, depth: depth.min(u16::MAX as usize) as u16, expandable: can, expanded: below.is_some() });
        if let Some(kids) = below {
            if cancelled() {
                return None;
            }
            stack.push((kids, 0));
        }
    }
    Some(out)
}

/// Sorted children of an expanded directory, from the cache while its totals did not change.
/// `reuse`: the cached order may be used (not while a scan changes modification times under us).
fn cached_kids(tree: &Tree, id: NodeId, o: &RowsOpts, cache: &mut SortCache, reuse: bool) -> Kids {
    let n = tree.get(id);
    let sig = (n.size, n.allocated, n.files, n.dirs, n.child_count);
    if let Some(c) = cache.dirs.get(&id).filter(|c| reuse && c.sig == sig) {
        return c.kids.clone();
    }
    let kids: Kids = Arc::new(sort_children(tree, id, o, |_| true));
    cache.dirs.insert(id, CachedKids { sig, kids: kids.clone() });
    kids
}

/// With a filter every branch holding a match is open and lists only what leads to matches; a match
/// with nothing matching inside is closed and lists everything it holds once opened. What the person
/// opened or closed stays so, also when a scan or the assistant adds matches inside.
fn walk_filtered(tree: &Tree, o: &RowsOpts, keep: &[bool], cancelled: &dyn Fn() -> bool) -> Option<Vec<Row>> {
    let kept = |c: NodeId| keep.get(c.0 as usize).copied().unwrap_or(false);
    let root = tree.root();
    // Without a match the root has nothing to open.
    let any = !sort_children(tree, root, o, kept).is_empty();
    walk(root, any, cancelled, |id, can| {
        let hits = if kept(id) { sort_children(tree, id, o, kept) } else { Vec::new() };
        if !o.toggled.get(&id).copied().unwrap_or(!hits.is_empty()) {
            return None;
        }
        if !hits.is_empty() {
            return Some(Arc::new(hits));
        }
        can.then(|| Arc::new(sort_children(tree, id, o, |_| true)))
    })
}

/// Case-insensitive substring test; `needle` went through `heft_core::fold_name`.
pub fn contains_ci(name: &str, needle: &str) -> bool {
    if name.is_ascii() && needle.is_ascii() {
        let (h, n) = (name.as_bytes(), needle.as_bytes());
        n.is_empty() || h.windows(n.len()).any(|w| w.eq_ignore_ascii_case(n))
    } else {
        heft_core::fold_name(name).contains(needle)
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
    // A scan ends by moving sizes between the names of linked files, which can leave the totals above
    // them as they were.
    if !scanning && cache.settled != Some(guard.generation()) {
        cache.dirs.clear();
        cache.settled = Some(guard.generation());
    }
    let rows = if let Some(only) = &o.only {
        let tree: &Tree = guard;
        let mut keep = vec![false; tree.len()];
        let len = keep.len();
        for &id in only.iter().filter(|id| (id.0 as usize) < len && !tree.is_removed(**id)) {
            if !contains_ci(tree.get(id).name, &o.filter) {
                continue;
            }
            let mut cur = Some(id);
            while let Some(c) = cur.filter(|c| !keep[c.0 as usize]) {
                keep[c.0 as usize] = true;
                cur = tree.get(c).parent;
            }
        }
        keep[0] = true;
        walk_filtered(tree, o, &keep, cancelled)?
    } else if o.filter.is_empty() {
        let tree: &Tree = guard;
        let reuse = !(scanning && o.sort == SortKey::Modified);
        let rows = walk(root, expandable(&tree.get(root), o.show_files), cancelled, |id, can| {
            (can && expanded.contains(&id)).then(|| cached_kids(tree, id, o, cache, reuse))
        })?;
        if cache.dirs.len() > expanded.len() + 64 {
            cache.dirs.retain(|id, _| expanded.contains(id));
        }
        rows
    } else {
        let keep = mark_matches(guard, o, cancelled)?;
        walk_filtered(guard, o, &keep, cancelled)?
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
    let n = tree.get(root);
    Some(RowsOut { rows, sel_ix, root: Totals { size: n.size, allocated: n.allocated, files: n.files } })
}
