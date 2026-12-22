//! NTFS backend that reads the Master File Table instead of walking
//! directories: the whole volume in one sequential pass over a few GB.
//!
//! Needs privileged access (raw volume read): the process itself elevated,
//! or the elevated helper, which then streams the listings over its pipe.
//! OFF BY DEFAULT: enabled with the environment variable HEFT_MFT=1 until
//! its totals have been compared against the walker on real volumes
//! (`cargo run --release -p heft-core --example mft -- C:` from an elevated
//! terminal prints the comparison).
//!
//! Method: boot sector -> geometry; record 0 ($MFT) -> run list of the MFT
//! (continued through its $ATTRIBUTE_LIST when fragmented); then N threads,
//! each with its own unbuffered volume handle, read 4 MB stretches and parse
//! the records; `ntfs_mft_build` turns the result into listings.

use super::{Ctx, Listing, NativePath};
use crate::NodeId;
use crate::tree::{Added, Tree};
use parking_lot::{Mutex, RwLock, RwLockWriteGuard};
use std::collections::VecDeque;
use std::fs::File;
use std::io;
use std::os::windows::fs::{FileExt, OpenOptionsExt};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

#[path = "ntfs_mft_build.rs"]
mod build;
#[path = "ntfs_mft_record.rs"]
mod record;

use record::{Chunk, R_DIR, data_extension_records, data_runs, fixup, parse_boot, parse_record};

pub(crate) const NAME: &str = "NTFS MFT";
const FILE_FLAG_NO_BUFFERING: u32 = 0x2000_0000;
/// Read unit: a multiple of every record and sector size.
const CHUNK: u64 = 4 << 20;
/// Alignment of read buffers, enough for 4Kn sectors.
const ALIGN: usize = 4096;

/// A read buffer aligned for unbuffered I/O.
struct Aligned {
    v: Vec<u8>,
    off: usize,
}

impl Aligned {
    fn new(len: usize) -> Self {
        let v = vec![0u8; len + ALIGN];
        let off = v.as_ptr().align_offset(ALIGN);
        Aligned { v, off }
    }
    fn get(&mut self, len: usize) -> &mut [u8] {
        &mut self.v[self.off..self.off + len]
    }
}

/// One extent of the MFT: `len` bytes at volume offset `disk`, which are the
/// bytes from `virt` on of the MFT itself.
#[derive(Clone, Copy)]
struct Extent {
    virt: u64,
    disk: u64,
    len: u64,
}

fn open(volume: &str) -> io::Result<File> {
    std::fs::OpenOptions::new()
        .read(true)
        .share_mode(7)
        .custom_flags(FILE_FLAG_NO_BUFFERING)
        .open(format!(r"\\.\{volume}"))
}

fn read_at(f: &File, mut buf: &mut [u8], mut off: u64) -> io::Result<()> {
    while !buf.is_empty() {
        let n = f.seek_read(buf, off)?;
        if n == 0 {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        buf = &mut buf[n..];
        off += n as u64;
    }
    Ok(())
}

/// Read `buf.len()` bytes of the MFT starting at MFT offset `virt`.
fn read_virtual(f: &File, extents: &[Extent], mut virt: u64, mut buf: &mut [u8]) -> io::Result<()> {
    while !buf.is_empty() {
        let i = extents.partition_point(|e| e.virt + e.len <= virt);
        let e = extents.get(i).ok_or(io::ErrorKind::UnexpectedEof)?;
        let n = ((e.virt + e.len - virt) as usize).min(buf.len());
        read_at(f, &mut buf[..n], e.disk + (virt - e.virt))?;
        buf = &mut buf[n..];
        virt += n as u64;
    }
    Ok(())
}

fn push_runs(extents: &mut Vec<Extent>, runs: &[(u64, u64)], cluster: u64) {
    for &(lcn, len) in runs {
        let virt = extents.last().map_or(0, |e| e.virt + e.len);
        extents.push(Extent { virt, disk: lcn * cluster, len: len * cluster });
    }
}

fn bad(msg: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg.to_string())
}

/// Locate the whole MFT: geometry, its extents and its length in bytes.
fn locate(f: &File) -> io::Result<(record::Geometry, Vec<Extent>, u64)> {
    let mut buf = Aligned::new(CHUNK as usize);
    read_at(f, buf.get(ALIGN), 0)?;
    let geo = parse_boot(buf.get(ALIGN)).ok_or_else(|| bad("not an NTFS volume"))?;
    // Record 0 describes the MFT itself.
    let first = geo.record.next_multiple_of(ALIGN);
    read_at(f, buf.get(first), geo.mft_lcn * geo.cluster)?;
    let rec0 = &mut buf.get(first)[..geo.record];
    if !fixup(rec0) {
        return Err(bad("$MFT record is damaged"));
    }
    let (_, runs, size) = data_runs(rec0).ok_or_else(|| bad("$MFT has no data runs"))?;
    let mut extents = Vec::new();
    push_runs(&mut extents, &runs, geo.cluster);
    // A fragmented MFT continues in extension records, which by design lie
    // in the part already mapped.
    let more = data_extension_records(rec0, 0).map_err(|_| bad("$MFT attribute list is not resident"))?;
    let mut pieces = Vec::new();
    for recno in more {
        let virt = recno as u64 * geo.record as u64;
        let start = virt / ALIGN as u64 * ALIGN as u64;
        let skip = (virt - start) as usize;
        let len = (skip + geo.record).next_multiple_of(ALIGN);
        read_virtual(f, &extents, start, buf.get(len))?;
        let rec = &mut buf.get(len)[skip..skip + geo.record];
        if !fixup(rec) {
            return Err(bad("$MFT extension record is damaged"));
        }
        pieces.extend(data_runs(rec).map(|(vcn, runs, _)| (vcn, runs)));
    }
    pieces.sort_by_key(|p| p.0);
    for (vcn, runs) in pieces {
        // Pieces must continue exactly where the previous one ended.
        if extents.last().map_or(0, |e| e.virt + e.len) != vcn * geo.cluster {
            return Err(bad("$MFT run list has a gap"));
        }
        push_runs(&mut extents, &runs, geo.cluster);
    }
    let mapped = extents.last().map_or(0, |e| e.virt + e.len);
    Ok((geo, extents, size.next_multiple_of(geo.cluster).min(mapped)))
}

/// Read and parse the whole MFT of `volume` ("C:"). `progress` receives
/// deltas (files, dirs, bytes, allocated) as records are parsed.
pub(crate) fn read_volume(
    volume: &str,
    cancel: &(dyn Fn() -> bool + Sync),
    progress: &(dyn Fn(u64, u64, u64, u64) + Sync),
) -> io::Result<build::Parsed> {
    let f = open(volume)?;
    let (geo, extents, total) = locate(&f)?;
    drop(f);
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get()).clamp(2, 8);
    let next = AtomicU64::new(0);
    let failed = Mutex::new(None::<io::Error>);
    let stop = AtomicBool::new(false);
    let chunks = Mutex::new(Vec::new());
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                let mut out = Chunk::default();
                let mut buf = Aligned::new(CHUNK as usize);
                let mut work = || -> io::Result<()> {
                    // A handle per thread: synchronous handles serialize their I/O.
                    let f = open(volume)?;
                    loop {
                        let virt = next.fetch_add(1, Ordering::Relaxed) * CHUNK;
                        if virt >= total || cancel() || stop.load(Ordering::Relaxed) {
                            return Ok(());
                        }
                        let len = (total - virt).min(CHUNK) as usize;
                        let data = buf.get(len);
                        read_virtual(&f, &extents, virt, data)?;
                        let first = (virt / geo.record as u64) as u32;
                        let (mut files, mut dirs, mut bytes, mut alloc) = (0, 0, 0, 0);
                        for (i, rec) in data.chunks_exact_mut(geo.record).enumerate() {
                            if let Some(r) = parse_record(rec, first + i as u32, &mut out) {
                                let dir = r.flags & R_DIR != 0;
                                dirs += dir as u64;
                                files += !dir as u64;
                                bytes += r.size;
                                alloc += r.alloc;
                            }
                        }
                        progress(files, dirs, bytes, alloc);
                    }
                };
                if let Err(e) = work() {
                    stop.store(true, Ordering::Relaxed);
                    *failed.lock() = Some(e);
                }
                chunks.lock().push(out);
            });
        }
    });
    if let Some(e) = failed.into_inner() {
        return Err(e);
    }
    Ok(build::merge(chunks.into_inner()))
}

pub(crate) use build::emit;

/// Applies the stream of listings to the tree. Listings arrive in
/// breadth-first order, see `build::emit`.
pub(crate) struct TreeSink<'a> {
    tree: &'a RwLock<Tree>,
    ctx: &'a Ctx,
    /// Node ids of the directories whose listings are still to come.
    dirs: VecDeque<u32>,
    batch: Vec<Listing>,
    since: Instant,
}

const FLUSH_LISTINGS: usize = 256;
const FLUSH_AGE: Duration = Duration::from_millis(20);
/// Entries written before waiting readers (the UI) are let in.
const HOLD_ENTRIES: usize = 2048;

impl<'a> TreeSink<'a> {
    pub fn new(tree: &'a RwLock<Tree>, ctx: &'a Ctx) -> Self {
        TreeSink { tree, ctx, dirs: VecDeque::from([0]), batch: Vec::new(), since: Instant::now() }
    }

    pub fn push(&mut self, l: Listing) {
        if self.batch.is_empty() {
            self.since = Instant::now();
        }
        self.batch.push(l);
        if self.batch.len() >= FLUSH_LISTINGS || self.since.elapsed() >= FLUSH_AGE {
            self.flush();
        }
    }

    pub fn flush(&mut self) {
        if self.batch.is_empty() {
            return;
        }
        let mut t = self.tree.write();
        let mut held = 0;
        let mut added = Added::default();
        for mut l in self.batch.drain(..) {
            let Some(dir) = self.dirs.pop_front() else { break };
            let n = l.entries.len();
            let first = self.ctx.reserve(n);
            self.ctx.claim_links(first, &mut l);
            let mut start = 0;
            loop {
                let end = (start + HOLD_ENTRIES).min(n);
                // Parent before child, so the directory node is always there. A directory
                // removed meanwhile turns its reserved ids into tombstones.
                t.apply(NodeId(dir), first, &l, start..end, &mut added);
                held += end - start + 4;
                if held >= HOLD_ENTRIES {
                    RwLockWriteGuard::bump(&mut t);
                    held = 0;
                }
                start = end;
                if start >= n {
                    break;
                }
            }
            self.dirs.extend(l.entries.iter().enumerate().filter(|(_, e)| e.enter).map(|(i, _)| first + i as u32));
        }
    }
}

/// "C:" when the scan root is the root directory of a drive.
fn volume_of(root: &NativePath) -> Option<String> {
    let NativePath::Path(p) = root else { return None };
    let s = String::from_utf16(p).ok()?;
    let s = s.strip_prefix(r"\??\").unwrap_or(&s);
    let b = s.as_bytes();
    let drive = b.len() >= 2 && b[0].is_ascii_alphabetic() && b[1] == b':';
    (drive && matches!(&s[2..], "" | r"\")).then(|| s[..2].to_ascii_uppercase())
}

/// Scan the root of `ctx` through the MFT when that is possible. False =
/// nothing was done, walk the directories as usual.
pub(crate) fn try_scan(ctx: &Ctx, tree: &RwLock<Tree>) -> bool {
    if std::env::var_os("HEFT_MFT").is_none_or(|v| v != "1") {
        return false;
    }
    let Some(volume) = volume_of(&ctx.root) else { return false };
    let s = &ctx.shared;
    let mut sink = TreeSink::new(tree, ctx);
    let complete = if crate::platform::is_elevated() {
        let add = |f, d, b, a| {
            s.files.fetch_add(f, Ordering::Relaxed);
            s.dirs.fetch_add(d, Ordering::Relaxed);
            s.bytes.fetch_add(b, Ordering::Relaxed);
            s.allocated.fetch_add(a, Ordering::Relaxed);
        };
        match read_volume(&volume, &|| ctx.cancelled(), &add) {
            Ok(parsed) => {
                emit(parsed, &mut |l| {
                    sink.push(l);
                    !ctx.cancelled()
                });
                true
            }
            Err(_) => false,
        }
    } else if crate::elevate::helper_connected() {
        let set = |f, d, b, a| {
            s.files.store(f, Ordering::Relaxed);
            s.dirs.store(d, Ordering::Relaxed);
            s.bytes.store(b, Ordering::Relaxed);
            s.allocated.store(a, Ordering::Relaxed);
        };
        let mut started = false;
        // After a cancel the rest of the stream is drained and dropped.
        let r = crate::elevate::mft_scan(&volume, &set, &mut |l| {
            started = true;
            if !ctx.cancelled() {
                sink.push(l);
            }
        });
        match r {
            Ok(done) => done,
            // The helper could not be reached at all: nothing was applied.
            Err(_) if !started => false,
            Err(_) => {
                // The helper went away mid-stream: keep what arrived, mark the rest.
                sink.flush();
                Tree::mark_unlisted(tree);
                s.errors.fetch_add(1, Ordering::Relaxed);
                true
            }
        }
    } else {
        return false;
    };
    sink.flush();
    // The counters followed the parser so far; the tree has the exact totals.
    let (files, dirs, bytes, allocated) = if complete {
        let t = tree.read();
        let r = &t.nodes[0];
        (r.files as u64, r.dirs as u64, r.size, r.allocated)
    } else {
        (0, 0, 0, 0)
    };
    s.files.store(files, Ordering::Relaxed);
    s.dirs.store(dirs, Ordering::Relaxed);
    s.bytes.store(bytes, Ordering::Relaxed);
    s.allocated.store(allocated, Ordering::Relaxed);
    s.mft.store(complete, Ordering::Relaxed);
    complete
}

/// Helper side of `Msg::MftScan`: `send` gets (files, dirs, bytes,
/// allocated) while parsing, then every listing. Returns false when the
/// volume could not be read (nothing was sent as a listing).
pub(crate) fn serve(
    volume: &str,
    on_progress: &mut dyn FnMut(u64, u64, u64, u64) -> bool,
    on_listing: &mut dyn FnMut(Listing) -> bool,
) -> bool {
    let counters = [const { AtomicU64::new(0) }; 4];
    let stop = AtomicBool::new(false);
    let add = |f, d, b, a| {
        for (c, v) in counters.iter().zip([f, d, b, a]) {
            c.fetch_add(v, Ordering::Relaxed);
        }
    };
    let parsed = std::thread::scope(|s| {
        let reader = s.spawn(|| read_volume(volume, &|| stop.load(Ordering::Relaxed), &add));
        while !reader.is_finished() {
            std::thread::sleep(Duration::from_millis(50));
            let [f, d, b, a] = [0, 1, 2, 3].map(|i| counters[i].load(Ordering::Relaxed));
            if !on_progress(f, d, b, a) {
                stop.store(true, Ordering::Relaxed);
            }
        }
        reader.join().unwrap_or_else(|_| Err(io::Error::other("MFT reader panicked")))
    });
    match parsed {
        Ok(p) if !stop.load(Ordering::Relaxed) => {
            emit(p, on_listing);
            true
        }
        _ => false,
    }
}
