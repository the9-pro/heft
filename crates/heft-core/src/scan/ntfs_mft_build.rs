//! From parsed MFT records to directory listings, parent before child.
//!
//! Extension records are folded into their base record (which makes reading
//! $ATTRIBUTE_LIST unnecessary: every attribute piece names its base), the
//! names are grouped by parent directory, and the directories are emitted
//! breadth-first from the volume root as ordinary `Listing`s.

use super::record::{Chunk, Link, NONE, R_COUNTED, R_DATA, R_DIR, R_LINKED, R_REPARSE, R_USED, Rec};
use crate::NodeKind;
use crate::scan::backend::holds_content;
use crate::scan::{Listing, NativePath};
use std::collections::VecDeque;

/// Record number of the volume root directory.
const ROOT: u32 = 5;
// Reparse tags, same rules as the walker (scan/windows.rs).
const TAG_MOUNT_POINT: u32 = 0xA000_0003;
const TAG_SYMLINK: u32 = 0xA000_000C;

pub(crate) struct Parsed {
    /// Indexed by record number; unused slots have flags 0.
    pub recs: Vec<Rec>,
    pub links: Vec<Link>,
    pub names: String,
}

/// Join the per-thread chunks and fold extension records into their base.
pub(crate) fn merge(chunks: Vec<Chunk>) -> Parsed {
    let n = chunks.iter().flat_map(|c| c.recs.iter().map(|r| r.0)).max().map_or(0, |m| m as usize + 1);
    let mut recs = vec![Rec::default(); n];
    for c in &chunks {
        for &(no, base, r) in &c.recs {
            if base == NONE {
                recs[no as usize] = r;
            }
        }
    }
    for c in &chunks {
        for &(_, base, r) in &c.recs {
            if base == NONE {
                continue;
            }
            let Some(t) = recs.get_mut(base as usize) else { continue };
            if t.flags & R_USED == 0 {
                continue;
            }
            if r.flags & R_DATA != 0 && t.flags & R_DATA == 0 {
                t.size = r.size;
                t.alloc = r.alloc;
                t.flags |= R_DATA;
            }
            t.named_alloc += r.named_alloc;
            if r.flags & R_REPARSE != 0 {
                t.flags |= R_REPARSE;
                t.tag = r.tag;
            }
            if t.mtime == 0 {
                t.mtime = r.mtime;
            }
        }
    }
    let mut names = String::with_capacity(chunks.iter().map(|c| c.names.len()).sum());
    let mut links = Vec::with_capacity(chunks.iter().map(|c| c.links.len()).sum());
    for c in chunks {
        let shift = names.len() as u32;
        names.push_str(&c.names);
        links.extend(c.links.into_iter().map(|l| Link { name_off: l.name_off + shift, ..l }));
    }
    Parsed { recs, links, names }
}

/// Emit one listing per directory, breadth-first from the root. The sink
/// returns false to stop. The receiver pairs listings with directories by
/// order: the n-th listing belongs to the n-th entry with `enter` set (the
/// root being number 0).
pub(crate) fn emit(mut p: Parsed, sink: &mut dyn FnMut(Listing) -> bool) {
    let n = p.recs.len();
    if n <= ROOT as usize || p.recs[ROOT as usize].flags & R_DIR == 0 {
        sink(Listing { error: true, ..Default::default() });
        return;
    }
    // The root has no parent: a name that gives it one would make the walk below endless.
    p.recs[ROOT as usize].flags |= R_LINKED;
    // Children grouped by parent: counting sort of the links.
    let mut start = vec![0u32; n + 1];
    let mut orphans = 0u64;
    for l in &mut p.links {
        let owner = p.recs.get(l.owner as usize).map_or(0, |r| r.flags);
        let parent = p.recs.get(l.parent as usize).map_or(0, |r| r.flags);
        // A directory has one name; a second $FILE_NAME can only be a stale copy.
        let dup_dir = owner & R_DIR != 0 && owner & R_LINKED != 0;
        if owner & R_USED == 0 || parent & R_DIR == 0 || l.owner == l.parent || dup_dir {
            orphans += (owner & R_USED != 0 && l.owner != l.parent) as u64;
            l.parent = NONE;
            continue;
        }
        if owner & R_DIR != 0 {
            p.recs[l.owner as usize].flags |= R_LINKED;
        }
        start[l.parent as usize + 1] += 1;
    }
    for i in 0..n {
        start[i + 1] += start[i];
    }
    let mut cursor = start.clone();
    let mut child = vec![0u32; start[n] as usize];
    for (i, l) in p.links.iter().enumerate() {
        if l.parent != NONE {
            let c = &mut cursor[l.parent as usize];
            child[*c as usize] = i as u32;
            *c += 1;
        }
    }
    drop(cursor);

    let (mut named_total, mut emitted) = (0u64, 0u64);
    let mut queue = VecDeque::from([ROOT]);
    while let Some(dir) = queue.pop_front() {
        let mut out = Listing::default();
        for &li in &child[start[dir as usize] as usize..start[dir as usize + 1] as usize] {
            let l = p.links[li as usize];
            let r = &mut p.recs[l.owner as usize];
            let name = &p.names[l.name_off as usize..l.name_off as usize + l.name_len as usize];
            let name_off = out.name_start();
            out.names.push_str(name);
            let (reparse, mtime) = (r.flags & R_REPARSE != 0, r.mtime as i64);
            if r.flags & R_DIR != 0 {
                if reparse && r.tag == TAG_SYMLINK {
                    out.push(name_off, NodeKind::Symlink, 0, 0, mtime, false, None);
                } else if reparse && !holds_content(r.tag) {
                    // Junctions and mount points: a boundary, not entered.
                    out.push(name_off, NodeKind::Dir, 0, 0, mtime, true, None);
                } else {
                    out.push(name_off, NodeKind::Dir, 0, 0, mtime, false, Some(NativePath::Id(0, 0)));
                    queue.push_back(l.owner);
                }
            } else if reparse && (r.tag == TAG_SYMLINK || r.tag == TAG_MOUNT_POINT) {
                out.push(name_off, NodeKind::Symlink, 0, 0, mtime, false, None);
            } else {
                // Every name of a hard-linked file carries the size and the id
                // the walker sees; the receiver counts it once.
                if r.flags & R_COUNTED == 0 {
                    r.flags |= R_COUNTED;
                    named_total += r.named_alloc;
                }
                // Metafiles such as $UsnJrnl or $Secure keep everything in named streams.
                let size = if r.size == 0 && name.starts_with('$') { r.named_alloc } else { r.size };
                out.push_file(name_off, size, r.alloc + r.named_alloc, mtime, (l.owner as u64, 0));
            }
        }
        emitted += out.entries.len() as u64;
        if !sink(out) {
            return;
        }
    }
    if std::env::var_os("HEFT_MFT_STATS").is_some() {
        let used = p.recs.iter().filter(|r| r.flags & R_USED != 0).count();
        eprintln!(
            "mft: {n} records, {used} in use, {} names, {emitted} entries emitted, {orphans} names without a live parent, \
             {named_total} B allocated in named streams (not seen by the directory walker)",
            p.links.len()
        );
    }
}
