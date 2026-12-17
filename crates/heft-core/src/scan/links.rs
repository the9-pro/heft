//! "Seen before" set for hard-link accounting: the first link of a file keeps
//! its size, later ones count zero.
//!
//! NTFS file ids are MFT record numbers (low 48 bits; the high 16 are a reuse
//! counter), so they are dense: one bit per record in lazily allocated 128 KB
//! pages is about 1 MB for a volume with 8 million records, lock-free. Any
//! other id (ReFS, network shares, inodes on unix) goes to a hash set split
//! into shards, so the workers do not queue on one mutex.

use parking_lot::Mutex;
use std::collections::HashSet;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

const PAGE_BITS: u64 = 1 << 20;
/// 4096 pages cover record numbers below 2^32.
const PAGES: usize = 4096;

pub(crate) struct Links {
    pages: Box<[OnceLock<Box<[AtomicU64]>>]>,
    sparse: Box<[Mutex<HashSet<(u64, u64)>>]>,
}

const SHARDS: usize = 64;

impl Links {
    pub fn new() -> Self {
        Links { pages: (0..PAGES).map(|_| OnceLock::new()).collect(), sparse: (0..SHARDS).map(|_| Mutex::new(HashSet::new())).collect() }
    }

    /// True the first time `index` is seen. For dense small numbers only.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub fn first_dense(&self, index: u64) -> bool {
        let page = (index / PAGE_BITS) as usize;
        if page >= PAGES {
            return self.first_sparse(index, 0);
        }
        let words = self.pages[page].get_or_init(|| (0..PAGE_BITS / 64).map(|_| AtomicU64::new(0)).collect());
        let bit = index % PAGE_BITS;
        let mask = 1u64 << (bit % 64);
        words[(bit / 64) as usize].fetch_or(mask, Ordering::Relaxed) & mask == 0
    }

    /// True the first time the pair is seen.
    pub fn first_sparse(&self, a: u64, b: u64) -> bool {
        let h = (a ^ b.rotate_left(32)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        self.sparse[(h >> 58) as usize].lock().insert((a, b))
    }
}
