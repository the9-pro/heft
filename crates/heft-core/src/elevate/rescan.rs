//! `Scan::rescan_denied`: list again every directory that failed, and merge
//! the results into the same tree. On Windows the listing goes through the
//! privileged path (the elevated helper, or this process when it is elevated
//! itself); elsewhere it is a plain second attempt, for after the user
//! granted access from outside (Full Disk Access on macOS).
//!
//! A directory that failed has no children yet (or a partial listing, which
//! is dropped first), so a fresh contiguous id range is reserved for it now
//! (`Ctx::reserve`) and filled by `Tree::apply` exactly as during the scan;
//! `apply` also adds the totals up the ancestor chain. The sub-directories
//! found are listed the same way, since what lies below a protected
//! directory is usually protected too.

#[cfg(windows)]
use super::client;
use crate::scan::privileged::{Lister, root_path};
use crate::scan::{Ctx, Listing, NativePath, StopOnPanic, guard_listing};
use crate::tree::{Added, F_ERROR, F_PENDING, F_REMOVED, K_DIR, Tree};
use crate::{NodeId, Scan};
use parking_lot::{Condvar, Mutex, RwLock};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

const NO_PARENT: u32 = u32::MAX;
/// Listing threads; the helper has as many connections.
const THREADS: usize = 4;
/// Entries written per write-lock hold, as in the scan itself.
const HOLD_ENTRIES: usize = 512;
/// Failed directories reset per write-lock hold.
const PREPARE_BATCH: usize = 64;

/// Directory, how to open it, and whether it is listed with the forked
/// context: its linked sub-directories were seen in the dropped partial listing.
type Job = (NodeId, NativePath, bool);

/// False when nothing was started.
pub(crate) fn start(scan: &Scan) -> bool {
    if cfg!(windows) && !super::active() {
        return false;
    }
    let (tree, ctx) = (scan.tree().clone(), scan.ctx().clone());
    let shared = ctx.shared.clone();
    // One pass at a time, and only once the scan itself is over.
    {
        let mut pass = shared.pass.lock();
        if !shared.finished.swap(false, Ordering::AcqRel) {
            return false;
        }
        *pass = Some(Instant::now());
    }
    // A cancelled scan left its unlisted directories marked as failed: they are picked up as well.
    shared.cancelled.store(false, Ordering::Relaxed);
    std::thread::Builder::new()
        .name("heft-rescan".into())
        .spawn(move || {
            let done = catch_unwind(AssertUnwindSafe(|| {
                let jobs = prepare(&tree, &ctx);
                if !jobs.is_empty() {
                    run(jobs, &tree, &ctx);
                }
                // Even without jobs: a scan stopped at its very end left names to settle.
                ctx.settle_links(&tree);
            }));
            if done.is_err() {
                shared.cancelled.store(true, Ordering::Relaxed);
            }
            if shared.cancelled.load(Ordering::Relaxed) {
                // Still not read, so they count as failed: the status bar offers to go on.
                shared.errors.fetch_add(Tree::mark_unlisted(&tree), Ordering::Relaxed);
            }
            {
                let mut pass = shared.pass.lock();
                let took = pass.take().map_or(0, |since| since.elapsed().as_millis() as u64);
                shared.elapsed_ms.fetch_add(took, Ordering::Relaxed);
                shared.finished.store(true, Ordering::Release);
            }
            tree.write().generation += 1;
        })
        .expect("spawn rescan thread");
    true
}

/// How to open a directory of the tree. From the names as they are: a Win32
/// path would lose a trailing dot or space and open the neighbour.
#[cfg(windows)]
fn dir_path(t: &Tree, id: NodeId, ctx: &Ctx) -> NativePath {
    let NativePath::Path(root) = &ctx.root else { return root_path(&t.path(id)) };
    let mut path = root.clone();
    for name in t.names_to(id) {
        if path.last() != Some(&(b'\\' as u16)) {
            path.push(b'\\' as u16);
        }
        path.extend(name.encode_utf16());
    }
    NativePath::Path(path)
}

#[cfg(not(windows))]
fn dir_path(t: &Tree, id: NodeId, _: &Ctx) -> NativePath {
    root_path(&t.path(id))
}

/// A name the tree could not keep exactly: look the real one up, or open
/// nothing rather than a neighbour that is really called so.
#[cfg(windows)]
fn find_lost_name(path: &mut NativePath) {
    use std::os::windows::ffi::{OsStrExt, OsStringExt};
    let NativePath::Path(p) = path else { return };
    if !p.contains(&0xFFFD) {
        return;
    }
    // `\??\C:\...` and `\\?\C:\...` differ in the second character.
    p[1] = b'\\' as u16;
    let real = crate::platform::names::exact(std::ffi::OsString::from_wide(p).as_ref());
    *p = real.map(|r| r.as_os_str().encode_wide().collect()).unwrap_or_default();
    if let Some(c) = p.get_mut(1) {
        *c = b'?' as u16;
    }
}

/// Turn every failed directory back into a pending one and return the jobs.
/// The failed ones are found under a read lock; the tree is then changed a
/// few directories per write hold, so the UI never waits for the whole pass.
fn prepare(tree: &RwLock<Tree>, ctx: &Ctx) -> Vec<Job> {
    let shared = &ctx.shared;
    let failed: Vec<u32> = {
        let t = tree.read();
        t.nodes
            .chunks()
            .flat_map(|(base, nodes)| {
                nodes
                    .iter()
                    .enumerate()
                    .filter(|(_, n)| n.kind == K_DIR && n.flags & F_ERROR != 0 && n.flags & F_REMOVED == 0)
                    .map(move |(i, _)| base + i as u32)
            })
            .collect()
    };
    let mut jobs = Vec::with_capacity(failed.len());
    // Ascending ids: a parent always comes before anything below it.
    for batch in failed.chunks(PREPARE_BATCH) {
        let mut t = tree.write();
        for &id in batch {
            if t.nodes[id as usize].flags & F_REMOVED != 0 {
                // Was part of a partial listing dropped just now; its parent is listed again.
                continue;
            }
            // A listing that broke off midway: drop what it brought, it is read again in full.
            let partial = t.nodes[id as usize].range_len != 0;
            for child in t.children(NodeId(id)) {
                let n = t.nodes[child.0 as usize];
                shared.files.fetch_sub(n.files as u64, Ordering::Relaxed);
                shared.dirs.fetch_sub(n.dirs as u64 + (n.kind == K_DIR) as u64, Ordering::Relaxed);
                shared.bytes.fetch_sub(n.size, Ordering::Relaxed);
                shared.allocated.fetch_sub(n.allocated, Ordering::Relaxed);
                t.remove(child);
            }
            let n = &mut t.nodes[id as usize];
            n.flags = (n.flags & !F_ERROR) | F_PENDING;
            n.first_child = 0;
            n.range_len = 0;
            n.live = 0;
            let mut cur = id;
            while cur != NO_PARENT {
                let p = &mut t.nodes[cur as usize];
                p.unfinished += 1;
                cur = p.parent;
            }
            jobs.push((NodeId(id), dir_path(&t, NodeId(id), ctx), partial));
        }
        t.generation += 1;
    }
    #[cfg(windows)]
    for (_, path, _) in &mut jobs {
        find_lost_name(path);
    }
    // Every failure is being retried; the ones that fail again are counted again.
    shared.errors.store(0, Ordering::Relaxed);
    jobs
}

struct Work {
    jobs: Vec<Job>,
    /// Jobs queued or being listed.
    outstanding: usize,
}

fn run(jobs: Vec<Job>, tree: &RwLock<Tree>, ctx: &Ctx) {
    let shared = &ctx.shared;
    // Through the helper when there is one; otherwise this process lists itself.
    #[cfg(windows)]
    let remote = client::connected();
    #[cfg(windows)]
    if !remote {
        super::win::enable_backup_privilege();
    }
    let fresh_ctx = ctx.fork();
    let work = Mutex::new(Work { outstanding: jobs.len(), jobs });
    let cv = Condvar::new();
    std::thread::scope(|s| {
        for _ in 0..THREADS {
            s.spawn(|| {
                let _guard = StopOnPanic(shared);
                let (mut own, mut fresh_lister): (Option<Lister>, Option<Lister>) = (None, None);
                loop {
                    let (dir, path, fresh) = {
                        let mut w = work.lock();
                        loop {
                            if w.outstanding == 0 || ctx.cancelled() {
                                cv.notify_all();
                                return;
                            }
                            if let Some(job) = w.jobs.pop() {
                                break job;
                            }
                            cv.wait_for(&mut w, Duration::from_millis(50));
                        }
                    };
                    let listing = guard_listing(|listing| {
                        #[cfg(windows)]
                        if remote {
                            match client::list_dir(ctx, &path) {
                                Ok(l) => *listing = l,
                                // The helper went away.
                                Err(_) => listing.error = true,
                            }
                        }
                        #[cfg(not(windows))]
                        let remote = false;
                        if !remote {
                            let (lister, lctx) = if fresh { (&mut fresh_lister, &fresh_ctx) } else { (&mut own, ctx) };
                            lister.get_or_insert_with(|| Lister::new(lctx)).list(&path, lctx, listing);
                        }
                    });
                    let mut listing = listing.unwrap_or_else(|| {
                        (own, fresh_lister) = (None, None);
                        Listing { error: true, ..Default::default() }
                    });
                    let n = listing.entries.len();
                    let first = ctx.reserve(n);
                    ctx.claim_links(first, &mut listing);
                    let mut added = Added::default();
                    // The directory node exists: its parent was applied before this job was queued.
                    let mut at = 0;
                    loop {
                        let end = (at + HOLD_ENTRIES).min(n);
                        tree.write().apply(dir, first, &listing, at..end, &mut added);
                        at = end;
                        if at >= n {
                            break;
                        }
                    }
                    shared.files.fetch_add(added.files, Ordering::Relaxed);
                    shared.dirs.fetch_add(added.dirs, Ordering::Relaxed);
                    shared.bytes.fetch_add(added.size, Ordering::Relaxed);
                    shared.allocated.fetch_add(added.allocated, Ordering::Relaxed);
                    shared.errors.fetch_add(added.errors, Ordering::Relaxed);
                    let mut w = work.lock();
                    w.outstanding += listing.subdirs.len();
                    w.outstanding -= 1;
                    w.jobs.extend(listing.subdirs.into_iter().map(|(idx, p)| (NodeId(first + idx), p, fresh)));
                    drop(w);
                    cv.notify_all();
                }
            });
        }
    });
}
