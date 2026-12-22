//! Compact arena tree: 56 bytes per node plus name bytes in a shared arena,
//! both in fixed chunks (see tree_store.rs). The children of a directory
//! occupy a contiguous id range `first_child .. first_child + range_len`
//! that the scanner reserves before the listing is applied, so ids can be
//! handed to child jobs without the tree lock. Removed nodes stay in the
//! arena with a tombstone flag; reserved slots not written yet are holes.

use crate::scan::Listing;
use crate::tree_store::{Names, Nodes};
use crate::{NodeFlags, NodeId, NodeInfo, NodeKind};
use std::ops::Range;
use std::path::{Path, PathBuf};

const NONE: u32 = u32::MAX;
pub(crate) const F_ERROR: u8 = 1;
pub(crate) const F_PENDING: u8 = 2;
pub(crate) const F_BOUNDARY: u8 = 4;
pub(crate) const F_REMOVED: u8 = 8;
/// A file with several names in the tree (hard links), or a directory that
/// holds some but not all names of such a file.
pub(crate) const F_SHARED: u8 = 16;

#[derive(Clone, Copy)]
pub(crate) struct Node {
    pub size: u64,
    pub allocated: u64,
    pub parent: u32,
    pub first_child: u32,
    /// Children written for this directory, removed ones included.
    pub range_len: u32,
    /// Children not removed.
    pub live: u32,
    pub name_off: u32,
    pub files: u32,
    pub dirs: u32,
    /// Directories in the subtree (self included) whose listing is not done.
    pub unfinished: u32,
    pub mtime: u32,
    pub name_len: u16,
    pub kind: u8,
    pub flags: u8,
}

const _: () = assert!(std::mem::size_of::<Node>() == 56);

/// Reserved slot whose listing has not been applied yet (all-zero node).
pub(crate) const K_HOLE: u8 = 0;
pub(crate) const K_DIR: u8 = 1;
pub(crate) const K_FILE: u8 = 2;

pub(crate) fn kind_to_u8(k: NodeKind) -> u8 {
    match k {
        NodeKind::Dir => K_DIR,
        NodeKind::File => K_FILE,
        NodeKind::Symlink => 3,
        NodeKind::Other => 4,
    }
}

pub(crate) fn kind_from_u8(k: u8) -> NodeKind {
    match k {
        K_DIR => NodeKind::Dir,
        K_FILE => NodeKind::File,
        3 => NodeKind::Symlink,
        _ => NodeKind::Other,
    }
}

/// Totals applied listings added, for the progress counters.
#[derive(Default, Clone, Copy)]
pub(crate) struct Added {
    pub files: u64,
    pub dirs: u64,
    pub size: u64,
    pub allocated: u64,
    /// Directories whose listing failed.
    pub errors: u64,
}

/// What [`Tree::apply`] did with a listing slice.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub(crate) enum Applied {
    Done,
    /// The directory node itself is not in the tree yet (its parent's
    /// listing is still pending in another worker): try again later.
    NotReady,
}

/// The scanned tree. Shared as `Arc<RwLock<Tree>>`: the scanner takes short
/// write locks to append batches, the UI takes read locks while rendering.
pub struct Tree {
    pub(crate) root_path: PathBuf,
    pub(crate) nodes: Nodes,
    pub(crate) names: Names,
    pub(crate) generation: u64,
}

impl Tree {
    pub(crate) fn new(root_path: PathBuf) -> Self {
        let name = root_path.to_string_lossy().into_owned();
        let mut t = Tree { root_path, nodes: Nodes::default(), names: Names::default(), generation: 0 };
        let name_off = t.names.push(name.as_bytes());
        t.nodes.ensure(1);
        t.nodes[0] = Node {
            size: 0,
            allocated: 0,
            parent: NONE,
            first_child: 0,
            range_len: 0,
            live: 0,
            name_off,
            files: 0,
            dirs: 0,
            unfinished: 1,
            mtime: 0,
            name_len: name.len().min(u16::MAX as usize) as u16,
            kind: K_DIR,
            flags: F_PENDING,
        };
        t
    }

    pub fn root(&self) -> NodeId {
        NodeId(0)
    }

    pub fn root_path(&self) -> &Path {
        &self.root_path
    }

    /// Number of node ids in use (removed nodes and slots reserved by a
    /// running scan included).
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.len() == 0
    }

    /// Bumped on every mutation. The UI caches derived rows against it.
    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub(crate) fn name_of(&self, n: &Node) -> &str {
        let bytes = self.names.get(n.name_off, n.name_len);
        // Names are only ever pushed from &str.
        unsafe { std::str::from_utf8_unchecked(bytes) }
    }

    pub fn get(&self, id: NodeId) -> NodeInfo<'_> {
        let n = &self.nodes[id.0 as usize];
        NodeInfo {
            name: self.name_of(n),
            kind: kind_from_u8(n.kind),
            parent: (n.parent != NONE).then_some(NodeId(n.parent)),
            size: n.size,
            allocated: n.allocated,
            files: n.files as u64,
            dirs: n.dirs as u64,
            mtime: n.mtime as i64,
            child_count: n.live,
            flags: NodeFlags {
                error: n.flags & F_ERROR != 0,
                pending: n.flags & F_PENDING != 0,
                boundary: n.flags & F_BOUNDARY != 0,
                shared: n.flags & F_SHARED != 0,
            },
        }
    }

    /// After a cancelled scan: directories that were never listed lose the
    /// pending marker and get the error marker, so the UI shows them as incomplete.
    ///
    /// One chunk of nodes per write hold, so a reader never waits for a pass
    /// over the whole arena. A directory that was never listed is no longer
    /// "unfinished": it is a failed one, exactly like a directory that could
    /// not be opened, and `rescan_denied` treats both the same way.
    ///
    /// Returns how many directories still in the tree were marked.
    pub(crate) fn mark_unlisted(tree: &parking_lot::RwLock<Tree>) -> u64 {
        let mut marked = 0;
        let chunks = tree.read().nodes.chunk_count();
        for c in 0..chunks {
            let mut t = tree.write();
            let (base, len) = {
                let (base, nodes) = t.nodes.chunk(c);
                (base as usize, nodes.len())
            };
            for i in base..base + len {
                let n = &mut t.nodes[i];
                if n.flags & F_PENDING == 0 {
                    continue;
                }
                n.flags = (n.flags & !F_PENDING) | F_ERROR;
                // A removed subtree took its share off the ancestors already.
                if n.flags & F_REMOVED != 0 {
                    continue;
                }
                marked += 1;
                let mut cur = i as u32;
                while cur != NONE {
                    let p = &mut t.nodes[cur as usize];
                    p.unfinished = p.unfinished.saturating_sub(1);
                    cur = p.parent;
                }
            }
        }
        tree.write().generation += 1;
        marked
    }

    /// True when the whole subtree has been listed (always true for files).
    pub fn is_complete(&self, id: NodeId) -> bool {
        self.nodes[id.0 as usize].unfinished == 0
    }

    /// True when the node was removed with [`Tree::remove`].
    pub fn is_removed(&self, id: NodeId) -> bool {
        self.nodes[id.0 as usize].flags & F_REMOVED != 0
    }

    /// Children in storage order, without allocating.
    pub fn children_iter(&self, id: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        let n = &self.nodes[id.0 as usize];
        (n.first_child..n.first_child + n.range_len)
            .filter(|&c| self.nodes[c as usize].flags & F_REMOVED == 0)
            .map(NodeId)
    }

    /// Children in storage order.
    pub fn children(&self, id: NodeId) -> Vec<NodeId> {
        self.children_iter(id).collect()
    }

    /// Names from below the root down to the node.
    pub(crate) fn names_to(&self, id: NodeId) -> Vec<&str> {
        let mut parts = Vec::new();
        let mut cur = &self.nodes[id.0 as usize];
        while cur.parent != NONE {
            parts.push(self.name_of(cur));
            cur = &self.nodes[cur.parent as usize];
        }
        parts.reverse();
        parts
    }

    /// Full filesystem path of a node. Joined as text: to `PathBuf::push` a
    /// name like `c:` or `\Users`, which another system may have written to a
    /// Windows disk, is a new path that replaces everything before it.
    pub fn path(&self, id: NodeId) -> PathBuf {
        let mut path = self.root_path.clone().into_os_string();
        let mut open = path.as_encoded_bytes().last().is_some_and(|&b| std::path::is_separator(b as char));
        for part in self.names_to(id) {
            if !open {
                path.push(std::path::MAIN_SEPARATOR_STR);
            }
            open = false;
            if cfg!(windows) && part.contains(['\\', '/']) {
                // One name, not two: `platform` looks it up by this mark, as it does names that are no text.
                path.push(part.replace(['\\', '/'], "\u{FFFD}"));
            } else {
                path.push(part);
            }
        }
        path.into()
    }

    /// The node and its ancestors, the root last.
    pub(crate) fn chain(&self, node: u32) -> Vec<u32> {
        let mut out = vec![node];
        let mut cur = self.nodes[node as usize].parent;
        while cur != NONE {
            out.push(cur);
            cur = self.nodes[cur as usize].parent;
        }
        out
    }

    /// Give a file other sizes and carry the difference up its ancestors.
    pub(crate) fn resize(&mut self, node: u32, size: u64, allocated: u64) {
        let n = &self.nodes[node as usize];
        let (old_size, old_allocated) = (n.size, n.allocated);
        let mut cur = node;
        while cur != NONE {
            let p = &mut self.nodes[cur as usize];
            p.size = p.size - old_size + size;
            p.allocated = p.allocated - old_allocated + allocated;
            cur = p.parent;
        }
    }

    /// Detach a node (after it was deleted on disk) and subtract its totals
    /// from every ancestor. The root cannot be removed.
    pub fn remove(&mut self, id: NodeId) {
        let n = self.nodes[id.0 as usize];
        if n.parent == NONE || n.flags & F_REMOVED != 0 {
            return;
        }
        // Tombstone the whole subtree so scans and queries skip it.
        let mut stack = vec![id.0];
        while let Some(i) = stack.pop() {
            let node = &mut self.nodes[i as usize];
            node.flags |= F_REMOVED;
            stack.extend(node.first_child..node.first_child + node.range_len);
        }
        let is_dir = (n.kind == K_DIR) as u32;
        self.nodes[n.parent as usize].live -= 1;
        let mut cur = n.parent;
        while cur != NONE {
            let p = &mut self.nodes[cur as usize];
            p.size -= n.size;
            p.allocated -= n.allocated;
            p.files -= n.files;
            p.dirs -= n.dirs + is_dir;
            p.unfinished -= n.unfinished;
            cur = p.parent;
        }
        self.generation += 1;
    }

    /// True when a listing of `dir` can be applied: the node has been written.
    pub(crate) fn is_ready(&self, dir: NodeId) -> bool {
        (dir.0 as usize) < self.nodes.len() && self.nodes[dir.0 as usize].kind != K_HOLE
    }

    /// Write entries `range` of the listing of directory `dir` into the ids
    /// reserved for it (`first` is the id of entry 0) and add their totals up
    /// the ancestor chain. Big listings are applied in several slices so the
    /// write lock is never held long; the slice ending at `l.entries.len()`
    /// finishes the directory (clears pending, records the error).
    pub(crate) fn apply(&mut self, dir: NodeId, first: u32, l: &Listing, range: Range<usize>, added: &mut Added) -> Applied {
        if !self.is_ready(dir) {
            return Applied::NotReady;
        }
        let d = dir.0 as usize;
        let last = range.end == l.entries.len();
        self.nodes.ensure(first as usize + range.end);
        if self.nodes[d].flags & F_REMOVED != 0 {
            // Deleted meanwhile: the reserved ids become tombstones, so the
            // listings of its subdirectories are dropped the same way.
            for i in range {
                let n = &mut self.nodes[first as usize + i];
                n.kind = kind_to_u8(l.entries[i].kind);
                n.parent = dir.0;
                n.flags = F_REMOVED;
            }
            return Applied::Done;
        }
        let (mut size, mut alloc, mut files, mut dirs, mut mtime, mut entered) = (0u64, 0u64, 0u32, 0u32, 0u32, 0u32);
        let count = range.len() as u32;
        let names = l.names.as_bytes();
        for i in range {
            let e = &l.entries[i];
            let name_off = self.names.push(&names[e.name_off as usize..e.name_off as usize + e.name_len as usize]);
            let is_dir = e.kind == NodeKind::Dir;
            let mut flags = 0;
            if e.enter {
                flags |= F_PENDING;
            }
            if e.boundary {
                flags |= F_BOUNDARY;
            }
            self.nodes[first as usize + i] = Node {
                size: e.size,
                allocated: e.allocated,
                parent: dir.0,
                first_child: 0,
                range_len: 0,
                live: 0,
                name_off,
                files: !is_dir as u32,
                dirs: 0,
                unfinished: e.enter as u32,
                mtime: e.mtime,
                name_len: e.name_len,
                kind: kind_to_u8(e.kind),
                flags,
            };
            size += e.size;
            alloc += e.allocated;
            files += !is_dir as u32;
            dirs += is_dir as u32;
            entered += e.enter as u32;
            mtime = mtime.max(e.mtime);
        }
        let n = &mut self.nodes[d];
        n.first_child = first;
        n.range_len += count;
        n.live += count;
        if last {
            n.flags &= !F_PENDING;
            if l.error {
                n.flags |= F_ERROR;
            }
            if l.boundary {
                n.flags |= F_BOUNDARY;
            }
        }
        // The listed directory is done (-1, with the last slice), each
        // entered subdirectory is a new unfinished one.
        let delta = entered as i64 - last as i64;
        let mut cur = dir.0;
        while cur != NONE {
            let p = &mut self.nodes[cur as usize];
            p.size += size;
            p.allocated += alloc;
            p.files += files;
            p.dirs += dirs;
            p.mtime = p.mtime.max(mtime);
            p.unfinished = (p.unfinished as i64 + delta) as u32;
            cur = p.parent;
        }
        self.generation += 1;
        added.files += files as u64;
        added.dirs += dirs as u64;
        added.size += size;
        added.allocated += alloc;
        added.errors += (last && l.error) as u64;
        Applied::Done
    }
}
