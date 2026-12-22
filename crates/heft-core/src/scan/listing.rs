//! What a backend hands over for one directory.

use super::NativePath;
use super::links::{FileId, NO_ID};
use crate::NodeKind;
use std::panic::{AssertUnwindSafe, catch_unwind};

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
    /// Tells a file with several names apart; `NO_ID` when it is not known.
    pub id: FileId,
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
            id: NO_ID,
        });
    }

    /// A file whose data may be reached under other names as well: `size` and
    /// `allocated` as listed, `Ctx::claim_links` counts them once.
    pub fn push_file(&mut self, name_off: u32, size: u64, allocated: u64, mtime: i64, id: FileId) {
        self.push(name_off, NodeKind::File, size, allocated, mtime, false, None);
        if let Some(e) = self.entries.last_mut() {
            e.id = id;
        }
    }
}

/// One directory listing. A panic in the backend costs this directory, not
/// the scan: None then, and the lister must not be used again.
pub(crate) fn guard_listing(list: impl FnOnce(&mut Listing)) -> Option<Listing> {
    catch_unwind(AssertUnwindSafe(|| {
        let mut l = Listing::default();
        list(&mut l);
        l
    }))
    .ok()
}
