//! Where the scan time goes. Workers count locally and add their numbers to
//! the shared totals when they flush, so the cost is a few clock reads per
//! directory.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// Counters a lister keeps for itself between flushes.
#[derive(Default)]
pub(crate) struct ListerProf {
    pub open_ns: u64,
    pub close_ns: u64,
    pub query_ns: u64,
    pub parse_ns: u64,
    pub queries: u64,
}

#[derive(Default)]
pub(crate) struct ProfTotals {
    pub open_ns: AtomicU64,
    pub close_ns: AtomicU64,
    pub query_ns: AtomicU64,
    pub parse_ns: AtomicU64,
    pub queries: AtomicU64,
    pub lock_wait_ns: AtomicU64,
    pub lock_hold_ns: AtomicU64,
    pub lock_hold_max_ns: AtomicU64,
    pub locks: AtomicU64,
    pub idle_ns: AtomicU64,
    pub steals: AtomicU64,
    pub deferred: AtomicU64,
    pub dup_links: AtomicU64,
    pub dup_bytes: AtomicU64,
}

/// Scan timing summed over all worker threads (so the sums can exceed the
/// wall time by the thread count). For diagnostics and benchmarks.
#[derive(Clone, Debug, Default)]
pub struct ScanProfile {
    pub threads: usize,
    /// Opening directories.
    pub open: Duration,
    /// Closing directory handles.
    pub close: Duration,
    /// Directory listing system calls.
    pub query: Duration,
    /// Decoding listing buffers, hard-link bookkeeping included.
    pub parse: Duration,
    pub queries: u64,
    /// Waiting for the tree write lock.
    pub lock_wait: Duration,
    /// Holding the tree write lock, total and longest single hold.
    pub lock_hold: Duration,
    pub lock_hold_max: Duration,
    pub locks: u64,
    /// Workers with nothing to list.
    pub idle: Duration,
    pub steals: u64,
    /// Listings that had to wait for their parent's listing to be applied.
    pub deferred: u64,
    /// Further hard links of files already counted, and the allocated bytes
    /// they would have added.
    pub dup_links: u64,
    pub dup_bytes: u64,
}

impl ProfTotals {
    pub fn add_lister(&self, p: &mut ListerProf) {
        self.open_ns.fetch_add(p.open_ns, Ordering::Relaxed);
        self.close_ns.fetch_add(p.close_ns, Ordering::Relaxed);
        self.query_ns.fetch_add(p.query_ns, Ordering::Relaxed);
        self.parse_ns.fetch_add(p.parse_ns, Ordering::Relaxed);
        self.queries.fetch_add(p.queries, Ordering::Relaxed);
        *p = ListerProf::default();
    }

    pub fn snapshot(&self, threads: usize) -> ScanProfile {
        let ns = |a: &AtomicU64| Duration::from_nanos(a.load(Ordering::Relaxed));
        ScanProfile {
            threads,
            open: ns(&self.open_ns),
            close: ns(&self.close_ns),
            query: ns(&self.query_ns),
            parse: ns(&self.parse_ns),
            queries: self.queries.load(Ordering::Relaxed),
            lock_wait: ns(&self.lock_wait_ns),
            lock_hold: ns(&self.lock_hold_ns),
            lock_hold_max: ns(&self.lock_hold_max_ns),
            locks: self.locks.load(Ordering::Relaxed),
            idle: ns(&self.idle_ns),
            steals: self.steals.load(Ordering::Relaxed),
            deferred: self.deferred.load(Ordering::Relaxed),
            dup_links: self.dup_links.load(Ordering::Relaxed),
            dup_bytes: self.dup_bytes.load(Ordering::Relaxed),
        }
    }
}
