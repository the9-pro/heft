//! macOS backend: getattrlistbulk returns name, type, mtime, sizes, device
//! and inode of many entries per call.
//!
//! Buffer layout per entry (see getattrlistbulk(2)): u32 length, then
//! attribute_set_t of returned attributes (5 x u32), then ATTR_CMN_ERROR
//! (u32, only when returned), then the other returned attributes in bit
//! order: common (NAME attrreference, DEVID i32, OBJTYPE u32, MODTIME
//! timespec, FILEID u64), then dir (MOUNTSTATUS u32), then file (LINKCOUNT u32, TOTALSIZE i64,
//! ALLOCSIZE i64). Attributes that were not returned take no space.
//! attrreference offsets are relative to the attrreference itself.

use super::prof::ListerProf;
use super::{Ctx, Listing};
use crate::NodeKind;
use std::ffi::{CString, c_int, c_void};
use std::path::Path;

pub type NativePath = Vec<u8>;
pub const NAME: &str = "getattrlistbulk";
/// Measured on an M5 Pro (18 cores, APFS, "/" with 5.8M files in 1.08M
/// directories): 4 threads 32.6 s, 8: 25.1 s, 12: 21.1 s, 16: 20.5 s.
pub const MAX_THREADS: usize = 12;

const BUF_BYTES: usize = 256 * 1024;

const ATTR_BIT_MAP_COUNT: u16 = 5;
const ATTR_CMN_NAME: u32 = 0x0000_0001;
const ATTR_CMN_DEVID: u32 = 0x0000_0002;
const ATTR_CMN_OBJTYPE: u32 = 0x0000_0008;
const ATTR_CMN_MODTIME: u32 = 0x0000_0400;
const ATTR_CMN_FILEID: u32 = 0x0200_0000;
const ATTR_CMN_ERROR: u32 = 0x2000_0000;
const ATTR_CMN_RETURNED_ATTRS: u32 = 0x8000_0000;
const ATTR_DIR_MOUNTSTATUS: u32 = 0x0000_0008;
const DIR_MNTSTATUS_MNTPOINT: u32 = 0x0000_0001;
const ATTR_FILE_LINKCOUNT: u32 = 0x0000_0001;
const ATTR_FILE_TOTALSIZE: u32 = 0x0000_0002;
const ATTR_FILE_ALLOCSIZE: u32 = 0x0000_0004;

const VREG: u32 = 1;
const VDIR: u32 = 2;
const VLNK: u32 = 5;

/// The data volume, mounted below the sealed system volume.
const DATA_VOLUME: &[u8] = b"/System/Volumes/Data";

#[repr(C)]
struct AttrList {
    bitmapcount: u16,
    reserved: u16,
    commonattr: u32,
    volattr: u32,
    dirattr: u32,
    fileattr: u32,
    forkattr: u32,
}

unsafe extern "C" {
    fn getattrlistbulk(dirfd: c_int, attr_list: *mut c_void, attr_buf: *mut c_void, attr_buf_size: usize, options: u64) -> c_int;
}

pub fn root_path(p: &Path) -> NativePath {
    use std::os::unix::ffi::OsStrExt;
    let abs = std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
    abs.as_os_str().as_bytes().to_vec()
}

pub struct Lister {
    buf: Vec<u64>,
    /// Firmlinked directories of "/" (from /usr/share/firmlinks), e.g.
    /// /Users: they are entered, so the tree looks like the Finder's.
    firmlinks: Vec<Vec<u8>>,
    /// Where the firmlinks point to on the data volume, e.g.
    /// /System/Volumes/Data/Users: skipped there, or they would count twice.
    firm_targets: Vec<Vec<u8>>,
    /// Devices the scan may list: the root's, plus the data volume for "/".
    devices: [i64; 2],
    pub(crate) prof: ListerProf,
}

fn rd_u32(b: &[u8], off: usize) -> u32 {
    u32::from_ne_bytes(b[off..off + 4].try_into().unwrap())
}

fn rd_i32(b: &[u8], off: usize) -> i32 {
    i32::from_ne_bytes(b[off..off + 4].try_into().unwrap())
}

fn rd_i64(b: &[u8], off: usize) -> i64 {
    i64::from_ne_bytes(b[off..off + 8].try_into().unwrap())
}

fn rd_u64(b: &[u8], off: usize) -> u64 {
    u64::from_ne_bytes(b[off..off + 8].try_into().unwrap())
}

impl Lister {
    pub fn new(ctx: &Ctx) -> Self {
        let (mut firmlinks, mut firm_targets) = (Vec::new(), Vec::new());
        if ctx.root_is_slash {
            // Lines of "/Users<TAB>Users": path, then its place on the data volume.
            for line in std::fs::read("/usr/share/firmlinks").unwrap_or_default().split(|&c| c == b'\n') {
                let mut cols = line.split(|&c| c == b'\t');
                let (Some(from), Some(to)) = (cols.next(), cols.next()) else { continue };
                if from.starts_with(b"/") && !to.is_empty() {
                    firmlinks.push(from.to_vec());
                    firm_targets.push([DATA_VOLUME, b"/", to].concat());
                }
            }
        }
        let dev_of = |p: &[u8]| {
            use std::os::unix::ffi::OsStrExt;
            use std::os::unix::fs::MetadataExt;
            std::fs::metadata(std::ffi::OsStr::from_bytes(p)).map_or(-1, |m| m.dev() as i64)
        };
        let root_dev = dev_of(&ctx.root);
        let devices = [root_dev, if ctx.root_is_slash { dev_of(DATA_VOLUME) } else { root_dev }];
        Lister { buf: vec![0u64; BUF_BYTES / 8], firmlinks, firm_targets, devices, prof: ListerProf::default() }
    }

    pub fn list(&mut self, path: &NativePath, ctx: &Ctx, out: &mut Listing) {
        let Ok(c) = CString::new(path.clone()) else {
            out.error = true;
            return;
        };
        let fd = unsafe { libc::open(c.as_ptr(), libc::O_RDONLY | libc::O_DIRECTORY | libc::O_CLOEXEC) };
        if fd < 0 {
            out.error = true;
            return;
        }
        let mut st: libc::stat = unsafe { std::mem::zeroed() };
        let dir_dev = if unsafe { libc::fstat(fd, &mut st) } == 0 { st.st_dev as i64 } else { -1 };
        // Some mounted volumes (/System/Volumes/Preboot, disk images) do not
        // report a mount status in their parent's listing; the device of the
        // opened directory tells.
        if !ctx.cross_filesystems && !self.devices.contains(&dir_dev) {
            out.boundary = true;
            unsafe { libc::close(fd) };
            return;
        }
        let mut al = AttrList {
            bitmapcount: ATTR_BIT_MAP_COUNT,
            reserved: 0,
            commonattr: ATTR_CMN_RETURNED_ATTRS
                | ATTR_CMN_NAME
                | ATTR_CMN_ERROR
                | ATTR_CMN_DEVID
                | ATTR_CMN_OBJTYPE
                | ATTR_CMN_MODTIME
                | ATTR_CMN_FILEID,
            volattr: 0,
            dirattr: ATTR_DIR_MOUNTSTATUS,
            fileattr: ATTR_FILE_LINKCOUNT | ATTR_FILE_TOTALSIZE | ATTR_FILE_ALLOCSIZE,
            forkattr: 0,
        };
        loop {
            if ctx.cancelled() {
                // Stopped before the end: the listing is incomplete.
                out.error = true;
                break;
            }
            let n = unsafe {
                getattrlistbulk(fd, (&raw mut al).cast(), self.buf.as_mut_ptr().cast(), BUF_BYTES, 0)
            };
            if n < 0 {
                out.error = true;
                break;
            }
            if n == 0 {
                break;
            }
            let bytes: &[u8] = unsafe { std::slice::from_raw_parts(self.buf.as_ptr().cast(), BUF_BYTES) };
            let mut off = 0usize;
            for _ in 0..n {
                let len = rd_u32(bytes, off) as usize;
                self.entry(&bytes[off..off + len], path, dir_dev, ctx, out);
                off += len;
            }
        }
        unsafe { libc::close(fd) };
    }

    fn entry(&self, e: &[u8], parent: &[u8], dir_dev: i64, ctx: &Ctx, out: &mut Listing) {
        let common = rd_u32(e, 4);
        let dir = rd_u32(e, 12);
        let file = rd_u32(e, 16);
        let mut p = 24; // length (4) + attribute_set_t (20)
        if common & ATTR_CMN_ERROR != 0 {
            let err = rd_u32(e, p);
            p += 4;
            if err != 0 {
                return;
            }
        }
        let mut name: &[u8] = &[];
        if common & ATTR_CMN_NAME != 0 {
            let start = (p as i64 + rd_i32(e, p) as i64) as usize;
            let len = rd_u32(e, p + 4) as usize;
            // attr_length counts the terminating NUL.
            name = &e[start..start + len.saturating_sub(1)];
            p += 8;
        }
        let mut dev = dir_dev;
        if common & ATTR_CMN_DEVID != 0 {
            dev = rd_i32(e, p) as i64;
            p += 4;
        }
        let mut objtype = 0;
        if common & ATTR_CMN_OBJTYPE != 0 {
            objtype = rd_u32(e, p);
            p += 4;
        }
        let mut mtime = 0;
        if common & ATTR_CMN_MODTIME != 0 {
            mtime = rd_i64(e, p);
            p += 16; // struct timespec
        }
        let mut ino = 0;
        if common & ATTR_CMN_FILEID != 0 {
            ino = rd_u64(e, p);
            p += 8;
        }
        // The entry carries the covered directory's DEVID, so mount points are
        // only recognisable by their mount status.
        let mut mountpoint = false;
        if dir & ATTR_DIR_MOUNTSTATUS != 0 {
            mountpoint = rd_u32(e, p) & DIR_MNTSTATUS_MNTPOINT != 0;
            p += 4;
        }
        let mut nlink = 1;
        if file & ATTR_FILE_LINKCOUNT != 0 {
            nlink = rd_u32(e, p);
            p += 4;
        }
        let mut size = 0u64;
        if file & ATTR_FILE_TOTALSIZE != 0 {
            size = rd_i64(e, p).max(0) as u64;
            p += 8;
        }
        let mut alloc = 0u64;
        if file & ATTR_FILE_ALLOCSIZE != 0 {
            alloc = rd_i64(e, p).max(0) as u64;
        }
        if name.is_empty() || name == b"." || name == b".." {
            return;
        }
        let name_off = out.name_start();
        out.names.push_str(&String::from_utf8_lossy(name));
        match objtype {
            VDIR => {
                let mut child = Vec::with_capacity(parent.len() + 1 + name.len());
                child.extend_from_slice(parent);
                if child.last() != Some(&b'/') {
                    child.push(b'/');
                }
                child.extend_from_slice(name);
                let firmlink = ctx.root_is_slash && self.firmlinks.iter().any(|f| *f == child);
                let firm_target = ctx.root_is_slash && self.firm_targets.iter().any(|f| *f == child);
                let enter = !firm_target
                    && (firmlink
                        || (dev == dir_dev && !mountpoint)
                        || ctx.cross_filesystems
                        || (ctx.root_is_slash && child == DATA_VOLUME));
                out.push(name_off, NodeKind::Dir, 0, 0, mtime, !enter, enter.then_some(child));
            }
            VREG => {
                if nlink > 1 && !ctx.first_link(dev as u64, ino) {
                    // Further hard links of a file already counted.
                    out.push(name_off, NodeKind::File, 0, 0, mtime, false, None);
                } else {
                    out.push(name_off, NodeKind::File, size, alloc, mtime, false, None);
                }
            }
            VLNK => out.push(name_off, NodeKind::Symlink, 0, 0, mtime, false, None),
            _ => out.push(name_off, NodeKind::Other, 0, 0, mtime, false, None),
        }
    }
}
