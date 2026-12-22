//! Which node a file was first seen at, for hard-link accounting: during the
//! walk the first name keeps the size and later ones count zero. Which one is
//! first depends on thread timing, so the later names are written down and
//! `settle` gives every size a fixed owner once the walk is over.
//!
//! NTFS file ids are MFT record numbers (low 48 bits; the high 16 are a reuse
//! counter), so they are dense: 8 bytes per record in lazily allocated 8 MB
//! pages are about 64 MB for a volume with 8 million records, lock-free. Any
//! other id (ReFS, network shares, inodes on unix) goes to a hash map split
//! into shards, so the workers do not queue on one mutex.

use parking_lot::Mutex;
use std::collections::HashMap;
#[cfg(target_os = "macos")]
use std::collections::HashSet;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};

/// Identity of a file: 128-bit file id, or device and inode.
pub(crate) type FileId = (u64, u64);
/// The file cannot be recognised under another name (or is known to have none).
pub(crate) const NO_ID: FileId = (0, 0);

const PAGE_IDS: u64 = 1 << 20;
/// 4096 pages cover record numbers below 2^32.
const PAGES: usize = 4096;
const SHARDS: usize = 64;

/// A further name of a file that was counted already.
pub(crate) struct Dup {
    pub id: FileId,
    /// Node of the name seen before, and of this one.
    pub first: u32,
    pub node: u32,
    /// Sizes as listed under this name.
    pub size: u64,
    pub allocated: u64,
}

pub(crate) struct Links {
    /// Node id (low half) and reuse counter (high half) by record number;
    /// 0 = not seen (node 0 is the scan root, never a file).
    pages: Box<[OnceLock<Box<[AtomicU64]>>]>,
    sparse: Box<[Mutex<HashMap<FileId, u32>>]>,
    dups: Mutex<Vec<Dup>>,
    /// Directories with several hard links (HFS+ Time Machine backups).
    #[cfg(target_os = "macos")]
    dirs: Mutex<HashSet<FileId>>,
}

/// Whether `slot` belongs to the file whose record is in its `reuse`-th use.
/// The counter tells a file from a deleted one that had the same record
/// before; the MFT reader does not pass it on and gives 0, which fits any.
fn same_file(slot: u64, reuse: u64) -> bool {
    let known = slot >> 32;
    slot != 0 && (known == reuse || known == 0 || reuse == 0)
}

impl Links {
    pub fn new() -> Self {
        Links {
            pages: (0..PAGES).map(|_| OnceLock::new()).collect(),
            sparse: (0..SHARDS).map(|_| Mutex::new(HashMap::new())).collect(),
            dups: Mutex::new(Vec::new()),
            #[cfg(target_os = "macos")]
            dirs: Mutex::new(HashSet::new()),
        }
    }

    /// Slot of an id that is a small dense number.
    fn slot(&self, id: FileId, dense: bool) -> Option<&AtomicU64> {
        let index = id.0 & 0x0000_FFFF_FFFF_FFFF;
        let page = (index / PAGE_IDS) as usize;
        if !dense || id.1 != 0 || page >= PAGES {
            return None;
        }
        // Zeroed pages are not touched until used; all-zero bytes are valid atomics.
        let ids = self.pages[page].get_or_init(|| unsafe { Box::<[AtomicU64]>::new_zeroed_slice(PAGE_IDS as usize).assume_init() });
        Some(&ids[(index % PAGE_IDS) as usize])
    }

    fn shard(&self, id: FileId) -> &Mutex<HashMap<FileId, u32>> {
        let h = (id.0 ^ id.1.rotate_left(32)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        &self.sparse[(h >> 58) as usize]
    }

    /// Register `node` as a name of file `id`. The node the file was seen at
    /// before, or None when this is the first name.
    pub fn claim(&self, id: FileId, dense: bool, node: u32) -> Option<u32> {
        if let Some(slot) = self.slot(id, dense) {
            let reuse = id.0 >> 48;
            let claimed = slot.try_update(Ordering::Relaxed, Ordering::Relaxed, |s| (!same_file(s, reuse)).then_some(reuse << 32 | node as u64));
            return claimed.err().map(|s| s as u32);
        }
        match self.shard(id).lock().entry(id) {
            std::collections::hash_map::Entry::Occupied(e) => Some(*e.get()),
            std::collections::hash_map::Entry::Vacant(e) => {
                e.insert(node);
                None
            }
        }
    }

    /// The size of file `id` is at `node` from now on.
    pub fn set_owner(&self, id: FileId, dense: bool, node: u32) {
        if let Some(slot) = self.slot(id, dense) {
            let reuse = id.0 >> 48;
            // A newer file may have the record by now.
            if same_file(slot.load(Ordering::Relaxed), reuse) {
                slot.store(reuse << 32 | node as u64, Ordering::Relaxed);
            }
        } else {
            self.shard(id).lock().insert(id, node);
        }
    }

    pub fn add_dups(&self, dups: Vec<Dup>) {
        self.dups.lock().extend(dups);
    }

    pub fn take_dups(&self) -> Vec<Dup> {
        std::mem::take(&mut *self.dups.lock())
    }

    /// True the first time a directory with several hard links is seen.
    #[cfg(target_os = "macos")]
    pub fn first_dir(&self, id: FileId) -> bool {
        self.dirs.lock().insert(id)
    }
}
