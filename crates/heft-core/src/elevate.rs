//! Elevation without restarting. PUBLIC CONTRACT.
//!
//! A process cannot raise its own privileges. Instead the app starts a second
//! copy of its executable elevated (one UAC prompt) as a hidden helper and
//! talks to it over a named pipe. The helper lists directories the app was
//! denied, deletes protected files when the user agrees to it, and can read the NTFS MFT. The window, the
//! tree and the scan in progress all stay as they are.
//!
//! Windows only (`elevate/client.rs` describes the pipe scheme). macOS has no
//! equivalent of UAC for file access: `available()` is false there.

use std::ffi::OsString;
use std::io;
use std::path::Path;

#[cfg(windows)]
mod client;
#[cfg(windows)]
mod helper;
#[cfg(windows)]
mod proto;
mod rescan;
#[cfg(all(windows, test))]
mod tests;
#[cfg(windows)]
mod win;

/// Call first thing in `main`. When the process was started as the elevated
/// helper (special arguments), this runs the helper loop until the pipe
/// closes and returns the exit code; the caller must then exit without
/// opening a window. Returns `None` for a normal start.
pub fn helper_main(args: &[OsString]) -> Option<i32> {
    #[cfg(windows)]
    return helper::main(args);
    #[cfg(not(windows))]
    {
        let _ = args;
        None
    }
}

/// True when elevation can be offered: the platform supports the helper and
/// neither this process nor a connected helper is elevated already.
pub fn available() -> bool {
    cfg!(windows) && !active()
}

/// True when privileged access is in place: the process itself is elevated or
/// a helper is connected.
pub fn active() -> bool {
    crate::platform::is_elevated() || helper_connected()
}

/// Start the helper (shows the UAC prompt) and wait until it is connected.
/// Blocks: call from a background thread. ERROR_CANCELLED (1223) when the user
/// declines; `Refusal::Replaced`, without a prompt, when an update has put
/// another file in place of this program: the helper would be the new version.
/// The helper stays for the lifetime of the process and serves every scan.
pub fn request() -> io::Result<()> {
    if active() {
        return Ok(());
    }
    #[cfg(windows)]
    if !win::same_image(unsafe { windows_sys::Win32::System::Threading::GetCurrentProcess() }) {
        return Err(crate::platform::refuse(crate::platform::Refusal::Replaced));
    }
    request_with(&std::env::current_exe()?, true)
}

/// `request` with the helper executable given, optionally started without
/// elevation (same protocol, no extra rights). For tests and tools.
#[doc(hidden)]
pub fn request_with(exe: &Path, elevated: bool) -> io::Result<()> {
    #[cfg(windows)]
    return client::request(exe, elevated);
    #[cfg(not(windows))]
    {
        let _ = (exe, elevated);
        Err(io::ErrorKind::Unsupported.into())
    }
}

/// True while a helper process is connected.
pub fn helper_connected() -> bool {
    #[cfg(windows)]
    return client::connected();
    #[cfg(not(windows))]
    false
}

/// Scanner hook: a directory could not be listed and a helper is connected.
/// Replaces `out` with the helper's listing of the same directory; `out`
/// stays as it is when the helper fails too.
#[cfg(windows)]
pub(crate) fn relist(ctx: &crate::scan::Ctx, path: &crate::scan::NativePath, out: &mut crate::scan::Listing) {
    if let Ok(listing) = client::list_dir(ctx, path) {
        *out = listing;
    }
}

/// `platform::trash` / `delete_permanently` in the connected helper, with
/// administrator rights. Access was given for reading, so only after the user
/// agreed to this removal.
pub fn delete(path: &Path, to_trash: bool) -> io::Result<()> {
    #[cfg(windows)]
    return client::delete(path, to_trash);
    #[cfg(not(windows))]
    {
        let _ = (path, to_trash);
        Err(io::ErrorKind::Unsupported.into())
    }
}

/// MFT scan of a volume in the helper, see `client::mft_scan`.
#[cfg(windows)]
pub(crate) use client::mft_scan;

impl crate::Scan {
    /// Re-list every directory of this scan that failed (access denied, or
    /// never reached because the scan was stopped), merging the results into
    /// the same tree (ancestor totals updated in place, generation bumped,
    /// `Progress` updated, `flags.error` cleared where it worked). On Windows
    /// the listing goes through the privileged path and needs `active()`;
    /// on macOS it is a plain second attempt, for after Full Disk Access was
    /// granted. Returns at once; the work runs on background threads and
    /// `is_finished()` turns false until it is done. Returns false, and does
    /// nothing, while the scan is still running or without privileges.
    pub fn rescan_denied(&self) -> bool {
        rescan::start(self)
    }
}
