//! Copies of files and folders, told by name and size only: which one stays, and what would be left
//! without any copy.

use super::common::*;
use crate::kinds;
use heft_core::{NodeId, Tree, platform};
use parking_lot::RwLock;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;

const MB: u64 = 1 << 20;

/// Which of several copies stays: one outside Downloads and temp folders, then the shortest path.
pub fn keeper(t: &Tree, copies: &[NodeId]) -> NodeId {
    let passing = |id: NodeId| {
        names_up(t, id).skip(1).any(|n| ["temp", "tmp", ".tmp"].iter().any(|x| n.eq_ignore_ascii_case(x)))
            || nearest_look(t, id).is_some_and(|l| std::ptr::eq(l, &kinds::DOWNLOADS))
    };
    copies.iter().copied().min_by_key(|&id| {
        let p = path_str(t, id);
        (passing(id), p.chars().count(), p)
    }).expect("copies")
}

/// Size, number of files, folder or not: the same for copies of one thing.
type Shape = (u64, u64, bool);

struct Found {
    id: NodeId,
    name: String,
    /// The outermost item on the way out that holds it (itself, if it is one).
    top: Option<NodeId>,
}

/// Everything in the scan that could be a copy of the items asked about, while `going` are on the way out.
struct Census<'a> {
    t: &'a Tree,
    found: HashMap<Shape, Vec<Found>>,
    /// Items of `going` that stay after all.
    spared: HashSet<NodeId>,
}

impl<'a> Census<'a> {
    fn new(t: &'a Tree, going: &[NodeId], items: &[NodeId]) -> Census<'a> {
        let mut found: HashMap<Shape, Vec<Found>> = items.iter().map(|&id| (shape(t, id), Vec::new())).collect();
        if found.is_empty() {
            return Census { t, found, spared: HashSet::new() };
        }
        let goes: HashSet<NodeId> = going.iter().copied().collect();
        // A folder that holds only an item looks just like it and loses it all the same.
        let around: HashSet<NodeId> = going.iter().flat_map(|&id| above(t, id).skip(1)).collect();
        let mut stack = vec![(t.root(), None)];
        while let Some((id, top)) = stack.pop() {
            let top = top.or(goes.contains(&id).then_some(id));
            if (top == Some(id) || !around.contains(&id)) && let Some(v) = found.get_mut(&shape(t, id)) {
                v.push(Found { id, name: t.get(id).name.to_lowercase(), top });
            }
            if is_dir(t, id) {
                stack.extend(t.children_iter(id).map(|c| (c, top)));
            }
        }
        Census { t, found, spared: HashSet::new() }
    }

    /// The other copies of an item: those of its name, or, when there are none and `renamed` ones
    /// count ("film (1).mp4"), all of its size. The name goes first: parts of one archive have one size.
    fn others(&self, id: NodeId, renamed: bool) -> Vec<&Found> {
        let name = self.t.get(id).name.to_lowercase();
        let all = || self.found.get(&shape(self.t, id)).into_iter().flatten().filter(|f| f.id != id && f.top != Some(id));
        let same: Vec<&Found> = all().filter(|f| f.name == name).collect();
        if same.is_empty() && renamed { all().collect() } else { same }
    }

    fn stays(&self, f: &Found) -> bool {
        f.top.is_none_or(|x| self.spared.contains(&x))
    }

    fn last(&self, id: NodeId, renamed: bool) -> bool {
        !self.others(id, renamed).into_iter().any(|f| self.stays(f))
    }
}

fn shape(t: &Tree, id: NodeId) -> Shape {
    let i = t.get(id);
    (i.size, i.files, is_dir(t, id))
}

pub struct Spared {
    /// Taken out of the list so that one copy stays.
    pub kept: Vec<NodeId>,
    /// Still in the list, though the scan shows no copy outside it.
    pub last: Vec<NodeId>,
}

/// Leave one copy out of `ids` where the scan shows no copy that would stay; one inside a listed
/// folder goes with it. `duplicates`: the list is said to be copies, so folders and renamed files
/// count too, and what has no other copy is told in `last`.
pub fn spare_one_copy(t: &Tree, ids: &mut Vec<NodeId>, duplicates: bool) -> Spared {
    let asked = |&id: &NodeId| if duplicates { t.get(id).size > 0 } else { t.get(id).size >= MB && !is_dir(t, id) };
    let mut items: Vec<NodeId> = ids.iter().copied().filter(asked).collect();
    // A folder that stays keeps the copies in it.
    items.sort_by_key(|&id| (!is_dir(t, id), id));
    let mut c = Census::new(t, ids, &items);
    let listed: HashSet<NodeId> = ids.iter().copied().collect();
    for &id in &items {
        let nested = above(t, id).skip(1).any(|x| listed.contains(&x));
        if nested || c.spared.contains(&id) || !c.last(id, duplicates) {
            continue;
        }
        let others = c.others(id, duplicates);
        if !others.is_empty() {
            let copies: Vec<NodeId> = others.iter().filter(|f| f.top == Some(f.id)).map(|f| f.id).chain([id]).collect();
            c.spared.insert(keeper(t, &copies));
        }
    }
    ids.retain(|id| !c.spared.contains(id));
    let last = if duplicates { items.into_iter().filter(|&id| !c.spared.contains(&id) && c.last(id, true)).collect() } else { Vec::new() };
    Spared { kept: c.spared.into_iter().collect(), last }
}

/// Of `duplicates` (paths flagged as copies) those without a copy outside `going`, all that is on its
/// way out. Walks the whole tree, then asks the disk about the copies that would stay: a snapshot, or
/// a scan of hours ago, still lists what was deleted since.
pub fn last_copies(tree: &RwLock<Tree>, going: &[PathBuf], duplicates: &[PathBuf]) -> Vec<PathBuf> {
    let mut paths: HashMap<NodeId, PathBuf> = HashMap::new();
    let (root, items) = {
        let t = &*tree.read();
        let node = |p: &PathBuf| resolve_abs(t, &p.to_string_lossy());
        let items: Vec<(NodeId, &PathBuf)> = duplicates.iter().filter_map(|p| Some((node(p)?, p))).filter(|x| t.get(x.0).size > 0).collect();
        let c = Census::new(t, &going.iter().filter_map(node).collect::<Vec<_>>(), &items.iter().map(|x| x.0).collect::<Vec<_>>());
        let staying = |id| -> Vec<NodeId> { c.others(id, true).into_iter().filter(|f| c.stays(f)).map(|f| f.id).collect() };
        let items: Vec<(&PathBuf, Vec<NodeId>)> = items.into_iter().map(|(id, p)| (p, staying(id))).collect();
        for &id in items.iter().flat_map(|x| &x.1) {
            paths.entry(id).or_insert_with(|| t.path(id));
        }
        (t.root_path().to_path_buf(), items)
    };
    // A disk that is away says nothing about what is on it.
    let answers = platform::stat(&root).is_ok();
    let mut there: HashMap<NodeId, bool> = HashMap::new();
    let mut is_there = |id: &NodeId| {
        *there.entry(*id).or_insert_with(|| !answers || !platform::stat(&paths[id]).is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound))
    };
    items.into_iter().filter(|x| !x.1.iter().any(&mut is_there)).map(|x| x.0.clone()).collect()
}
