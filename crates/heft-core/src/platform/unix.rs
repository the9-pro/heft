//! macOS and other unix: statfs/getmntinfo, Finder or xdg-open.

use super::Volume;
use std::ffi::{CStr, CString};
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::Command;

pub fn disk_space(path: &Path) -> Option<(u64, u64)> {
    let c = CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statvfs(c.as_ptr(), &mut s) } != 0 {
        return None;
    }
    let frag = s.f_frsize as u64;
    Some((s.f_blocks as u64 * frag, s.f_bavail as u64 * frag))
}

pub fn volume_used_bytes(path: &Path) -> Option<u64> {
    // APFS volumes share one container and files share blocks (clones), so
    // "used minus found" means nothing there.
    if cfg!(target_os = "macos") {
        return None;
    }
    use std::os::unix::fs::MetadataExt;
    let abs = std::path::absolute(path).ok()?;
    let dev = std::fs::metadata(&abs).ok()?.dev();
    // A mount point sits on another device than its parent.
    if let Some(parent) = abs.parent() {
        if std::fs::metadata(parent).ok()?.dev() == dev {
            return None;
        }
    }
    let c = CString::new(abs.as_os_str().as_bytes()).ok()?;
    let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statvfs(c.as_ptr(), &mut s) } != 0 {
        return None;
    }
    Some((s.f_blocks as u64).saturating_sub(s.f_bfree as u64) * s.f_frsize as u64)
}

#[cfg(target_os = "macos")]
pub fn volumes() -> Vec<Volume> {
    let mut buf: *mut libc::statfs = std::ptr::null_mut();
    let n = unsafe { libc::getmntinfo(&mut buf, libc::MNT_NOWAIT) };
    if n <= 0 || buf.is_null() {
        return Vec::new();
    }
    let mounts = unsafe { std::slice::from_raw_parts(buf, n as usize) };
    let mut out = Vec::new();
    for m in mounts {
        let to_str = |s: &[libc::c_char]| unsafe { CStr::from_ptr(s.as_ptr()) }.to_string_lossy().into_owned();
        let mount = to_str(&m.f_mntonname);
        let fs = to_str(&m.f_fstypename);
        // "/" plus user-visible volumes; skip system helper volumes and pseudo filesystems.
        let user_visible = mount == "/" || (mount.starts_with("/Volumes/") && !mount[9..].contains('/'));
        if !user_visible || matches!(fs.as_str(), "devfs" | "autofs" | "nullfs") {
            continue;
        }
        let bsize = m.f_bsize as u64;
        out.push(Volume {
            name: if mount == "/" { "Macintosh HD".into() } else { mount[9..].to_string() },
            mount_point: PathBuf::from(&mount),
            file_system: fs.to_uppercase(),
            total: m.f_blocks * bsize,
            free: m.f_bavail * bsize,
            // MNT_REMOVABLE (0x200, sys/mount.h) or not local (network shares).
            removable: m.f_flags & 0x0000_0200 != 0 || m.f_flags & libc::MNT_LOCAL as u32 == 0,
        });
    }
    out
}

#[cfg(not(target_os = "macos"))]
pub fn volumes() -> Vec<Volume> {
    let mounts = std::fs::read_to_string("/proc/mounts").unwrap_or_default();
    let mut out = Vec::new();
    for line in mounts.lines() {
        let mut it = line.split_whitespace();
        let (Some(dev), Some(mount), Some(fs)) = (it.next(), it.next(), it.next()) else { continue };
        if !dev.starts_with("/dev/") || mount.starts_with("/boot") || mount.starts_with("/snap") {
            continue;
        }
        let mount = mount.replace("\\040", " ");
        let (total, free) = disk_space(Path::new(&mount)).unwrap_or((0, 0));
        out.push(Volume {
            name: mount.clone(),
            mount_point: PathBuf::from(&mount),
            file_system: fs.to_string(),
            total,
            free,
            removable: mount.starts_with("/media") || mount.starts_with("/run/media"),
        });
    }
    out
}

fn spawn(cmd: &str, args: &[&std::ffi::OsStr]) -> io::Result<()> {
    Command::new(cmd).args(args).spawn().map(|_| ())
}

pub fn reveal(path: &Path) -> io::Result<()> {
    if cfg!(target_os = "macos") {
        spawn("open", &["-R".as_ref(), path.as_os_str()])
    } else {
        let dir = path.parent().unwrap_or(path);
        spawn("xdg-open", &[dir.as_os_str()])
    }
}

pub fn open(path: &Path) -> io::Result<()> {
    spawn(if cfg!(target_os = "macos") { "open" } else { "xdg-open" }, &[path.as_os_str()])
}

pub fn is_elevated() -> bool {
    unsafe { libc::geteuid() == 0 }
}

pub fn relaunch_elevated() -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}
