//! Windows: drives, Explorer, ShellExecute, UAC.

use super::Volume;
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
use windows_sys::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows_sys::Win32::System::Com::{COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize};
use windows_sys::Win32::UI::Shell::{SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, ShellExecuteExW, ShellExecuteW};

const DRIVE_REMOVABLE: u32 = 2;
const DRIVE_FIXED: u32 = 3;
const DRIVE_REMOTE: u32 = 4;
const DRIVE_RAMDISK: u32 = 6;
const SW_SHOWNORMAL: i32 = 1;

fn wide(s: impl AsRef<std::ffi::OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain(Some(0)).collect()
}

fn from_wide(buf: &[u16]) -> String {
    let end = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

pub fn volumes() -> Vec<Volume> {
    let mask = unsafe { GetLogicalDrives() };
    let mut out = Vec::new();
    for i in 0..26u32 {
        if mask & (1 << i) == 0 {
            continue;
        }
        let root = format!("{}:\\", (b'A' + i as u8) as char);
        let w = wide(&root);
        let kind = unsafe { GetDriveTypeW(w.as_ptr()) };
        if ![DRIVE_REMOVABLE, DRIVE_FIXED, DRIVE_REMOTE, DRIVE_RAMDISK].contains(&kind) {
            continue;
        }
        let mut label = [0u16; 261];
        let mut fs = [0u16; 261];
        let ok = unsafe {
            GetVolumeInformationW(w.as_ptr(), label.as_mut_ptr(), 261, null_mut(), null_mut(), null_mut(), fs.as_mut_ptr(), 261)
        };
        if ok == 0 {
            // No media (empty card reader) or unreachable network drive.
            continue;
        }
        let (total, free) = disk_space(Path::new(&root)).unwrap_or((0, 0));
        let label = from_wide(&label);
        out.push(Volume {
            name: if label.is_empty() { root.clone() } else { format!("{label} ({})", &root[..2]) },
            mount_point: PathBuf::from(&root),
            file_system: from_wide(&fs),
            total,
            free,
            removable: kind == DRIVE_REMOVABLE,
        });
    }
    out
}

pub fn disk_space(path: &Path) -> Option<(u64, u64)> {
    let w = wide(path);
    let (mut avail, mut total, mut free) = (0u64, 0u64, 0u64);
    let ok = unsafe { GetDiskFreeSpaceExW(w.as_ptr(), &mut avail, &mut total, &mut free) };
    (ok != 0).then_some((total, avail))
}

pub fn volume_used_bytes(path: &Path) -> Option<u64> {
    let abs = std::path::absolute(path).ok()?;
    // A volume root ("C:\\", a share root) has no parent.
    if abs.parent().is_some() {
        return None;
    }
    let w = wide(&abs);
    let (mut avail, mut total, mut free) = (0u64, 0u64, 0u64);
    let ok = unsafe { GetDiskFreeSpaceExW(w.as_ptr(), &mut avail, &mut total, &mut free) };
    (ok != 0).then(|| total.saturating_sub(free))
}

pub fn reveal(path: &Path) -> io::Result<()> {
    // Explorer exits with 1 even on success, so only spawning is checked.
    std::process::Command::new("explorer.exe")
        .raw_arg(format!("/select,\"{}\"", path.display()))
        .spawn()
        .map(|_| ())
}

fn shell_execute(verb: &str, file: &Path, params: &str) -> io::Result<()> {
    let (v, f, p) = (wide(verb), wide(file), wide(params));
    let r = unsafe { ShellExecuteW(null_mut(), v.as_ptr(), f.as_ptr(), p.as_ptr(), null(), SW_SHOWNORMAL) };
    // Values above 32 mean success.
    if r as usize > 32 { Ok(()) } else { Err(io::Error::last_os_error()) }
}

/// Blocks until the shell has started the program (it may show its own
/// dialogs meanwhile), so never call it on the UI thread: the shell pumps
/// window messages there.
pub fn open(path: &Path) -> io::Result<()> {
    // The shell may hand the file to a COM extension, which wants an
    // apartment; a short-lived thread of its own gets one.
    let file = wide(path);
    std::thread::Builder::new()
        .name("heft-open".into())
        .spawn(move || {
            let com = unsafe { CoInitializeEx(null(), (COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) as u32) } >= 0;
            let verb = wide("open");
            let mut info: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
            info.cbSize = size_of::<SHELLEXECUTEINFOW>() as u32;
            // The thread ends right after: finish everything before returning.
            info.fMask = SEE_MASK_NOASYNC;
            info.lpVerb = verb.as_ptr();
            info.lpFile = file.as_ptr();
            info.nShow = SW_SHOWNORMAL;
            let r = if unsafe { ShellExecuteExW(&mut info) } != 0 { Ok(()) } else { Err(io::Error::last_os_error()) };
            if com {
                unsafe { CoUninitialize() };
            }
            r
        })?
        .join()
        .unwrap_or_else(|_| Err(io::Error::other("open failed")))
}

pub fn is_elevated() -> bool {
    unsafe {
        let mut token: HANDLE = null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &mut token) == 0 {
            return false;
        }
        let mut elev = TOKEN_ELEVATION { TokenIsElevated: 0 };
        let mut len = 0u32;
        let ok = GetTokenInformation(
            token,
            TokenElevation,
            (&raw mut elev).cast(),
            std::mem::size_of::<TOKEN_ELEVATION>() as u32,
            &mut len,
        );
        CloseHandle(token);
        ok != 0 && elev.TokenIsElevated != 0
    }
}

pub fn relaunch_elevated() -> io::Result<()> {
    let exe = std::env::current_exe()?;
    let args: Vec<String> = std::env::args()
        .skip(1)
        .map(|a| if a.contains([' ', '\t']) || a.is_empty() { format!("\"{a}\"") } else { a })
        .collect();
    shell_execute("runas", &exe, &args.join(" "))
}
