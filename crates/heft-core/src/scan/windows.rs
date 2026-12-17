//! Windows backend on the NT API: NtOpenFile + NtQueryDirectoryFile
//! (FileIdExtdDirectoryInformation) into a 64 KB buffer. Name, attributes,
//! sizes (logical and allocated), times and the file id come from the
//! listing itself; files are never opened, so cloud placeholders stay as
//! they are.
//!
//! The file id in the listing lets NTFS/ReFS hard links be counted once.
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
use crate::NodeKind;
use std::ffi::c_void;
use std::path::Path;
use std::ptr::{null, null_mut};
use std::sync::atomic::Ordering;
use std::time::Instant;

type Handle = *mut c_void;

/// How to open a directory.
#[derive(Clone)]
pub enum NativePath {
    /// `\??\C:\dir` (NT namespace), no terminating zero.
    Path(Vec<u16>),
    /// 128-bit file id (low, high) on the scan root's volume.
    Id(u64, u64),
}

pub const NAME: &str = "NtQueryDirectoryFile";
/// See the measurements at the top of this file.
pub const MAX_THREADS: usize = 8;

const BUF_BYTES: usize = 64 * 1024;
/// Largest entry: header (88) + 255 UTF-16 units, rounded up.
const MAX_ENTRY: usize = 608;
const ATTR_DIRECTORY: u32 = 0x10;
const ATTR_REPARSE: u32 = 0x400;
const TAG_MOUNT_POINT: u32 = 0xA000_0003;
const TAG_SYMLINK: u32 = 0xA000_000C;
const TAG_ONEDRIVE: u32 = 0x8000_0021;
const SLASH: u16 = b'\\' as u16;
/// Seconds between 1601-01-01 and 1970-01-01.
const EPOCH_DIFF: i64 = 11_644_473_600;

const FILE_LIST_DIRECTORY: u32 = 0x0001;
const SYNCHRONIZE: u32 = 0x0010_0000;
const FILE_SHARE_ALL: u32 = 7;
const FILE_DIRECTORY_FILE: u32 = 0x0001;
const FILE_SYNCHRONOUS_IO_NONALERT: u32 = 0x0020;
const FILE_OPEN_BY_FILE_ID: u32 = 0x2000;
const FILE_OPEN_FOR_BACKUP_INTENT: u32 = 0x4000;
const OBJ_CASE_INSENSITIVE: u32 = 0x40;
const FILE_FULL_DIRECTORY_INFORMATION: u32 = 2;
const FILE_ID_EXTD_DIRECTORY_INFORMATION: u32 = 60;
const STATUS_NO_MORE_FILES: i32 = 0x8000_0006u32 as i32;
const STATUS_NO_SUCH_FILE: i32 = 0xC000_000Fu32 as i32;
/// Attributes of entries that a filter driver serves (cloud placeholders,
/// projected or virtualised files): OFFLINE, RECALL_ON_OPEN, PINNED,
/// UNPINNED, RECALL_ON_DATA_ACCESS, and any reparse point.
const ATTR_FILTERED: u32 = 0x1000 | 0x4_0000 | 0x8_0000 | 0x10_0000 | 0x40_0000 | ATTR_REPARSE;

#[repr(C)]
struct UnicodeString {
    length: u16,
    maximum_length: u16,
    buffer: *const u16,
}

#[repr(C)]
struct ObjectAttributes {
    length: u32,
    root_directory: Handle,
    object_name: *const UnicodeString,
    attributes: u32,
    security_descriptor: *const c_void,
    security_qos: *const c_void,
}

#[repr(C)]
struct IoStatusBlock {
    status: isize,
    information: usize,
}

#[link(name = "ntdll", kind = "raw-dylib")]
unsafe extern "system" {
    fn NtOpenFile(handle: *mut Handle, access: u32, oa: *const ObjectAttributes, iosb: *mut IoStatusBlock, share: u32, options: u32) -> i32;
    #[allow(clippy::too_many_arguments)]
    fn NtQueryDirectoryFile(
        handle: Handle,
        event: Handle,
        apc_routine: *const c_void,
        apc_context: *const c_void,
        iosb: *mut IoStatusBlock,
        buf: *mut c_void,
        len: u32,
        class: u32,
        return_single_entry: u8,
        file_name: *const UnicodeString,
        restart_scan: u8,
    ) -> i32;
    fn NtClose(handle: Handle) -> i32;
}

/// Cloud files placeholders (OneDrive and other sync providers): directories
/// are listed, file contents are never touched.
fn is_cloud(tag: u32) -> bool {
    tag & 0xFFFF_0FFF == 0x9000_001A || tag == TAG_ONEDRIVE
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

/// Open a directory for listing; `root` is the handle ids are relative to.
fn open_dir(path: &NativePath, root: Handle) -> Result<Handle, i32> {
    let id: [u64; 2];
    let (name, root, options) = match path {
        NativePath::Path(p) => (
            UnicodeString { length: (p.len() * 2) as u16, maximum_length: (p.len() * 2) as u16, buffer: p.as_ptr() },
            null_mut(),
            0,
        ),
        NativePath::Id(lo, hi) => {
            id = [*lo, *hi];
            // NTFS takes the 8-byte file reference (16 bytes would mean an
            // object id there); ReFS ids use all 16.
            let len = if *hi == 0 { 8 } else { 16 };
            (UnicodeString { length: len, maximum_length: len, buffer: id.as_ptr().cast() }, root, FILE_OPEN_BY_FILE_ID)
        }
    };
    let oa = ObjectAttributes {
        length: size_of::<ObjectAttributes>() as u32,
        root_directory: root,
        object_name: &name,
        attributes: OBJ_CASE_INSENSITIVE,
        security_descriptor: null(),
        security_qos: null(),
    };
    let mut h: Handle = null_mut();
    let mut iosb = IoStatusBlock { status: 0, information: 0 };
    let status = unsafe {
        NtOpenFile(
            &mut h,
            FILE_LIST_DIRECTORY | SYNCHRONIZE,
            &oa,
            &mut iosb,
            FILE_SHARE_ALL,
            FILE_DIRECTORY_FILE | FILE_SYNCHRONOUS_IO_NONALERT | FILE_OPEN_FOR_BACKUP_INTENT | options,
        )
    };
    if status < 0 { Err(status) } else { Ok(h) }
}

pub struct Lister {
    buf: Vec<u64>,
    /// Handle of the scan root, the anchor for opens by file id.
    root: Handle,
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
}

impl Lister {
    pub fn new(ctx: &Ctx) -> Self {
        let root = open_dir(&ctx.root, null_mut()).unwrap_or(null_mut());
        Lister { buf: vec![0u64; BUF_BYTES / 8], root, extd: true, skip_last: ctx.local_ntfs(), prof: ListerProf::default() }
    }

    pub fn list(&mut self, path: &NativePath, ctx: &Ctx, out: &mut Listing) {
        let t0 = Instant::now();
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
            let dir = Dir { path: full, extd: self.extd };
            plain &= parse(bytes, &dir, ctx, out);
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
/// Returns false when an entry carries filter-driver attributes (`ATTR_FILTERED`).
fn parse(b: &[u8], dir: &Dir, ctx: &Ctx, out: &mut Listing) -> bool {
    let mut off = 0usize;
    let mut seen = 0u32;
    let (mut dup_links, mut dup_bytes) = (0u64, 0u64);
    loop {
        let next = rd_u32(b, off) as usize;
        let attrs = rd_u32(b, off + 56);
        seen |= attrs;
        let name_bytes = rd_u32(b, off + 60) as usize;
        let (tag, name_at) = if dir.extd { (rd_u32(b, off + 68), 88) } else { (rd_u32(b, off + 64), 68) };
        let raw = &b[off + name_at..off + name_at + name_bytes];
        if raw != [b'.', 0] && raw != [b'.', 0, b'.', 0] {
            let write_time = rd_i64(b, off + 24);
            let mtime = if write_time > 0 { write_time / 10_000_000 - EPOCH_DIFF } else { 0 };
            let name_off = out.name_start();
            push_utf16(&mut out.names, raw);
            let reparse = attrs & ATTR_REPARSE != 0;
            if attrs & ATTR_DIRECTORY != 0 {
                if reparse && tag == TAG_SYMLINK {
                    out.push(name_off, NodeKind::Symlink, 0, 0, mtime, false, None);
                } else if reparse && !is_cloud(tag) {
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
                        NativePath::Path(p)
                    } else {
                        NativePath::Id(rd_i64(b, off + 72) as u64, rd_i64(b, off + 80) as u64)
                    };
                    out.push(name_off, NodeKind::Dir, 0, 0, mtime, false, Some(child));
                }
            } else if reparse && (tag == TAG_SYMLINK || tag == TAG_MOUNT_POINT) {
                out.push(name_off, NodeKind::Symlink, 0, 0, mtime, false, None);
            } else {
                let mut eof = rd_i64(b, off + 40).max(0) as u64;
                let mut alloc = rd_i64(b, off + 48).max(0) as u64;
                // Filesystems without file ids report 0 or all ones: nothing to deduplicate by.
                let (lo, hi) = if dir.extd { (rd_i64(b, off + 72) as u64, rd_i64(b, off + 80) as u64) } else { (0, 0) };
                if !reparse && (lo, hi) != (0, 0) && lo != u64::MAX {
                    // Hard links: the first link seen keeps the size, later ones count 0.
                    let first = if hi == 0 && ctx.local_ntfs() {
                        ctx.links.first_dense(lo & 0x0000_FFFF_FFFF_FFFF)
                    } else {
                        ctx.links.first_sparse(lo, hi)
                    };
                    if !first {
                        dup_links += 1;
                        dup_bytes += alloc;
                        eof = 0;
                        alloc = 0;
                    }
                }
                out.push(name_off, NodeKind::File, eof, alloc, mtime, false, None);
            }
        }
        if next == 0 {
            break;
        }
        off += next;
    }
    if dup_links > 0 {
        ctx.prof.dup_links.fetch_add(dup_links, Ordering::Relaxed);
        ctx.prof.dup_bytes.fetch_add(dup_bytes, Ordering::Relaxed);
    }
    seen & ATTR_FILTERED == 0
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
