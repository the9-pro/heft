//! Generic unix backend: readdir plus lstat per entry (std does fstatat).
//! Allocated size is st_blocks * 512.

use super::prof::ListerProf;
use super::{Ctx, Listing};
use crate::NodeKind;
use std::ffi::OsStr;
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::fs::MetadataExt;
use std::path::Path;

pub type NativePath = Vec<u8>;
pub const NAME: &str = "readdir+fstatat";
pub const MAX_THREADS: usize = 8;

pub fn root_path(p: &Path) -> NativePath {
    let abs = std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf());
    abs.as_os_str().as_bytes().to_vec()
}

pub struct Lister {
    pub(crate) prof: ListerProf,
}

impl Lister {
    pub fn new(_ctx: &Ctx) -> Self {
        Lister { prof: ListerProf::default() }
    }

    pub fn list(&mut self, path: &NativePath, ctx: &Ctx, out: &mut Listing) {
        let dir = Path::new(OsStr::from_bytes(path));
        let dir_dev = std::fs::symlink_metadata(dir).map(|m| m.dev()).unwrap_or(0);
        let Ok(rd) = std::fs::read_dir(dir) else {
            out.error = true;
            return;
        };
        for entry in rd {
            if ctx.cancelled() {
                // Stopped before the end: the listing is incomplete.
                out.error = true;
                return;
            }
            let Ok(entry) = entry else {
                out.error = true;
                continue;
            };
            // DirEntry::metadata does not follow symlinks on unix.
            let Ok(m) = entry.metadata() else { continue };
            let name = entry.file_name();
            let name_off = out.name_start();
            out.names.push_str(&name.to_string_lossy());
            let ft = m.file_type();
            if ft.is_dir() {
                let enter = m.dev() == dir_dev || ctx.cross_filesystems;
                let child = enter.then(|| entry.path().into_os_string().into_vec());
                out.push(name_off, NodeKind::Dir, 0, 0, m.mtime(), !enter, child);
            } else if ft.is_file() {
                let counted = m.nlink() <= 1 || ctx.first_link(m.dev(), m.ino());
                let (size, alloc) = if counted { (m.len(), m.blocks() * 512) } else { (0, 0) };
                out.push(name_off, NodeKind::File, size, alloc, m.mtime(), false, None);
            } else if ft.is_symlink() {
                out.push(name_off, NodeKind::Symlink, 0, 0, m.mtime(), false, None);
            } else {
                out.push(name_off, NodeKind::Other, 0, 0, m.mtime(), false, None);
            }
        }
    }
}
