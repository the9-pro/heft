//! OS integration: volumes, file manager, trash. PUBLIC CONTRACT.

use std::io;
use std::path::{Path, PathBuf};

#[cfg(windows)]
#[path = "platform/windows.rs"]
mod imp;
#[cfg(unix)]
#[path = "platform/unix.rs"]
mod imp;
#[cfg(windows)]
#[path = "platform/shell_menu.rs"]
mod shell_menu;

#[derive(Clone, Debug)]
pub struct Volume {
    /// Display name: volume label, or the mount point when there is none.
    pub name: String,
    /// "C:\\" on Windows, "/" or "/Volumes/X" on macOS.
    pub mount_point: PathBuf,
    /// Filesystem name: "NTFS", "APFS", ...
    pub file_system: String,
    pub total: u64,
    pub free: u64,
    pub removable: bool,
}

/// The real, absolute form of a path as scan roots and tree paths use it: links resolved, letters
/// in their on-disk case, no `\\?\` prefix (UNC paths keep theirs). `None` when it does not exist.
pub fn real_path(p: &Path) -> Option<PathBuf> {
    let p = std::fs::canonicalize(p).ok()?;
    let s = p.to_string_lossy();
    Some(match s.strip_prefix(r"\\?\") {
        Some(rest) if !rest.starts_with("UNC") => PathBuf::from(rest),
        _ => p,
    })
}

/// Mounted volumes a user would want to scan (no pseudo filesystems).
pub fn volumes() -> Vec<Volume> {
    imp::volumes()
}

/// Total and free (available to the user) bytes of the volume that holds `path`.
pub fn disk_space(path: &Path) -> Option<(u64, u64)> {
    imp::disk_space(path)
}

/// Bytes in use on the volume when `path` is the root of one (a drive root
/// on Windows, a mount point elsewhere); `None` for any other path.
pub fn volume_used_bytes(path: &Path) -> Option<u64> {
    imp::volume_used_bytes(path)
}

/// Show the item selected in Explorer / Finder.
pub fn reveal(path: &Path) -> io::Result<()> {
    imp::reveal(path)
}

/// Open with the default application.
pub fn open(path: &Path) -> io::Result<()> {
    imp::open(path)
}

/// Move to the Recycle Bin / Trash.
pub fn trash(path: &Path) -> io::Result<()> {
    // core-elevate hook: on failure the elevated helper tries, when one is connected.
    trash::delete(path).map_err(io::Error::other).or_else(|e| crate::elevate::retry_delete(path, true, e))
}

/// Delete permanently (file, or directory with its contents).
pub fn delete_permanently(path: &Path) -> io::Result<()> {
    // core-elevate hook: on failure the elevated helper tries, when one is connected.
    delete_local(path).or_else(|e| crate::elevate::retry_delete(path, false, e))
}

fn delete_local(path: &Path) -> io::Result<()> {
    let meta = std::fs::symlink_metadata(path)?;
    if meta.is_dir() {
        return std::fs::remove_dir_all(path);
    }
    // Junctions and directory symlinks: remove only the link, which needs RemoveDirectory on Windows.
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if meta.file_attributes() & 0x10 != 0 {
            return std::fs::remove_dir(path);
        }
    }
    std::fs::remove_file(path)
}

/// True when the process runs elevated (Administrator / root).
/// Asked once: it cannot change while the process lives, and the UI asks every frame.
pub fn is_elevated() -> bool {
    static ELEVATED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ELEVATED.get_or_init(imp::is_elevated)
}

/// Relaunch the application elevated (UAC prompt on Windows) and return
/// Ok when the new process was started; the caller then quits.
pub fn relaunch_elevated() -> io::Result<()> {
    imp::relaunch_elevated()
}

/// One extra entry shown above the native shell items.
#[derive(Clone, Debug)]
pub struct MenuItem {
    /// Returned in `ShellMenuResult::Extra` when chosen. Use small numbers (1..=200).
    pub id: u32,
    pub label: String,
    pub separator_before: bool,
    pub enabled: bool,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum ShellMenuResult {
    /// One of the caller's `extra` items was chosen.
    Extra(u32),
    /// A native shell verb was chosen and has been invoked (the item may be gone or renamed now).
    Shell,
    Cancelled,
    /// No native menu on this platform or for this path: show your own menu.
    Unsupported,
}

/// Show the native file manager context menu for `path` (Windows: the Explorer
/// shell menu via IContextMenu, with `extra` items on top) at screen
/// coordinates in physical pixels. Blocks until the menu closes, so call it
/// from a background thread: the menu itself runs on a thread of its own and
/// the UI thread keeps rendering meanwhile. `parent_hwnd` is the raw HWND of
/// the app window (0: none); it gets the keyboard focus back afterwards.
/// Other platforms return `Unsupported`. PUBLIC CONTRACT.
pub fn shell_context_menu(path: &Path, parent_hwnd: isize, screen_x: i32, screen_y: i32, extra: &[MenuItem]) -> ShellMenuResult {
    #[cfg(windows)]
    {
        shell_menu::show(path, parent_hwnd, screen_x, screen_y, extra)
    }
    #[cfg(not(windows))]
    {
        let _ = (path, parent_hwnd, screen_x, screen_y, extra);
        ShellMenuResult::Unsupported
    }
}
