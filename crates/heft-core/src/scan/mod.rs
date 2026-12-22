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
use links::{Dup, NO_ID};
pub(crate) use listing::{Listing, guard_listing};
use parking_lot::{Mutex, RwLock};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

mod links;
mod listing;
mod prof;
mod settle;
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

#[derive(Default)]
pub(crate) struct Shared {
    pub files: AtomicU64,
    pub dirs: AtomicU64,
    pub bytes: AtomicU64,
    pub allocated: AtomicU64,
    pub errors: AtomicU64,
    pub finished: AtomicBool,
    pub cancelled: AtomicBool,
    /// A listing thread died: what it held will never reach the tree.
    pub broken: AtomicBool,
    pub elapsed_ms: AtomicU64,
    /// Unix milliseconds of the end of the scan: `Instant` stands still while a laptop sleeps, so
    /// this cannot be worked out later.
    pub ended_ms: AtomicU64,
    /// When the pass that reads denied directories again began. `finished`
    /// changes together with it, under this lock.
    pub pass: Mutex<Option<Instant>>,
    /// See `Progress::system_volumes`.
    pub system_volumes: AtomicU64,
    /// core-elevate: the scan was served by the MFT backend.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub mft: AtomicBool,
}

/// Held by a listing thread. When the thread panics, the scan ends as a
/// stopped one: the others would wait for its share of the work for ever.
pub(crate) struct StopOnPanic<'a>(pub &'a Shared);

impl Drop for StopOnPanic<'_> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            self.0.broken.store(true, Ordering::Relaxed);
            self.0.cancelled.store(true, Ordering::Relaxed);
        }
    }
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
    /// DFS links entered so far, on a network root.
    #[cfg(windows)]
    dfs: Mutex<Vec<Vec<u16>>>,
    /// Where every file was seen first.
    links: links::Links,
    /// Next free node id; the root is 0.
    next_id: AtomicU32,
    pub prof: prof::ProfTotals,
    pub threads: usize,
}

impl Ctx {
    pub fn cancelled(&self) -> bool {
        self.shared.cancelled.load(Ordering::Relaxed)
    }

    /// A listing got its node ids (`first` is entry 0): files seen before
    /// under another name count 0 bytes here. `settle::links` decides in the
    /// end which name has the size.
    pub(crate) fn claim_links(&self, first: u32, l: &mut Listing) {
        let dense = self.dense_ids();
        let mut dups = Vec::new();
        for (i, e) in l.entries.iter_mut().enumerate().filter(|(_, e)| e.id != NO_ID) {
            let node = first + i as u32;
            if let Some(first) = self.links.claim(e.id, dense, node) {
                dups.push(Dup { id: e.id, first, node, size: e.size, allocated: e.allocated });
                (e.size, e.allocated) = (0, 0);
            }
        }
        if !dups.is_empty() {
            self.prof.dup_links.fetch_add(dups.len() as u64, Ordering::Relaxed);
            self.prof.dup_bytes.fetch_add(dups.iter().map(|d| d.allocated).sum(), Ordering::Relaxed);
            self.links.add_dups(dups);
        }
    }

    /// Files with several names seen since the last call get their size at one fixed name.
    pub(crate) fn settle_links(&self, tree: &RwLock<Tree>) {
        settle::links(self, tree);
    }

    /// File ids are MFT record numbers.
    fn dense_ids(&self) -> bool {
        #[cfg(windows)]
        return self.local_ntfs();
        #[cfg(not(windows))]
        false
    }

    #[cfg(windows)]
    pub fn local_ntfs(&self) -> bool {
        self.local_ntfs.load(Ordering::Relaxed)
    }

    fn new(shared: Arc<Shared>, root: NativePath, next_id: u32, threads: usize) -> Ctx {
        Ctx {
            shared,
            root,
            cross_filesystems: false,
            root_is_slash: false,
            #[cfg(windows)]
            local_ntfs: AtomicBool::new(false),
            #[cfg(windows)]
            dfs: Mutex::new(Vec::new()),
            links: links::Links::new(),
            next_id: AtomicU32::new(next_id),
            prof: prof::ProfTotals::default(),
            threads,
        }
    }

    /// The same scan without what was seen so far, for listing directories a
    /// second time: linked directories below them (macOS) would be taken for
    /// repeated ones. Node ids and files are still claimed at the original.
    pub(crate) fn fork(&self) -> Ctx {
        Ctx {
            cross_filesystems: self.cross_filesystems,
            root_is_slash: self.root_is_slash,
            #[cfg(windows)]
            local_ntfs: AtomicBool::new(self.local_ntfs()),
            ..Ctx::new(self.shared.clone(), self.root.clone(), 0, self.threads)
        }
    }

    /// core-elevate hook: a context outside any scan, for listing in the
    /// elevated helper (`root` anchors opens by file id) and for tests.
    #[cfg(windows)]
    pub(crate) fn detached(root: NativePath, local_ntfs: bool) -> Ctx {
        Ctx { local_ntfs: AtomicBool::new(local_ntfs), ..Ctx::new(Arc::default(), root, 1, 1) }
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

/// List the whole tree on `threads` threads, this one included, so a thread
/// that cannot be started only makes the scan slower.
fn walk(threads: usize, ctx: &Ctx, queue: &worker::Queue, tree: &RwLock<Tree>) {
    std::thread::scope(|s| {
        for i in 1..threads {
            let _ = std::thread::Builder::new().name(format!("heft-scan-{i}")).spawn_scoped(s, move || worker::run(i, ctx, queue, tree));
        }
        if threads > 0 {
            worker::run(0, ctx, queue, tree);
        }
    });
}

#[cfg_attr(not(target_os = "macos"), allow(unused_variables))]
fn system_volumes(ctx: &Ctx) -> u64 {
    #[cfg(target_os = "macos")]
    if ctx.root_is_slash {
        return backend::system_volumes_used();
    }
    0
}

impl Scan {
    /// Start scanning `root` on background threads and return at once. Does
    /// no filesystem I/O on the calling thread: a sleeping disk or a dead
    /// network share stalls the scan thread, not the caller.
    pub fn start(root: impl Into<PathBuf>, options: ScanOptions) -> Scan {
        let root: PathBuf = root.into();
        let tree = Arc::new(RwLock::new(Tree::new(root.clone())));
        let started = Instant::now();
        let threads = options.threads.unwrap_or_else(default_threads).max(1);
        let ctx = Arc::new(Ctx {
            cross_filesystems: options.cross_filesystems,
            root_is_slash: root.as_os_str() == "/",
            ..Ctx::new(Arc::default(), backend::root_path(&root), 1, threads)
        });
        let queue = Arc::new(worker::Queue::new(threads, worker::Job { dir: NodeId(0), path: backend::root_path(&root) }));
        let (t, c) = (tree.clone(), ctx.clone());
        #[cfg(windows)]
        let volume_root = root.clone();
        std::thread::Builder::new()
            .name("heft-scan".into())
            .spawn(move || {
                let s = &c.shared;
                let done = catch_unwind(AssertUnwindSafe(|| {
                    #[cfg(windows)]
                    c.local_ntfs.store(backend::local_ntfs(&volume_root), Ordering::Relaxed);
                    // core-elevate hook: read the MFT instead of walking when that is possible.
                    #[cfg(windows)]
                    let threads = if ntfs_mft::try_scan(&c, &t) { 0 } else { threads };
                    walk(threads, &c, &queue, &t);
                    c.settle_links(&t);
                    #[cfg(windows)]
                    settle::open_files(&c, &t);
                    s.system_volumes.store(system_volumes(&c), Ordering::Relaxed);
                }));
                if done.is_err() {
                    // Incomplete, so it must not pass for a finished scan.
                    s.cancelled.store(true, Ordering::Relaxed);
                }
                if s.cancelled.load(Ordering::Relaxed) {
                    Tree::mark_unlisted(&t);
                }
                s.elapsed_ms.store(started.elapsed().as_millis() as u64, Ordering::Relaxed);
                let ended = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64);
                s.ended_ms.store(ended, Ordering::Relaxed);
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
            elapsed_ms: AtomicU64::new(meta.scan_ms),
            ended_ms: AtomicU64::new(meta.taken.saturating_mul(1000)),
            ..Default::default()
        });
        let ctx = Ctx {
            root_is_slash: root.as_os_str() == "/",
            #[cfg(windows)]
            local_ntfs: AtomicBool::new(backend::local_ntfs(&root)),
            ..Ctx::new(shared, backend::root_path(&root), tree.len() as u32, default_threads())
        };
        ctx.shared.system_volumes.store(system_volumes(&ctx), Ordering::Relaxed);
        let ctx = Arc::new(ctx);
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
        // Under the lock, so the end of a second pass is seen as a whole.
        let pass = s.pass.lock();
        let finished = s.finished.load(Ordering::Acquire);
        let listed = Duration::from_millis(s.elapsed_ms.load(Ordering::Relaxed));
        Progress {
            files: s.files.load(Ordering::Relaxed),
            dirs: s.dirs.load(Ordering::Relaxed),
            bytes: s.bytes.load(Ordering::Relaxed),
            allocated: s.allocated.load(Ordering::Relaxed),
            errors: s.errors.load(Ordering::Relaxed),
            system_volumes: s.system_volumes.load(Ordering::Relaxed),
            elapsed: match *pass {
                Some(since) => listed + since.elapsed(),
                None if finished => listed,
                None => self.started.elapsed(),
            },
            finished,
            cancelled: s.cancelled.load(Ordering::Relaxed),
        }
    }

    pub fn is_finished(&self) -> bool {
        self.ctx.shared.finished.load(Ordering::Acquire)
    }

    /// When the finished scan ended.
    pub fn ended(&self) -> SystemTime {
        UNIX_EPOCH + Duration::from_millis(self.ctx.shared.ended_ms.load(Ordering::Relaxed))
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
