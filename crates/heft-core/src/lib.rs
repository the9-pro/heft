//! heft-core: directory scanner and size tree behind Heft.
//!
//! PUBLIC CONTRACT. The UI crate is written against the items in this file
//! (plus `fmt` and `platform`). Storage lives in `tree`, the parallel
//! scanner and its OS backends in `scan`.

use std::time::Duration;

pub mod elevate;
pub mod fmt;
pub mod platform;
mod scan;
pub mod snapshot;
mod tree;
mod tree_store;
mod tree_query;

#[cfg(test)]
mod tests;

pub use scan::{Scan, ScanProfile};
pub use tree::Tree;
pub use tree_query::cmp_names;

#[derive(Copy, Clone, Eq, PartialEq, Hash, Debug, Ord, PartialOrd)]
pub struct NodeId(pub u32);

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum NodeKind {
    Dir,
    File,
    Symlink,
    Other,
}

/// Per-node markers. Plain bools on the view struct; storage is up to the tree.
#[derive(Copy, Clone, Default, Debug, Eq, PartialEq)]
pub struct NodeFlags {
    /// Directory could not be read (access denied and the like).
    pub error: bool,
    /// Directory is queued or being listed: its own listing is not done yet.
    /// See [`Tree::is_complete`] for the whole subtree.
    pub pending: bool,
    /// Mount point, junction or other filesystem boundary that was not entered.
    pub boundary: bool,
}

/// Borrowed view of one node. For directories `size`, `allocated`, `files`
/// and `dirs` are totals of the whole subtree; `mtime` is the newest in it.
#[derive(Copy, Clone, Debug)]
pub struct NodeInfo<'a> {
    pub name: &'a str,
    pub kind: NodeKind,
    pub parent: Option<NodeId>,
    /// Logical size in bytes.
    pub size: u64,
    /// Size on disk in bytes (clusters / blocks actually allocated).
    pub allocated: u64,
    /// Files in the subtree (1 for a file).
    pub files: u64,
    /// Directories in the subtree, not counting the node itself.
    pub dirs: u64,
    /// Seconds since the Unix epoch, 0 when unknown.
    pub mtime: i64,
    pub child_count: u32,
    pub flags: NodeFlags,
}

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum SortKey {
    Name,
    Size,
    Allocated,
    Files,
    Dirs,
    Modified,
}

#[derive(Clone, Debug)]
pub struct ExtStat {
    /// Lowercase extension without the dot, empty for files without one.
    pub ext: String,
    pub size: u64,
    pub allocated: u64,
    pub files: u64,
}

#[derive(Clone, Debug, Default)]
pub struct ScanOptions {
    /// Worker threads; `None` picks min(available_parallelism, 16), at least 4.
    pub threads: Option<usize>,
    /// Enter mount points and other filesystems below the root. Off by default.
    pub cross_filesystems: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Progress {
    pub files: u64,
    pub dirs: u64,
    pub bytes: u64,
    pub allocated: u64,
    pub errors: u64,
    pub elapsed: Duration,
    pub finished: bool,
    pub cancelled: bool,
}
