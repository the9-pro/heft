//! macOS and other unix: statfs/getmntinfo, Finder or xdg-open.

use super::{Drive, Refusal, Volume, refuse};
use std::ffi::{CStr, CString};
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::Command;

/// statvfs counts blocks in 32 bits on macOS, which ends at 16 TiB.
#[cfg(target_os = "macos")]
pub fn disk_space(path: &Path) -> Option<(u64, u64)> {
    let c = CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut s: libc::statfs = unsafe { std::mem::zeroed() };
    if unsafe { libc::statfs(c.as_ptr(), &mut s) } != 0 {
        return None;
    }
    let bsize = s.f_bsize as u64;
    Some((s.f_blocks * bsize, s.f_bavail * bsize))
}

#[cfg(not(target_os = "macos"))]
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
fn volumes() -> Vec<Volume> {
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
fn volumes() -> Vec<Volume> {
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

/// The mount table has every answer already.
pub fn drives() -> Vec<Drive> {
    volumes().into_iter().map(|v| Drive { mount_point: v.mount_point.clone(), network: false, removable: v.removable, volume: Some(v) }).collect()
}

pub fn volume(mount_point: &Path) -> Option<Volume> {
    volumes().into_iter().find(|v| v.mount_point == mount_point)
}

/// Refuse a folder that is the root of another file system or (`inside`) holds
/// one: removing it would empty that disk. The scan does not enter such
/// folders, so they look empty in the tree.
fn refuse_mounts(path: &Path, inside: bool) -> io::Result<()> {
    use std::os::unix::fs::MetadataExt;
    let meta = std::fs::symlink_metadata(path)?;
    if !meta.is_dir() {
        return Ok(());
    }
    let dev = meta.dev();
    if let Some(parent) = path.parent() {
        if std::fs::metadata(parent)?.dev() != dev {
            return Err(refuse(Refusal::Mount(path.to_path_buf())));
        }
    }
    let mut dirs = if inside { vec![path.to_path_buf()] } else { Vec::new() };
    while let Some(dir) = dirs.pop() {
        // A folder that cannot be read cannot be emptied either.
        let Ok(list) = std::fs::read_dir(&dir) else { continue };
        for entry in list.flatten() {
            if !entry.file_type()?.is_dir() {
                continue;
            }
            if entry.metadata()?.dev() != dev {
                return Err(refuse(Refusal::Mount(entry.path())));
            }
            dirs.push(entry.path());
        }
    }
    Ok(())
}

/// Through NSFileManager: asking Finder needs a permission the user may
/// decline, and that a signed build does not even get to ask for.
#[cfg(target_os = "macos")]
pub fn trash(path: &Path) -> io::Result<()> {
    use ::trash::macos::{DeleteMethod, TrashContextExtMacos};
    refuse_mounts(path, false)?;
    let mut ctx = trash::TrashContext::default();
    ctx.set_delete_method(DeleteMethod::NsFileManager);
    ctx.delete(path).map_err(|e| {
        refuse(Refusal::MacTrash(match e {
            // "While deleting '...', `trashItemAtURL` failed: <what macOS says>".
            trash::Error::Unknown { description } => description.split_once("failed: ").map_or(description.clone(), |(_, why)| why.to_string()),
            e => e.to_string(),
        }))
    })
}

#[cfg(not(target_os = "macos"))]
pub fn trash(path: &Path) -> io::Result<()> {
    refuse_mounts(path, false)?;
    trash::delete(path).map_err(io::Error::other)
}

pub fn delete(path: &Path) -> io::Result<()> {
    refuse_mounts(path, true)?;
    if std::fs::symlink_metadata(path)?.is_dir() { std::fs::remove_dir_all(path) } else { std::fs::remove_file(path) }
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
