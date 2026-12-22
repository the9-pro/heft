//! Job queues and the worker loop.
//!
//! Each worker owns a deque: it pushes the subdirectories of the directory
//! it just listed and pops the newest (depth-first, so the filesystem's
//! caches stay hot and the frontier stays small). A worker with nothing to do
//! steals the oldest jobs of another one, which are the biggest subtrees.
//!
//! Listings are applied to the tree in batches. A listing can be ready
//! before the listing of its parent directory has been applied by another
//! worker; it then stays pending until the directory's node exists.

use super::{Ctx, Listing, NativePath, StopOnPanic, backend, guard_listing};
use crate::NodeId;
use crate::tree::{Added, Applied, Tree};
use parking_lot::{Condvar, Mutex, RwLock, RwLockWriteGuard};
use std::collections::VecDeque;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

/// Flush local results after this many entries...
const FLUSH_ENTRIES: usize = 1024;
/// ...or when the oldest unflushed listing is this old.
const FLUSH_AGE: Duration = Duration::from_millis(15);
/// Entries written per write-lock hold (about 15 microseconds): short
/// enough that a UI thread asking for the read lock gets it at once.
const HOLD_ENTRIES: usize = 512;
/// Most jobs taken by one steal.
const STEAL_MAX: usize = 16;

pub(crate) struct Job {
    pub dir: NodeId,
    pub path: NativePath,
}

pub(crate) struct Queue {
    locals: Vec<Mutex<VecDeque<Job>>>,
    /// Jobs queued or being listed.
    outstanding: AtomicUsize,
    sleepers: AtomicUsize,
    gate: Mutex<()>,
    cv: Condvar,
}

impl Queue {
    pub fn new(workers: usize, root: Job) -> Self {
        let locals: Vec<_> = (0..workers).map(|_| Mutex::new(VecDeque::new())).collect();
        locals[0].lock().push_back(root);
        Queue { locals, outstanding: AtomicUsize::new(1), sleepers: AtomicUsize::new(0), gate: Mutex::new(()), cv: Condvar::new() }
    }

    fn pop(&self, me: usize) -> Option<Job> {
        self.locals[me].lock().pop_back()
    }

    /// Take the oldest jobs of another worker: one to run now, the rest
    /// onto our own deque.
    fn steal(&self, me: usize) -> Option<Job> {
        let n = self.locals.len();
        for k in 1..n {
            let mut victim = self.locals[(me + k) % n].lock();
            let take = victim.len().div_ceil(2).min(STEAL_MAX);
            if take == 0 {
                continue;
            }
            let mut taken: Vec<Job> = victim.drain(..take).collect();
            drop(victim);
            let first = taken.remove(0);
            if !taken.is_empty() {
                // Oldest last, so the next pop continues with the second oldest.
                self.locals[me].lock().extend(taken.into_iter().rev());
            }
            return Some(first);
        }
        None
    }

    fn push(&self, me: usize, jobs: impl Iterator<Item = Job>, count: usize) {
        self.outstanding.fetch_add(count, Ordering::AcqRel);
        self.locals[me].lock().extend(jobs);
        let sleepers = self.sleepers.load(Ordering::Relaxed);
        if sleepers > 0 {
            if count > 1 {
                self.cv.notify_all();
            } else {
                self.cv.notify_one();
            }
        }
    }

    /// One job fully listed (its subdirectories are queued already).
    fn done(&self) {
        if self.outstanding.fetch_sub(1, Ordering::AcqRel) == 1 {
            self.cv.notify_all();
        }
    }

    fn finished(&self) -> bool {
        self.outstanding.load(Ordering::Acquire) == 0
    }

    /// Sleep until jobs may be available; at most a millisecond, so a missed
    /// wake-up costs nothing noticeable.
    fn park(&self) {
        let mut g = self.gate.lock();
        self.sleepers.fetch_add(1, Ordering::Relaxed);
        if !self.finished() {
            self.cv.wait_for(&mut g, Duration::from_millis(1));
        }
        self.sleepers.fetch_sub(1, Ordering::Relaxed);
    }
}

/// A listing waiting to be applied: directory, id reserved for entry 0.
type Pending = (NodeId, u32, Listing);

pub(crate) fn run(me: usize, ctx: &Ctx, queue: &Queue, tree: &RwLock<Tree>) {
    let _guard = StopOnPanic(&ctx.shared);
    let mut lister = backend::Lister::new(ctx);
    let mut pending: Vec<Pending> = Vec::new();
    let mut pending_entries = 0usize;
    let mut oldest = Instant::now();
    let (mut idle_ns, mut steals) = (0u64, 0u64);
    while !ctx.cancelled() {
        let job = queue.pop(me).or_else(|| {
            let j = queue.steal(me);
            steals += j.is_some() as u64;
            j
        });
        let Some(job) = job else {
            if !pending.is_empty() {
                flush(ctx, tree, &mut pending);
                pending_entries = 0;
                ctx.prof.add_lister(&mut lister.prof);
            }
            if queue.finished() {
                break;
            }
            let t = Instant::now();
            queue.park();
            idle_ns += t.elapsed().as_nanos() as u64;
            continue;
        };
        if pending.is_empty() {
            oldest = Instant::now();
        }
        let listing = guard_listing(|listing| {
            lister.list(&job.path, ctx, listing);
            // core-elevate hook: a directory this process may not read is listed by the elevated helper.
            #[cfg(windows)]
            if listing.error && listing.entries.is_empty() && crate::elevate::helper_connected() {
                crate::elevate::relist(ctx, &job.path, listing);
            }
        });
        let mut listing = listing.unwrap_or_else(|| {
            lister = backend::Lister::new(ctx);
            Listing { error: true, ..Default::default() }
        });
        let first = ctx.reserve(listing.entries.len());
        ctx.claim_links(first, &mut listing);
        let subdirs = std::mem::take(&mut listing.subdirs);
        if !subdirs.is_empty() {
            let count = subdirs.len();
            // Reversed, so the pop order is the listing order.
            queue.push(me, subdirs.into_iter().rev().map(|(idx, path)| Job { dir: NodeId(first + idx), path }), count);
        }
        queue.done();
        pending_entries += listing.entries.len() + 1;
        pending.push((job.dir, first, listing));
        if pending_entries >= FLUSH_ENTRIES || oldest.elapsed() >= FLUSH_AGE {
            flush(ctx, tree, &mut pending);
            // Listings left waiting for their parent ride along with the next batch.
            pending_entries = 0;
            oldest = Instant::now();
            ctx.prof.add_lister(&mut lister.prof);
        }
    }
    // Listings still waiting for a parent that another worker is about to apply.
    while !pending.is_empty() {
        if flush(ctx, tree, &mut pending) == 0 {
            if ctx.shared.broken.load(Ordering::Relaxed) {
                // The parent's listing is lost with the thread that had it.
                break;
            }
            std::thread::sleep(Duration::from_micros(200));
        }
    }
    ctx.prof.add_lister(&mut lister.prof);
    ctx.prof.idle_ns.fetch_add(idle_ns, Ordering::Relaxed);
    ctx.prof.steals.fetch_add(steals, Ordering::Relaxed);
    queue.cv.notify_all();
}

/// The tree write lock with its hold time measured.
struct Held<'a> {
    guard: RwLockWriteGuard<'a, Tree>,
    since: Instant,
    entries: usize,
}

struct LockStats {
    wait_ns: u64,
    hold_ns: u64,
    max_ns: u64,
    locks: u64,
}

fn release(held: &mut Option<Held>, st: &mut LockStats) {
    if let Some(h) = held.take() {
        drop(h.guard);
        let ns = h.since.elapsed().as_nanos() as u64;
        st.hold_ns += ns;
        st.max_ns = st.max_ns.max(ns);
        st.locks += 1;
    }
}

/// Apply what can be applied; listings whose directory is not in the tree
/// yet stay in `pending`. Returns how many listings were applied.
fn flush(ctx: &Ctx, tree: &RwLock<Tree>, pending: &mut Vec<Pending>) -> usize {
    let mut st = LockStats { wait_ns: 0, hold_ns: 0, max_ns: 0, locks: 0 };
    let mut total = Added::default();
    let mut held: Option<Held> = None;
    let before = pending.len();
    pending.retain(|(dir, first, listing)| {
        let n = listing.entries.len();
        let mut start = 0;
        loop {
            let h = held.get_or_insert_with(|| {
                let t = Instant::now();
                let guard = tree.write();
                let since = Instant::now();
                st.wait_ns += (since - t).as_nanos() as u64;
                Held { guard, since, entries: 0 }
            });
            let end = (start + HOLD_ENTRIES.saturating_sub(h.entries).max(64)).min(n);
            if h.guard.apply(*dir, *first, listing, start..end, &mut total) == Applied::NotReady {
                return true;
            }
            h.entries += end - start + 4;
            if h.entries >= HOLD_ENTRIES {
                release(&mut held, &mut st);
            }
            start = end;
            if start >= n {
                return false;
            }
        }
    });
    release(&mut held, &mut st);
    let applied = before - pending.len();
    let s = &ctx.shared;
    s.files.fetch_add(total.files, Ordering::Relaxed);
    s.dirs.fetch_add(total.dirs, Ordering::Relaxed);
    s.bytes.fetch_add(total.size, Ordering::Relaxed);
    s.allocated.fetch_add(total.allocated, Ordering::Relaxed);
    s.errors.fetch_add(total.errors, Ordering::Relaxed);
    let p = &ctx.prof;
    p.lock_wait_ns.fetch_add(st.wait_ns, Ordering::Relaxed);
    p.lock_hold_ns.fetch_add(st.hold_ns, Ordering::Relaxed);
    p.lock_hold_max_ns.fetch_max(st.max_ns, Ordering::Relaxed);
    p.locks.fetch_add(st.locks, Ordering::Relaxed);
    p.deferred.fetch_add(pending.len() as u64, Ordering::Relaxed);
    applied
}
