//! A finished tree on disk, so the next start shows it at once and only
//! refreshes it in the background. PUBLIC CONTRACT: `save`, `load`, `Meta`.
//!
//! The live nodes are written in breadth-first order, which makes the
//! children of every directory a contiguous run again: only the child count
//! is stored, ids, parents and file/folder counts are rebuilt on load.
//! Every field is its own column, wide ones split into byte planes (sizes
//! compress far better that way), each column one zstd frame with a
//! checksum, packed and unpacked on parallel threads.
//!
//! Layout: magic, version u32, taken u64 (unix seconds), scan_ms u64,
//! nodes u32, root path (u32 length + UTF-8), then per column raw and packed
//! length (u64 each), then the packed columns. Anything that does not fit
//! (other version, wrong root, short file, bad checksum) is `None`.

use crate::tree::{F_BOUNDARY, F_ERROR, F_REMOVED, F_SHARED, K_DIR, K_HOLE, Tree};
use parking_lot::RwLock;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

const MAGIC: &[u8; 8] = b"HEFTSNAP";
/// Bump on any change of the layout: older files are then ignored.
pub const VERSION: u32 = 1;
const COLS: usize = 8;
const LEVEL: i32 = 3;
/// Node flags that are kept.
const FLAGS: u8 = F_ERROR | F_BOUNDARY | F_SHARED;
/// Free space left alone when a snapshot is written.
const SPARE_BYTES: u64 = 64 << 20;
/// A temporary file this old belongs to no running save.
const STALE: Duration = Duration::from_secs(24 * 3600);

#[derive(Clone, Debug)]
pub struct Meta {
    pub root: PathBuf,
    /// When the scan behind it ended, seconds since the Unix epoch.
    pub taken: u64,
    /// How long that scan took.
    pub scan_ms: u64,
    pub nodes: u32,
    /// Directories that could not be read.
    pub errors: u64,
}

/// Columns: kind, flags, child count, size, allocated, mtime, name length, name bytes.
#[derive(Default)]
struct Cols {
    kind: Vec<u8>,
    flags: Vec<u8>,
    count: Vec<u32>,
    size: Vec<u64>,
    alloc: Vec<u64>,
    mtime: Vec<u32>,
    name_len: Vec<u16>,
    names: Vec<u8>,
}

fn planes<const W: usize>(v: impl ExactSizeIterator<Item = [u8; W]>) -> Vec<u8> {
    let n = v.len();
    let mut out = vec![0u8; n * W];
    for (i, b) in v.enumerate() {
        for (j, x) in b.into_iter().enumerate() {
            out[j * n + i] = x;
        }
    }
    out
}

fn unplanes<const W: usize>(raw: &[u8], n: usize) -> Option<Vec<[u8; W]>> {
    if raw.len() != n * W {
        return None;
    }
    Some((0..n).map(|i| std::array::from_fn(|j| raw[j * n + i])).collect())
}

/// The live nodes of `t` in breadth-first order.
fn collect(t: &Tree) -> Cols {
    let mut c = Cols::default();
    let mut order: Vec<u32> = Vec::with_capacity(t.len());
    order.push(0);
    let mut i = 0;
    while i < order.len() {
        let id = order[i];
        i += 1;
        let n = &t.nodes[id as usize];
        let start = order.len();
        for ch in n.first_child..n.first_child + n.range_len {
            let x = &t.nodes[ch as usize];
            if x.flags & F_REMOVED == 0 && x.kind != K_HOLE {
                order.push(ch);
            }
        }
        c.count.push((order.len() - start) as u32);
        c.kind.push(n.kind);
        c.flags.push(n.flags & FLAGS);
        c.size.push(n.size);
        c.alloc.push(n.allocated);
        c.mtime.push(n.mtime);
        // The root's name is the scan path, stored in the header.
        let name = if id == 0 { &[][..] } else { t.names.get(n.name_off, n.name_len) };
        c.name_len.push(name.len() as u16);
        c.names.extend_from_slice(name);
    }
    c
}

fn pack(raw: &[u8]) -> io::Result<Vec<u8>> {
    let mut z = zstd::bulk::Compressor::new(LEVEL)?;
    z.set_parameter(zstd::zstd_safe::CParameter::ChecksumFlag(true))?;
    z.compress(raw)
}

/// File of the snapshot of `root` in `dir`: `<FNV-1a of the path>.heft` (case folded on Windows),
/// stable across builds. The window and `heft mcp` share it.
pub fn file_in(dir: &Path, root: &Path) -> PathBuf {
    dir.join(format!("{}.heft", key(root)))
}

/// The name part of `file_in`, also used for files kept next to the snapshot.
pub fn key(root: &Path) -> String {
    let mut s = root.to_string_lossy().into_owned();
    if cfg!(windows) {
        s = s.to_lowercase();
    }
    let h = s.bytes().fold(0xcbf2_9ce4_8422_2325u64, |h, b| (h ^ b as u64).wrapping_mul(0x100_0000_01b3));
    format!("{h:016x}")
}

/// Did the scan behind the finished `tree` reach its root? False when the root could not be listed
/// or is not there any more: the drive was unplugged or the share went away, before the scan or in
/// the middle of it (then the root was listed and everything below it failed). Such a tree must not
/// replace a good one. Asks the disk, so call it off the UI thread.
pub fn reached(tree: &RwLock<Tree>) -> bool {
    let root = {
        let t = tree.read();
        let r = &t.nodes[0];
        if r.flags & F_ERROR != 0 && r.live == 0 {
            return false;
        }
        t.root_path().to_path_buf()
    };
    // Not allowed to look is still there (read through the elevated helper).
    match std::fs::metadata(&root) {
        Err(e) => e.kind() == io::ErrorKind::PermissionDenied,
        Ok(_) => true,
    }
}

/// True for the temporary files of a save and of the findings kept next to it:
/// `<key>.<process id>.tmp` and `<key>.ai.<process id>.tmp`
/// (without the id from older versions).
fn is_temporary(name: &str) -> bool {
    let Some((key, kind)) = name.strip_suffix(".tmp").and_then(|n| n.split_once('.')) else { return false };
    key.len() == 16
        && key.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
        && (kind == "ai" || kind.strip_prefix("ai.").unwrap_or(kind).parse::<u32>().is_ok())
}

/// Delete temporary files that a failed or killed save left in `dir`. The
/// folder may hold files of other programs: those are never touched.
fn sweep(dir: &Path) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for e in entries.flatten() {
        let old = || e.metadata().ok()?.modified().ok()?.elapsed().ok();
        if e.file_name().to_str().is_some_and(is_temporary) && old().is_some_and(|age| age > STALE) {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

/// Write the finished tree to `path` (through a temporary file, so a crash
/// never leaves half a snapshot). Holds the read lock while it walks the
/// tree, not while it compresses or writes. Refuses a tree that is being
/// scanned again and one whose root could not be read, so neither ever
/// replaces a good snapshot.
pub fn save(tree: &RwLock<Tree>, taken: u64, scan_ms: u64, path: &Path) -> io::Result<Meta> {
    if !reached(tree) {
        return Err(io::Error::other("the scanned folder is not available"));
    }
    let (cols, root) = {
        let t = tree.read();
        if !t.is_complete(t.root()) {
            return Err(io::Error::other("a scan is running"));
        }
        (collect(&t), t.root_path().to_path_buf())
    };
    let n = cols.kind.len();
    // Each source column goes as soon as its planes are made: a big disk has hundreds of MB of them.
    let raws: [Vec<u8>; COLS] = [
        cols.kind,
        cols.flags,
        planes(cols.count.into_iter().map(|x| x.to_le_bytes())),
        planes(cols.size.into_iter().map(|x| x.to_le_bytes())),
        planes(cols.alloc.into_iter().map(|x| x.to_le_bytes())),
        planes(cols.mtime.into_iter().map(|x| x.to_le_bytes())),
        planes(cols.name_len.into_iter().map(|x| x.to_le_bytes())),
        cols.names,
    ];
    let packed: Vec<io::Result<Vec<u8>>> =
        std::thread::scope(|s| raws.iter().map(|r| s.spawn(|| pack(r))).collect::<Vec<_>>().into_iter().map(|h| h.join().expect("pack")).collect());
    let root_s = root.to_string_lossy();
    let mut out = Vec::new();
    out.extend_from_slice(MAGIC);
    out.extend_from_slice(&VERSION.to_le_bytes());
    out.extend_from_slice(&taken.to_le_bytes());
    out.extend_from_slice(&scan_ms.to_le_bytes());
    out.extend_from_slice(&(n as u32).to_le_bytes());
    out.extend_from_slice(&(root_s.len() as u32).to_le_bytes());
    out.extend_from_slice(root_s.as_bytes());
    let mut bodies = Vec::with_capacity(COLS);
    for (raw, p) in raws.iter().zip(packed) {
        let p = p?;
        out.extend_from_slice(&(raw.len() as u64).to_le_bytes());
        out.extend_from_slice(&(p.len() as u64).to_le_bytes());
        bodies.push(p);
    }
    for b in &bodies {
        out.extend_from_slice(b);
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
        sweep(dir);
        // The disk may be the full one the user is cleaning: do not take its last space.
        let free = crate::platform::disk_space(dir).map_or(u64::MAX, |d| d.1);
        if free < 2 * out.len() as u64 + SPARE_BYTES {
            return Err(io::ErrorKind::StorageFull.into());
        }
    }
    // Per process: the window and `heft mcp` may save the same root at once.
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    if let Err(e) = std::fs::write(&tmp, &out).and_then(|()| std::fs::rename(&tmp, path)) {
        let _ = std::fs::remove_file(&tmp);
        return Err(e);
    }
    let errors = raws[1].iter().filter(|&&f| f & F_ERROR != 0).count() as u64;
    Ok(Meta { root, taken, scan_ms, nodes: n as u32, errors })
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        if self.0.len() < n {
            return None;
        }
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        Some(a)
    }
    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }
}

/// Read a snapshot of `root`. `None` when there is none or it cannot be used.
pub fn load(path: &Path, root: &Path) -> Option<(Tree, Meta)> {
    let data = std::fs::read(path).ok()?;
    let mut r = Reader(&data);
    if r.take(8)? != MAGIC || r.u32()? != VERSION {
        return None;
    }
    let (taken, scan_ms, n) = (r.u64()?, r.u64()?, r.u32()? as usize);
    let len = r.u32()? as usize;
    let root_s = std::str::from_utf8(r.take(len)?).ok()?;
    if n == 0 || Path::new(root_s) != root {
        return None;
    }
    let mut sizes = Vec::with_capacity(COLS);
    for _ in 0..COLS {
        sizes.push((r.u64()? as usize, r.u64()? as usize));
    }
    // A damaged file must not ask for a huge buffer: an allocation that fails aborts.
    // Every column but the names has a known width per node; a name is at most 64 KiB.
    const WIDTH: [usize; COLS] = [1, 1, 4, 8, 8, 4, 2, 0];
    let fits = |i: usize, raw: usize| {
        raw <= data.len().saturating_mul(1 << 16) && if WIDTH[i] > 0 { Some(raw) == n.checked_mul(WIDTH[i]) } else { raw <= n.saturating_mul(1 << 16) }
    };
    if !sizes.iter().enumerate().all(|(i, &(raw, _))| fits(i, raw)) {
        return None;
    }
    let mut bodies = Vec::with_capacity(COLS);
    for &(_, p) in &sizes {
        bodies.push(r.take(p)?);
    }
    let raws: Vec<Option<Vec<u8>>> = std::thread::scope(|s| {
        let hs: Vec<_> = bodies.iter().zip(&sizes).map(|(b, &(raw, _))| s.spawn(move || zstd::bulk::decompress(b, raw).ok())).collect();
        hs.into_iter().map(|h| h.join().ok().flatten()).collect()
    });
    let mut raws = raws.into_iter().collect::<Option<Vec<_>>>()?.into_iter();
    let mut next = || raws.next();
    let kind = next()?;
    let flags = next()?;
    let count: Vec<u32> = unplanes::<4>(&next()?, n)?.into_iter().map(u32::from_le_bytes).collect();
    let size: Vec<u64> = unplanes::<8>(&next()?, n)?.into_iter().map(u64::from_le_bytes).collect();
    let alloc: Vec<u64> = unplanes::<8>(&next()?, n)?.into_iter().map(u64::from_le_bytes).collect();
    let mtime: Vec<u32> = unplanes::<4>(&next()?, n)?.into_iter().map(u32::from_le_bytes).collect();
    let name_len: Vec<u16> = unplanes::<2>(&next()?, n)?.into_iter().map(u16::from_le_bytes).collect();
    let names = next()?;
    if kind.len() != n || flags.len() != n || kind[0] != K_DIR {
        return None;
    }
    if count.iter().map(|&c| c as u64).sum::<u64>() != n as u64 - 1 || name_len.iter().map(|&l| l as usize).sum::<usize>() != names.len() {
        return None;
    }
    let mut t = Tree::new(PathBuf::from(root_s));
    t.nodes.ensure(n);
    let mut cursor = 1u32;
    let mut off = 0usize;
    let mut errors = 0;
    for i in 0..n {
        let k = kind[i];
        if k == K_HOLE || k > 4 {
            return None;
        }
        let name = &names[off..off + name_len[i] as usize];
        off += name.len();
        if i > 0 {
            std::str::from_utf8(name).ok()?;
        }
        let name_off = if i == 0 { t.nodes[0].name_off } else { t.names.push(name) };
        let c = count[i];
        // Breadth-first order: a node's children follow everything listed before it.
        if c > 0 && (k != K_DIR || (cursor as usize) <= i) {
            return None;
        }
        let node = &mut t.nodes[i];
        node.size = size[i];
        node.allocated = alloc[i];
        node.first_child = if c > 0 { cursor } else { 0 };
        node.range_len = c;
        node.live = c;
        node.name_off = name_off;
        node.files = (k != K_DIR) as u32;
        node.dirs = 0;
        node.unfinished = 0;
        node.mtime = mtime[i];
        if i > 0 {
            node.name_len = name.len() as u16;
        }
        node.kind = k;
        node.flags = flags[i] & FLAGS;
        errors += (node.flags & F_ERROR != 0) as u64;
        for ch in cursor..cursor + c {
            t.nodes[ch as usize].parent = i as u32;
        }
        cursor += c;
    }
    // File and folder counts of every subtree, children before parents.
    for i in (1..n).rev() {
        let x = t.nodes[i];
        let p = &mut t.nodes[x.parent as usize];
        p.files += x.files;
        p.dirs += x.dirs + (x.kind == K_DIR) as u32;
    }
    t.generation = 1;
    Some((t, Meta { root: root.to_path_buf(), taken, scan_ms, nodes: n as u32, errors }))
}
