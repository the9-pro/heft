//! Windows backend on the NT API: NtOpenFile + NtQueryDirectoryFile
//! (FileIdExtdDirectoryInformation) into a 64 KB buffer. Name, attributes,
//! sizes (logical and allocated), times and the file id come from the
//! listing itself, so files are not opened and cloud placeholders stay as they
//! are. The exception is what the listing cannot tell: files compressed by the
//! WOF filter (CompactOS, `compact /exe`) are listed with nothing on disk, and
//! files held open with an old size (see `settle`). Those are opened for their
//! attributes only, on local NTFS and never when a filter driver serves them.
//!
//! The file id in the listing lets NTFS/ReFS hard links be counted once.
//! File ids of different servers can collide, so nothing below a DFS link is
//! taken for a hard link.
//! Filesystems without the extended listing (FAT, some redirectors) fall
//! back to FileFullDirectoryInformation.
//!
//! What was measured on C:\ (NTFS, Defender on, 4.19M files in 749k
//! directories, 713k of them opened), outside any app container:
//! - The scan is bound by the kernel's open and close of directories, which
//!   do not scale: one thread spends 28 us per open, 9 us per close and 8 us
//!   per query; 8 threads together still open only about 60k directories a
//!   second and burn three times the CPU per open. Two processes with 4
//!   threads each are no faster than one, so the limit is system-wide.
//! - Threads: 4: 13.9 s, 6: 12.2 s, 8: 12.2 s, 12: 13.1 s, 16: 15.2 s.
//! - Opening by full path, relative to the root handle, or by file id
//!   (FILE_OPEN_BY_FILE_ID): 12.2 s, the same, 15.1 s. Path parsing is not
//!   the cost, so the plain full path stays. `NativePath::Id` is still
//!   understood by `open_dir`. Inside an MSIX container opens by id also
//!   silently return empty listings for virtualised folders (AppData).
//! - Not closing the handles until the scan is over (closes contend with
//!   opens): 9.7-10.5 s against 10.7-12.7 s, but 713k open directories
//!   held 4.2 GB of kernel pool (6 KB each). Rejected. Closing on one
//!   background thread with a 65k backlog cap: no gain, the thread cannot
//!   keep up.
//! - Skipping the query that only reports the end of a directory: 1.42M
//!   system calls down to 713k.

use super::prof::ListerProf;
use super::{Ctx, Listing};
use super::links::NO_ID;
use crate::NodeKind;
use nt::*;
use std::path::Path;
use std::ptr::{null, null_mut};
use std::time::Instant;

#[path = "windows_nt.rs"]
mod nt;
pub use nt::NativePath;

pub const NAME: &str = "NtQueryDirectoryFile";
/// See the measurements at the top of this file.
pub const MAX_THREADS: usize = 8;

const BUF_BYTES: usize = 64 * 1024;
/// Largest entry: header (88) + 255 UTF-16 units, rounded up.
const MAX_ENTRY: usize = 608;
/// Offset of the name in an entry, with and without the file id.
const NAME_EXTD: usize = 88;
const NAME_FULL: usize = 68;
const ATTR_DIRECTORY: u32 = 0x10;
const ATTR_REPARSE: u32 = 0x400;
const TAG_MOUNT_POINT: u32 = 0xA000_0003;
const TAG_SYMLINK: u32 = 0xA000_000C;
const TAG_ONEDRIVE: u32 = 0x8000_0021;
/// Container layers and Azure File Sync folders.
const TAGS_LAYERS: [u32; 3] = [0x8000_0018, 0x9000_1018, 0x9000_0027];
/// Links of a DFS namespace, as the clients of the namespace see them.
const TAGS_DFS: [u32; 2] = [0x8000_000A, 0x8000_0012];
const SLASH: u16 = b'\\' as u16;
/// Seconds between 1601-01-01 and 1970-01-01.
const EPOCH_DIFF: i64 = 11_644_473_600;

const ATTR_SPARSE: u32 = 0x200;
/// Attributes of entries that a filter driver serves (cloud placeholders,
/// projected or virtualised files): OFFLINE, RECALL_ON_OPEN, PINNED,
/// UNPINNED, RECALL_ON_DATA_ACCESS, and any reparse point.
const ATTR_FILTERED: u32 = 0x1000 | 0x4_0000 | 0x8_0000 | 0x10_0000 | 0x40_0000 | ATTR_REPARSE;

/// Cloud files placeholders (OneDrive and other sync providers): directories
/// are listed, file contents are never touched.
fn is_cloud(tag: u32) -> bool {
    tag & 0xFFFF_0FFF == 0x9000_001A || tag == TAG_ONEDRIVE
}

/// Reparse directories whose files are in them, as opposed to junctions and
/// mount points, which lead elsewhere. Projected folders (ProjFS) stay closed:
/// listing one asks its provider and writes placeholders to the disk.
pub(super) fn holds_content(tag: u32) -> bool {
    is_cloud(tag) || TAGS_LAYERS.contains(&tag)
}

/// NT namespace form (`\??\C:\dir`, `\??\UNC\server\share`) of a path.
pub fn root_path(p: &Path) -> NativePath {
    let abs = std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
    let s = abs.to_string_lossy().replace('/', "\\");
    let mut s = if let Some(rest) = s.strip_prefix(r"\\?\") {
        format!(r"\??\{rest}")
    } else if let Some(rest) = s.strip_prefix(r"\\") {
        format!(r"\??\UNC\{rest}")
    } else {
        format!(r"\??\{s}")
    };
    // "\??\C:" would open the volume device, the root directory needs the slash.
    if s.ends_with(':') {
        s.push('\\');
    }
    NativePath::Path(s.encode_utf16().collect())
}

/// Path of what lies below `root` under these names.
pub fn child_path<'a>(root: &NativePath, names: impl Iterator<Item = &'a str>) -> Option<NativePath> {
    let NativePath::Path(root) = root else { return None };
    let mut p = root.clone();
    for name in names {
        if p.last() != Some(&SLASH) {
            p.push(SLASH);
        }
        p.extend(name.encode_utf16());
    }
    Some(NativePath::Path(p))
}

/// (size, size on disk) of one file as the file itself says.
pub fn real_size(path: &NativePath) -> Option<(u64, u64)> {
    let NativePath::Path(p) = path else { return None };
    let bytes = u16::try_from(p.len() * 2).ok()?;
    file_size(&UnicodeString { length: bytes, maximum_length: bytes, buffer: p.as_ptr() }, null_mut())
}

/// True when `path` is one of `links` or lies below one.
fn below(path: &[u16], links: &[Vec<u16>]) -> bool {
    links.iter().any(|l| path.starts_with(l) && matches!(path.get(l.len()), None | Some(&SLASH)))
}

pub struct Lister {
    buf: Vec<u64>,
    /// Entries of the buffer listed with nothing on disk: entry in the
    /// listing, offset and length of its name.
    unsized_files: Vec<(u32, usize, u16)>,
    /// Handle of the scan root, the anchor for opens by file id. Opened only
    /// for such an open: held, it keeps a USB drive from being ejected.
    root: Handle,
    root_path: NativePath,
    /// Use FileIdExtdDirectoryInformation; cleared once the filesystem rejects it.
    extd: bool,
    /// Skip the query that would only report the end of the directory.
    skip_last: bool,
    pub(crate) prof: ListerProf,
}

// The handle is only ever used by the thread that owns the lister.
unsafe impl Send for Lister {}

impl Drop for Lister {
    fn drop(&mut self) {
        if !self.root.is_null() {
            unsafe { NtClose(self.root) };
        }
    }
}

#[inline]
fn rd_u32(b: &[u8], off: usize) -> u32 {
    u32::from_le_bytes(b[off..off + 4].try_into().unwrap())
}

#[inline]
fn rd_i64(b: &[u8], off: usize) -> i64 {
    i64::from_le_bytes(b[off..off + 8].try_into().unwrap())
}

/// Per-directory state the parser needs.
struct Dir<'a> {
    /// Full path of the directory; None when it was opened by id, its
    /// subdirectories are then opened by id as well.
    path: Option<&'a [u16]>,
    extd: bool,
    below_dfs: bool,
}

impl Lister {
    pub fn new(ctx: &Ctx) -> Self {
        Lister {
            buf: vec![0u64; BUF_BYTES / 8],
            unsized_files: Vec::new(),
            root: null_mut(),
            root_path: ctx.root.clone(),
            extd: true,
            skip_last: ctx.local_ntfs(),
            prof: ListerProf::default(),
        }
    }

    pub fn list(&mut self, path: &NativePath, ctx: &Ctx, out: &mut Listing) {
        let t0 = Instant::now();
        if matches!(path, NativePath::Id(..)) && self.root.is_null() {
            self.root = open_dir(&self.root_path, null_mut()).unwrap_or(null_mut());
        }
        let h = match open_dir(path, self.root) {
            Ok(h) => h,
            Err(_) => {
                self.prof.open_ns += t0.elapsed().as_nanos() as u64;
                out.error = true;
                return;
            }
        };
        let mut t = Instant::now();
        self.prof.open_ns += (t - t0).as_nanos() as u64;
        let full = match path {
            NativePath::Path(p) => Some(p.as_slice()),
            NativePath::Id(..) => None,
        };
        let below_dfs = !ctx.local_ntfs() && full.is_some_and(|p| below(p, &ctx.dfs.lock()));
        self.unsized_files.clear();
        let mut first = true;
        // The extended listing was refused for this directory and the plain one is being tried.
        let mut retried = false;
        // No entry so far looked like it comes from a filter driver.
        let mut plain = true;
        loop {
            if ctx.cancelled() {
                // Stopped before the end: the listing is incomplete.
                out.error = true;
                break;
            }
            let class = if self.extd { FILE_ID_EXTD_DIRECTORY_INFORMATION } else { FILE_FULL_DIRECTORY_INFORMATION };
            let mut iosb = IoStatusBlock { status: 0, information: 0 };
            let status = unsafe {
                NtQueryDirectoryFile(h, null_mut(), null(), null(), &mut iosb, self.buf.as_mut_ptr().cast(), BUF_BYTES as u32, class, 0, null(), 0)
            };
            let t1 = Instant::now();
            self.prof.query_ns += (t1 - t).as_nanos() as u64;
            self.prof.queries += 1;
            if status < 0 {
                // An empty volume root has no "." and "..": the first query finds nothing.
                if status == STATUS_NO_MORE_FILES || status == STATUS_NO_SUCH_FILE {
                    break;
                }
                if first && self.extd {
                    // Filesystems without file ids refuse the extended class
                    // with assorted codes: whatever the code, try the plain listing once.
                    self.extd = false;
                    retried = true;
                    continue;
                }
                // The plain class failed as well: the directory is the problem, not the class.
                self.extd |= retried && first;
                out.error = true;
                break;
            }
            first = false;
            let used = iosb.information.min(BUF_BYTES);
            let bytes: &[u8] = unsafe { std::slice::from_raw_parts(self.buf.as_ptr().cast(), used) };
            let dir = Dir { path: full, extd: self.extd, below_dfs };
            let Some(unfiltered) = parse(bytes, &dir, ctx, out, &mut self.unsized_files) else {
                // Nothing a sound file system returns: keep what was read before.
                out.error = true;
                break;
            };
            plain &= unfiltered;
            for (entry, at, len) in self.unsized_files.drain(..) {
                if ctx.cancelled() {
                    break;
                }
                let name = UnicodeString { length: len, maximum_length: len, buffer: bytes[at..].as_ptr().cast() };
                if let Some((_, allocated)) = file_size(&name, h) {
                    out.entries[entry as usize].allocated = allocated;
                }
            }
            t = Instant::now();
            self.prof.parse_ns += (t - t1).as_nanos() as u64;
            // The filesystem packs entries until the next one does not fit:
            // room for another entry left means the directory is exhausted,
            // which saves the system call that would say so. Only NTFS itself
            // is trusted with that: a directory that is a reparse point or holds
            // cloud or projected entries (the "." entry carries the directory's
            // own attributes) is merged by a filter driver, which may return
            // short buffers, so it gets the final query.
            if used + MAX_ENTRY <= BUF_BYTES && self.skip_last && plain {
                break;
            }
        }
        unsafe { NtClose(h) };
        self.prof.close_ns += t.elapsed().as_nanos() as u64;
    }
}

/// FILE_FULL_DIR_INFORMATION: NextEntryOffset@0 FileIndex@4 CreationTime@8
/// LastAccessTime@16 LastWriteTime@24 ChangeTime@32 EndOfFile@40
/// AllocationSize@48 FileAttributes@56 FileNameLength@60 EaSize@64 FileName@68.
/// For reparse points EaSize holds the reparse tag.
/// FILE_ID_EXTD_DIR_INFORMATION is the same up to @64, then ReparsePointTag@68
/// FileId(16 bytes)@72 FileName@88.
///
/// Returns false when an entry carries filter-driver attributes
/// (`ATTR_FILTERED`), None when the buffer ends in the middle of an entry.
fn parse(b: &[u8], dir: &Dir, ctx: &Ctx, out: &mut Listing, unsized_files: &mut Vec<(u32, usize, u16)>) -> Option<bool> {
    let mut off = 0usize;
    let mut seen = 0u32;
    let name_at = if dir.extd { NAME_EXTD } else { NAME_FULL };
    loop {
        if off + name_at > b.len() {
            return None;
        }
        let next = rd_u32(b, off) as usize;
        let attrs = rd_u32(b, off + 56);
        seen |= attrs;
        let name_bytes = rd_u32(b, off + 60) as usize;
        let tag = rd_u32(b, off + if dir.extd { 68 } else { 64 });
        let raw = b.get(off + name_at..)?.get(..name_bytes)?;
        if raw != [b'.', 0] && raw != [b'.', 0, b'.', 0] {
            let write_time = rd_i64(b, off + 24);
            let mtime = if write_time > 0 { write_time / 10_000_000 - EPOCH_DIFF } else { 0 };
            let name_off = out.name_start();
            push_utf16(&mut out.names, raw);
            let reparse = attrs & ATTR_REPARSE != 0;
            if attrs & ATTR_DIRECTORY != 0 {
                // One link deep: a link can lead back to its own namespace. On
                // the server itself the link folders are local and empty.
                let dfs_link = TAGS_DFS.contains(&tag) && !ctx.local_ntfs() && !dir.below_dfs;
                if reparse && tag == TAG_SYMLINK {
                    out.push(name_off, NodeKind::Symlink, 0, 0, mtime, false, None);
                } else if reparse && !holds_content(tag) && !dfs_link {
                    // Junctions, volume mount points and other reparse directories.
                    out.push(name_off, NodeKind::Dir, 0, 0, mtime, true, None);
                } else {
                    let child = if let Some(parent) = dir.path {
                        let mut p = Vec::with_capacity(parent.len() + 1 + name_bytes / 2);
                        p.extend_from_slice(parent);
                        if p.last() != Some(&SLASH) {
                            p.push(SLASH);
                        }
                        p.extend(raw.as_chunks::<2>().0.iter().map(|c| u16::from_le_bytes(*c)));
                        if reparse && dfs_link {
                            ctx.dfs.lock().push(p.clone());
                        }
                        NativePath::Path(p)
                    } else {
                        NativePath::Id(rd_i64(b, off + 72) as u64, rd_i64(b, off + 80) as u64)
                    };
                    out.push(name_off, NodeKind::Dir, 0, 0, mtime, false, Some(child));
                }
            } else if reparse && (tag == TAG_SYMLINK || tag == TAG_MOUNT_POINT) {
                out.push(name_off, NodeKind::Symlink, 0, 0, mtime, false, None);
            } else {
                let eof = rd_i64(b, off + 40).max(0) as u64;
                let alloc = rd_i64(b, off + 48).max(0) as u64;
                // Filesystems without file ids report 0 or all ones: nothing to recognise a hard link by.
                let id = if dir.extd { (rd_i64(b, off + 72) as u64, rd_i64(b, off + 80) as u64) } else { NO_ID };
                let id = if reparse || dir.below_dfs || id.0 == u64::MAX { NO_ID } else { id };
                if eof > 0 && alloc == 0 && attrs & (ATTR_FILTERED | ATTR_SPARSE) == 0 && ctx.local_ntfs() {
                    unsized_files.push((out.entries.len() as u32, off + name_at, name_bytes as u16));
                }
                out.push_file(name_off, eof, alloc, mtime, id);
            }
        }
        if next == 0 {
            break;
        }
        off += next;
    }
    Some(seen & ATTR_FILTERED == 0)
}

/// Append UTF-16LE bytes as UTF-8; unpaired surrogates become U+FFFD.
fn push_utf16(names: &mut String, raw: &[u8]) {
    let units = raw.as_chunks::<2>().0;
    if units.iter().all(|c| c[1] == 0 && c[0] < 0x80) {
        // ASCII, the common case: one byte per unit.
        unsafe { names.as_mut_vec() }.extend(units.iter().map(|c| c[0]));
    } else {
        names.extend(char::decode_utf16(units.iter().map(|c| u16::from_le_bytes(*c))).map(|c| c.unwrap_or('\u{FFFD}')));
    }
}

/// True when `root` is on a local NTFS volume: file ids are MFT record
/// numbers and directories can be opened by id. Network shares report the
/// server's filesystem name, so the drive type is checked as well.
pub fn local_ntfs(root: &Path) -> bool {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{GetDriveTypeW, GetVolumeInformationW, GetVolumePathNameW};
    let abs = std::path::absolute(root).unwrap_or_else(|_| root.to_path_buf());
    let w: Vec<u16> = abs.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut vol = [0u16; 512];
    let mut fs = [0u16; 32];
    unsafe {
        if GetVolumePathNameW(w.as_ptr(), vol.as_mut_ptr(), vol.len() as u32) == 0 {
            return false;
        }
        // 4 = DRIVE_REMOTE.
        if GetDriveTypeW(vol.as_ptr()) == 4 {
            return false;
        }
        if GetVolumeInformationW(vol.as_ptr(), null_mut(), 0, null_mut(), null_mut(), null_mut(), fs.as_mut_ptr(), fs.len() as u32) == 0 {
            return false;
        }
    }
    let end = fs.iter().position(|&c| c == 0).unwrap_or(fs.len());
    String::from_utf16_lossy(&fs[..end]) == "NTFS"
}
