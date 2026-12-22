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
#[path = "platform/names.rs"]
pub(crate) mod names;
#[cfg(windows)]
#[path = "platform/shell_menu.rs"]
mod shell_menu;

/// Why Heft did not even try an operation (or, for `MacTrash`, what macOS
/// said). Travels inside the `io::Error`, see [`refusal`]; the app has its own
/// words for each, the texts here are for logs.
#[derive(Clone, Debug)]
pub enum Refusal {
    /// The Recycle Bin cannot take an item with this name; deleting it permanently works.
    BinName,
    /// Explorer and other programs would open another item, or none, by this name.
    ShellName,
    /// The name on disk cannot be told apart from another one, or cannot be written in a path.
    Unclear,
    /// Another disk is mounted at this folder, inside the one to be removed or the same.
    Mount(PathBuf),
    /// Moving to the macOS Trash failed.
    MacTrash(String),
    /// The elevated helper removes neither a whole drive nor the folders Windows, its programs and
    /// the user profiles are in.
    Protected,
    /// The program file was replaced by an update while this process runs.
    Replaced,
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            Refusal::BinName => f.write_str("the Recycle Bin cannot take an item with this name"),
            Refusal::ShellName => f.write_str("other programs cannot open an item with this name"),
            Refusal::Unclear => f.write_str("the name on disk is not one a path can hold"),
            Refusal::Mount(p) => write!(f, "another disk is mounted at {}", p.display()),
            Refusal::MacTrash(e) => f.write_str(e),
            Refusal::Protected => f.write_str("never removed with administrator rights"),
            Refusal::Replaced => f.write_str("the program was updated and has to be restarted"),
        }
    }
}

impl std::error::Error for Refusal {}

pub(crate) fn refuse(why: Refusal) -> io::Error {
    io::Error::other(why)
}

/// The refusal inside an error of this module or of `elevate`.
pub fn refusal(e: &io::Error) -> Option<&Refusal> {
    e.get_ref()?.downcast_ref()
}

#[derive(Clone, Debug, PartialEq)]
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

/// A drive as the system lists it, before the drive itself is asked anything.
#[derive(Clone, Debug, PartialEq)]
pub struct Drive {
    pub mount_point: PathBuf,
    /// A network drive: it may take long to answer, or never do.
    pub network: bool,
    pub removable: bool,
    /// Known already where listing says it all (macOS); else ask [`volume`].
    pub volume: Option<Volume>,
}

/// The real, absolute form of a path as scan roots and tree paths use it: links resolved, letters
/// in their on-disk case, no `\\?\` prefix unless the name needs it. `None` when it does not exist.
pub fn real_path(p: &Path) -> Option<PathBuf> {
    #[cfg(windows)]
    return names::real(p);
    #[cfg(not(windows))]
    std::fs::canonicalize(p).ok()
}

/// What the disk says about the very item a tree path names, links not followed.
pub fn stat(path: &Path) -> io::Result<std::fs::Metadata> {
    #[cfg(windows)]
    return std::fs::symlink_metadata(names::exact(path)?);
    #[cfg(not(windows))]
    std::fs::symlink_metadata(path)
}

/// True when the item is certainly no longer there: the disk says so, and the
/// folder it was in still answers (an unplugged drive or a lost share does not).
pub fn gone(path: &Path) -> bool {
    stat(path).is_err_and(|e| e.kind() == io::ErrorKind::NotFound) && path.parent().is_some_and(|p| stat(p).is_ok())
}

/// The drives a user would want to scan, at once: no drive is asked anything
/// that could block.
pub fn drives() -> Vec<Drive> {
    imp::drives()
}

/// Name, file system and space of one drive; `None` when it does not answer
/// or holds no medium. Blocks for as long as the drive takes.
pub fn volume(mount_point: &Path) -> Option<Volume> {
    imp::volume(mount_point)
}

/// Call at start: a drive without a medium answers with an error instead of a
/// system message box.
pub fn no_drive_prompts() {
    #[cfg(windows)]
    imp::no_drive_prompts();
}

/// Mounted volumes a user would want to scan (no pseudo filesystems).
pub fn volumes() -> Vec<Volume> {
    drives().into_iter().filter_map(|d| d.volume.or_else(|| volume(&d.mount_point))).collect()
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

/// Move to the Recycle Bin / Trash. Never through the elevated helper: when
/// [`needs_admin`] says so, ask the user and call `elevate::delete`.
pub fn trash(path: &Path) -> io::Result<()> {
    imp::trash(path)
}

/// Delete permanently (file, or directory with its contents). As for `trash`,
/// nothing is retried with administrator rights here.
pub fn delete_permanently(path: &Path) -> io::Result<()> {
    imp::delete(path)
}

/// A removal failed for lack of rights, so an administrator could do it.
pub fn needs_admin(e: &io::Error) -> bool {
    // ERROR_ACCESS_DENIED, ERROR_ELEVATION_REQUIRED.
    cfg!(windows) && matches!(e.raw_os_error(), Some(5 | 740))
}

/// A command of the native menu (delete, paste) is still at work in this
/// process, which must not end before it.
pub fn shell_busy() -> bool {
    #[cfg(windows)]
    return shell_menu::busy();
    #[cfg(not(windows))]
    false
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
    /// No native menu for this path (gone, protected, or a name the shell cannot address).
    Failed,
    /// No native menu on this platform: show your own menu.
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
