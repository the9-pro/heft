//! Windows: drives, Explorer, ShellExecute, UAC.

use super::{Drive, Refusal, Volume, names};
use std::io;
use std::os::windows::ffi::OsStrExt;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{CloseHandle, ERROR_ACCESS_DENIED, ERROR_SHARING_VIOLATION, HANDLE};
use windows_sys::Win32::Security::{GetTokenInformation, TOKEN_ELEVATION, TOKEN_QUERY, TokenElevation};
use windows_sys::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetDriveTypeW, GetLogicalDrives, GetVolumeInformationW};
use windows_sys::Win32::System::Diagnostics::Debug::{SEM_FAILCRITICALERRORS, SEM_NOOPENFILEERRORBOX, SetErrorMode};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
use windows_sys::Win32::System::Com::{COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoUninitialize};
use windows_sys::Win32::UI::Shell::{
    COPYENGINE_E_ACCESS_DENIED_DEST, COPYENGINE_E_ACCESS_DENIED_SRC, COPYENGINE_E_REQUIRES_ELEVATION, COPYENGINE_E_SHARING_VIOLATION_DEST,
    COPYENGINE_E_SHARING_VIOLATION_SRC, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, ShellExecuteExW, ShellExecuteW,
};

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

pub fn no_drive_prompts() {
    unsafe { SetErrorMode(SEM_FAILCRITICALERRORS | SEM_NOOPENFILEERRORBOX) };
}

/// Letters and types come from the system, not from the drives.
pub fn drives() -> Vec<Drive> {
    let mask = unsafe { GetLogicalDrives() };
    (0..26u8)
        .filter(|i| mask & (1 << i) != 0)
        .filter_map(|i| {
            let root = format!("{}:\\", (b'A' + i) as char);
            let kind = unsafe { GetDriveTypeW(wide(&root).as_ptr()) };
            [DRIVE_REMOVABLE, DRIVE_FIXED, DRIVE_REMOTE, DRIVE_RAMDISK].contains(&kind).then(|| Drive {
                mount_point: root.into(),
                network: kind == DRIVE_REMOTE,
                removable: kind == DRIVE_REMOVABLE,
                volume: None,
            })
        })
        .collect()
}

pub fn volume(root: &Path) -> Option<Volume> {
    let w = dir_wide(root);
    let mut label = [0u16; 261];
    let mut fs = [0u16; 261];
    let ok = unsafe {
        GetVolumeInformationW(w.as_ptr(), label.as_mut_ptr(), 261, null_mut(), null_mut(), null_mut(), fs.as_mut_ptr(), 261)
    };
    if ok == 0 {
        // No media (empty card reader) or unreachable network drive.
        return None;
    }
    let (total, free) = disk_space(root).unwrap_or((0, 0));
    let label = from_wide(&label);
    let name = root.display().to_string();
    Some(Volume {
        name: if label.is_empty() { name } else { format!("{label} ({})", name.trim_end_matches('\\')) },
        mount_point: root.to_path_buf(),
        file_system: from_wide(&fs),
        total,
        free,
        removable: unsafe { GetDriveTypeW(w.as_ptr()) } == DRIVE_REMOVABLE,
    })
}

/// With the closing backslash that share roots (`\\server\share\`) must have.
fn dir_wide(path: &Path) -> Vec<u16> {
    let mut s = path.as_os_str().to_os_string();
    if !s.as_encoded_bytes().ends_with(b"\\") {
        s.push("\\");
    }
    wide(s)
}

pub fn disk_space(path: &Path) -> Option<(u64, u64)> {
    let w = dir_wide(path);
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
    let w = dir_wide(&abs);
    let (mut avail, mut total, mut free) = (0u64, 0u64, 0u64);
    let ok = unsafe { GetDiskFreeSpaceExW(w.as_ptr(), &mut avail, &mut total, &mut free) };
    (ok != 0).then(|| total.saturating_sub(free))
}

pub fn trash(path: &Path) -> io::Result<()> {
    let path = names::for_shell(path, Refusal::BinName)?;
    trash::delete(path).map_err(|e| match e {
        trash::Error::Os { code, description } => shell_error(code, &description),
        trash::Error::Unknown { description } => io::Error::other(description),
        // The crate drops the reason, which says whether an administrator could do it.
        trash::Error::CanonicalizePath { ref original } => original.canonicalize().err().unwrap_or_else(|| io::Error::other(e)),
        e => io::Error::other(e),
    })
}

/// A failure of the shell as the system error it stands for, whose text is in the person's language.
fn shell_error(code: i32, description: &str) -> io::Error {
    let system = match code {
        COPYENGINE_E_ACCESS_DENIED_SRC | COPYENGINE_E_ACCESS_DENIED_DEST | COPYENGINE_E_REQUIRES_ELEVATION => ERROR_ACCESS_DENIED as i32,
        COPYENGINE_E_SHARING_VIOLATION_SRC | COPYENGINE_E_SHARING_VIOLATION_DEST => ERROR_SHARING_VIOLATION as i32,
        // HRESULT_FROM_WIN32.
        c if c as u32 >> 16 == 0x8007 => c & 0xFFFF,
        // The system has no text for the copy engine's codes; the crate says "windows error: <path>: <reason>".
        c if c as u32 >> 16 == 0x8027 => return io::Error::other(description.rsplit(": ").next().unwrap_or(description).to_string()),
        c => c,
    };
    io::Error::from_raw_os_error(system)
}

pub fn delete(path: &Path) -> io::Result<()> {
    use std::os::windows::fs::MetadataExt;
    let path = names::exact(path)?;
    let meta = std::fs::symlink_metadata(&path)?;
    if meta.is_dir() {
        return std::fs::remove_dir_all(path);
    }
    // Junctions and directory symlinks: remove only the link, which needs RemoveDirectory.
    if meta.file_attributes() & 0x10 != 0 {
        return std::fs::remove_dir(path);
    }
    std::fs::remove_file(path)
}

pub fn reveal(path: &Path) -> io::Result<()> {
    let mut arg = std::ffi::OsString::from("/select,\"");
    arg.push(names::for_shell(path, Refusal::ShellName)?);
    arg.push("\"");
    // Explorer exits with 1 even on success, so only spawning is checked.
    std::process::Command::new("explorer.exe").raw_arg(arg).spawn().map(|_| ())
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
    let file = wide(names::for_shell(path, Refusal::ShellName)?);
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
