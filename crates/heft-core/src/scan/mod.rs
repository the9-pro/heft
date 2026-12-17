//! Parallel scanner: every worker lists directories depth-first from its own
//! stack and steals from the others when it runs dry. Child node ids are
//! reserved from an atomic counter, so listing never waits for the tree;
//! results are applied to the tree in batches under short write locks.
//!
//! Hooks for other modules (the elevated helper, the MFT reader):
//! `Scan::ctx` gives the shared state, `Ctx::reserve` hands out node ids,
//! `Tree::apply` writes a `Listing` into reserved ids, and
//! `backend::Lister` lists one directory by `NativePath`.

use crate::tree::Tree;
use crate::{NodeId, NodeKind, Progress, ScanOptions};
use parking_lot::RwLock;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::time::{Duration, Instant};

mod links;
mod prof;
mod worker;

#[cfg(windows)]
#[path = "windows.rs"]
mod backend;
#[cfg(target_os = "macos")]
#[path = "macos.rs"]
mod backend;
#[cfg(all(unix, not(target_os = "macos")))]
#[path = "unix.rs"]
mod backend;

pub(crate) use backend::NativePath;
pub use prof::ScanProfile;

// --- core-elevate hooks: the MFT backend, and the lister for the elevated helper.
#[cfg(windows)]
pub(crate) mod ntfs_mft;
pub(crate) mod privileged {
    pub(crate) use super::backend::{Lister, root_path};
}
// --- end of core-elevate hooks

/// Any native path, for tests that build listings by hand.
#[cfg(test)]
pub(crate) fn test_path() -> NativePath {
    backend::root_path(std::path::Path::new("x"))
}

/// One entry of a directory listing, before it goes into the tree.
pub(crate) struct Entry {
    pub name_off: u32,
    pub name_len: u16,
    pub kind: NodeKind,
    /// Directory not entered because it is a mount point, junction or the like.
    pub boundary: bool,
    /// Directory queued for listing.
    pub enter: bool,
    pub size: u64,
    pub allocated: u64,
    pub mtime: u32,
}

/// Result of listing one directory.
#[derive(Default)]
pub(crate) struct Listing {
    pub entries: Vec<Entry>,
    pub names: String,
    /// (entry index, native path) of subdirectories to list next.
    pub subdirs: Vec<(u32, NativePath)>,
    pub error: bool,
    /// The directory turned out to be on another filesystem once it was
    /// opened and was not listed.
    pub boundary: bool,
}

impl Listing {
    /// Start an entry whose name the backend appends to `names` right after.
    pub fn name_start(&self) -> u32 {
        self.names.len() as u32
    }

    #[allow(clippy::too_many_arguments)]
    pub fn push(&mut self, name_off: u32, kind: NodeKind, size: u64, allocated: u64, mtime: i64, boundary: bool, enter: Option<NativePath>) {
        let mut name_len = self.names.len() - name_off as usize;
        if name_len > u16::MAX as usize {
            // Cannot occur on real filesystems; cut at a char boundary.
            name_len = u16::MAX as usize;
            while !self.names.is_char_boundary(name_off as usize + name_len) {
                name_len -= 1;
            }
        }
        let entered = enter.is_some();
        if let Some(p) = enter {
            self.subdirs.push((self.entries.len() as u32, p));
        }
        self.entries.push(Entry {
            name_off,
            name_len: name_len as u16,
            kind,
            boundary,
            enter: entered,
            size,
            allocated,
            mtime: mtime.clamp(0, u32::MAX as i64) as u32,
        });
    }
}

pub(crate) struct Shared {
    pub files: AtomicU64,
    pub dirs: AtomicU64,
    pub bytes: AtomicU64,
    pub allocated: AtomicU64,
    pub errors: AtomicU64,
    pub finished: AtomicBool,
    pub cancelled: AtomicBool,
    pub elapsed_ms: AtomicU64,
    /// core-elevate: the scan was served by the MFT backend.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub mft: AtomicBool,
}

/// Scan state shared by the workers.
pub(crate) struct Ctx {
    pub shared: Arc<Shared>,
    /// The scan root, for backends that open relative to it.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub root: NativePath,
    /// Windows never enters junctions or mount points, see scan/windows.rs.
    #[cfg_attr(windows, allow(dead_code))]
    pub cross_filesystems: bool,
    /// The scan root is "/" (macOS: enter the data volume, skip firmlinks).
    #[cfg_attr(not(target_os = "macos"), allow(dead_code))]
    pub root_is_slash: bool,
    /// Local NTFS volume: dense file ids, opens by id.
    /// Found out on the scan thread (it asks the volume), before any worker starts.
    #[cfg(windows)]
    local_ntfs: AtomicBool,
    /// Files with several hard links that were counted already.
    pub links: links::Links,
    /// Next free node id; the root is 0.
    next_id: AtomicU32,
    pub prof: prof::ProfTotals,
    pub threads: usize,
}

impl Ctx {
    pub fn cancelled(&self) -> bool {
        self.shared.cancelled.load(Ordering::Relaxed)
    }

    /// True the first time a multiply linked file (device, inode) is seen.
    #[cfg_attr(windows, allow(dead_code))]
    pub fn first_link(&self, dev: u64, ino: u64) -> bool {
        self.links.first_sparse(dev, ino)
    }

    #[cfg(windows)]
    pub fn local_ntfs(&self) -> bool {
        self.local_ntfs.load(Ordering::Relaxed)
    }

    /// The same scan with an empty hard-link set, for listing directories a
    /// second time: their files are in the scan's own set already and would
    /// all count as repeated links. Ids are still reserved from the original.
    pub(crate) fn fork(&self) -> Ctx {
        Ctx {
            shared: self.shared.clone(),
            root: self.root.clone(),
            cross_filesystems: self.cross_filesystems,
            root_is_slash: self.root_is_slash,
            #[cfg(windows)]
            local_ntfs: AtomicBool::new(self.local_ntfs()),
            links: links::Links::new(),
            next_id: AtomicU32::new(0),
            prof: prof::ProfTotals::default(),
            threads: self.threads,
        }
    }

    /// core-elevate hook: a context outside any scan, for listing in the
    /// elevated helper (`root` anchors opens by file id) and for tests.
    #[cfg(windows)]
    pub(crate) fn detached(root: NativePath, local_ntfs: bool) -> Ctx {
        Ctx {
            shared: Arc::new(Shared {
                files: AtomicU64::new(0),
                dirs: AtomicU64::new(0),
                bytes: AtomicU64::new(0),
                allocated: AtomicU64::new(0),
                errors: AtomicU64::new(0),
                finished: AtomicBool::new(false),
                cancelled: AtomicBool::new(false),
                elapsed_ms: AtomicU64::new(0),
                mft: AtomicBool::new(false),
            }),
            root,
            cross_filesystems: false,
            root_is_slash: false,
            local_ntfs: AtomicBool::new(local_ntfs),
            links: links::Links::new(),
            next_id: AtomicU32::new(1),
            prof: prof::ProfTotals::default(),
            threads: 1,
        }
    }

    /// Reserve `n` consecutive node ids for the children of one directory.
    pub fn reserve(&self, n: usize) -> u32 {
        self.next_id.fetch_add(n as u32, Ordering::Relaxed)
    }
}

/// A running or finished scan. Dropping it cancels the scan.
pub struct Scan {
    tree: Arc<RwLock<Tree>>,
    ctx: Arc<Ctx>,
    root: PathBuf,
    started: Instant,
}

/// Worker threads when the caller does not say: the CPU count, capped by
/// the backend (see `MAX_THREADS` there for the measurements).
fn default_threads() -> usize {
    std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(4, backend::MAX_THREADS)
}

impl Scan {
    /// Start scanning `root` on background threads and return at once. Does
    /// no filesystem I/O on the calling thread: a sleeping disk or a dead
    /// network share stalls the scan thread, not the caller.
    pub fn start(root: impl Into<PathBuf>, options: ScanOptions) -> Scan {
        let root: PathBuf = root.into();
        let tree = Arc::new(RwLock::new(Tree::new(root.clone())));
        let shared = Arc::new(Shared {
            files: AtomicU64::new(0),
            dirs: AtomicU64::new(0),
            bytes: AtomicU64::new(0),
            allocated: AtomicU64::new(0),
            errors: AtomicU64::new(0),
            finished: AtomicBool::new(false),
            cancelled: AtomicBool::new(false),
            elapsed_ms: AtomicU64::new(0),
            mft: AtomicBool::new(false),
        });
        let started = Instant::now();
        let threads = options.threads.unwrap_or_else(default_threads).max(1);
        let ctx = Arc::new(Ctx {
            shared,
            root: backend::root_path(&root),
            cross_filesystems: options.cross_filesystems,
            root_is_slash: root.as_os_str() == "/",
            #[cfg(windows)]
            local_ntfs: AtomicBool::new(false),
            links: links::Links::new(),
            next_id: AtomicU32::new(1),
            prof: prof::ProfTotals::default(),
            threads,
        });
        let queue = Arc::new(worker::Queue::new(threads, worker::Job { dir: NodeId(0), path: backend::root_path(&root) }));
        let (t, c) = (tree.clone(), ctx.clone());
        #[cfg(windows)]
        let volume_root = root.clone();
        std::thread::Builder::new()
            .name("heft-scan".into())
            .spawn(move || {
                #[cfg(windows)]
                c.local_ntfs.store(backend::local_ntfs(&volume_root), Ordering::Relaxed);
                // core-elevate hook: read the MFT instead of walking when that is possible.
                #[cfg(windows)]
                let threads = if ntfs_mft::try_scan(&c, &t) { 0 } else { threads };
                std::thread::scope(|s| {
                    for i in 0..threads {
                        let (ctx, queue, t) = (&c, &queue, &t);
                        std::thread::Builder::new()
                            .name(format!("heft-scan-{i}"))
                            .spawn_scoped(s, move || worker::run(i, ctx, queue, t))
                            .expect("spawn scan worker");
                    }
                });
                let s = &c.shared;
                if s.cancelled.load(Ordering::Relaxed) {
                    Tree::mark_unlisted(&t);
                }
                s.elapsed_ms.store(started.elapsed().as_millis() as u64, Ordering::Relaxed);
                s.finished.store(true, Ordering::Release);
                t.write().generation += 1;
            })
            .expect("spawn scan thread");
        Scan { tree, ctx, root, started }
    }

    /// A finished scan made of a tree read from a snapshot (see
    /// `snapshot::load`): the counters come from its root, the denied
    /// folders can be read again like after a real scan. Asks the volume
    /// whether it is local NTFS, so call it off the UI thread.
    pub fn from_snapshot(tree: Tree, meta: &crate::snapshot::Meta) -> Scan {
        let root = tree.root_path().to_path_buf();
        let r = tree.get(tree.root());
        let shared = Arc::new(Shared {
            files: AtomicU64::new(r.files),
            dirs: AtomicU64::new(r.dirs),
            bytes: AtomicU64::new(r.size),
            allocated: AtomicU64::new(r.allocated),
            errors: AtomicU64::new(meta.errors),
            finished: AtomicBool::new(true),
            cancelled: AtomicBool::new(false),
            elapsed_ms: AtomicU64::new(meta.scan_ms),
            mft: AtomicBool::new(false),
        });
        let ctx = Arc::new(Ctx {
            shared,
            root: backend::root_path(&root),
            cross_filesystems: false,
            root_is_slash: root.as_os_str() == "/",
            #[cfg(windows)]
            local_ntfs: AtomicBool::new(backend::local_ntfs(&root)),
            links: links::Links::new(),
            next_id: AtomicU32::new(tree.len() as u32),
            prof: prof::ProfTotals::default(),
            threads: default_threads(),
        });
        Scan { tree: Arc::new(RwLock::new(tree)), ctx, root, started: Instant::now() }
    }

    pub fn tree(&self) -> &Arc<RwLock<Tree>> {
        &self.tree
    }

    /// The tree for reading, unless a writer keeps it longer than `max_wait`
    /// (the scanner holds the write lock for microseconds at a time, but its
    /// thread can be preempted while it does). A UI frame that gets `None`
    /// draws what it drew last time.
    pub fn try_read(&self, max_wait: Duration) -> Option<parking_lot::RwLockReadGuard<'_, Tree>> {
        self.tree.try_read_for(max_wait)
    }

    /// Shared scan state, for the modules that add to a scan afterwards.
    #[allow(dead_code)]
    pub(crate) fn ctx(&self) -> &Arc<Ctx> {
        &self.ctx
    }

    pub fn progress(&self) -> Progress {
        let s = &self.ctx.shared;
        let finished = s.finished.load(Ordering::Acquire);
        Progress {
            files: s.files.load(Ordering::Relaxed),
            dirs: s.dirs.load(Ordering::Relaxed),
            bytes: s.bytes.load(Ordering::Relaxed),
            allocated: s.allocated.load(Ordering::Relaxed),
            errors: s.errors.load(Ordering::Relaxed),
            elapsed: if finished {
                Duration::from_millis(s.elapsed_ms.load(Ordering::Relaxed))
            } else {
                self.started.elapsed()
            },
            finished,
            cancelled: s.cancelled.load(Ordering::Relaxed),
        }
    }

    pub fn is_finished(&self) -> bool {
        self.ctx.shared.finished.load(Ordering::Acquire)
    }

    /// Ask the scan to stop. The tree keeps what was found so far.
    pub fn cancel(&self) {
        self.ctx.shared.cancelled.store(true, Ordering::Relaxed);
    }

    /// Handle for dropping deleted nodes from a background thread.
    pub fn remover(&self) -> Remover {
        Remover { tree: self.tree.clone(), shared: self.ctx.shared.clone() }
    }

    /// Short name of the scanning backend in use, for the status bar.
    pub fn backend(&self) -> &'static str {
        // core-elevate hook
        #[cfg(windows)]
        if self.ctx.shared.mft.load(Ordering::Relaxed) {
            return ntfs_mft::NAME;
        }
        backend::NAME
    }

    /// Bytes in use on the volume that the scan did not find: directories
    /// that could not be read, filesystem metadata, shadow copies and the
    /// like. Only when the scan root is the root of a volume and the scan
    /// ran to the end; `None` otherwise. Reads the volume's free space, so
    /// call it when the scan finishes, not per frame.
    pub fn unaccounted_bytes(&self) -> Option<u64> {
        let s = &self.ctx.shared;
        if !s.finished.load(Ordering::Acquire) || s.cancelled.load(Ordering::Relaxed) {
            return None;
        }
        let used = crate::platform::volume_used_bytes(&self.root)?;
        Some(used.saturating_sub(s.allocated.load(Ordering::Relaxed)))
    }

    /// Where the time went, summed over the workers.
    pub fn profile(&self) -> ScanProfile {
        self.ctx.prof.snapshot(self.ctx.threads)
    }
}

/// Drops nodes that were deleted on disk, see [`Scan::remover`].
pub struct Remover {
    tree: Arc<RwLock<Tree>>,
    shared: Arc<Shared>,
}

impl Remover {
    /// `Tree::remove` plus the progress counters, so the totals shown
    /// anywhere agree. Only when `id` still names `path`; returns the node's
    /// parent then. Waits for the tree write lock.
    pub fn remove(&self, id: NodeId, path: &std::path::Path) -> Option<NodeId> {
        let mut t = self.tree.write();
        if (id.0 as usize) >= t.len() || t.is_removed(id) || t.path(id) != path {
            return None;
        }
        let n = t.get(id);
        let parent = n.parent?;
        let (files, dirs, size, allocated) = (n.files, n.dirs + (n.kind == NodeKind::Dir) as u64, n.size, n.allocated);
        t.remove(id);
        let s = &self.shared;
        s.files.fetch_sub(files, Ordering::Relaxed);
        s.dirs.fetch_sub(dirs, Ordering::Relaxed);
        s.bytes.fetch_sub(size, Ordering::Relaxed);
        s.allocated.fetch_sub(allocated, Ordering::Relaxed);
        Some(parent)
    }
}

impl Drop for Scan {
    fn drop(&mut self) {
        self.cancel();
    }
}
