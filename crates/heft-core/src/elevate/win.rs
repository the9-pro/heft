//! Small Win32 wrappers shared by the app side and the helper side.

use std::ffi::{OsStr, OsString};
use std::io;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::PathBuf;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, LUID};
use windows_sys::Win32::Security::{
    AdjustTokenPrivileges, LUID_AND_ATTRIBUTES, LookupPrivilegeValueW, SE_PRIVILEGE_ENABLED, TOKEN_ADJUST_PRIVILEGES,
    TOKEN_PRIVILEGES, TOKEN_QUERY,
};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken, QueryFullProcessImageNameW};

pub(crate) fn wide(s: impl AsRef<OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain(Some(0)).collect()
}

/// A process handle that closes itself.
pub(crate) struct Process(pub HANDLE);

// A process handle may be waited on and closed from any thread.
unsafe impl Send for Process {}
unsafe impl Sync for Process {}

impl Drop for Process {
    fn drop(&mut self) {
        unsafe { CloseHandle(self.0) };
    }
}

/// True when process `h` runs the file this process was started from. An update
/// renames the file of a running program, so for this process itself false means
/// that another version sits in its place now.
pub(crate) fn same_image(h: HANDLE) -> bool {
    let mut buf = [0u16; 1024];
    let mut len = buf.len() as u32;
    if unsafe { QueryFullProcessImageNameW(h, 0, buf.as_mut_ptr(), &mut len) } == 0 {
        return false;
    }
    let theirs = PathBuf::from(OsString::from_wide(&buf[..len as usize]));
    let Ok(ours) = std::env::current_exe() else { return false };
    // Resolved form first (subst drives, links); the plain strings when that fails.
    match (std::fs::canonicalize(&theirs), std::fs::canonicalize(&ours)) {
        (Ok(a), Ok(b)) => a == b,
        _ => theirs.to_string_lossy().eq_ignore_ascii_case(&ours.to_string_lossy()),
    }
}

/// Enable SeBackupPrivilege in this process: with it, directories open for
/// listing (FILE_FLAG_BACKUP_SEMANTICS) regardless of their ACL. Only an
/// elevated token holds the privilege; elsewhere this does nothing.
pub(crate) fn enable_backup_privilege() {
    unsafe {
        let mut token: HANDLE = null_mut();
        if OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut token) == 0 {
            return;
        }
        let mut luid = LUID { LowPart: 0, HighPart: 0 };
        if LookupPrivilegeValueW(null(), wide("SeBackupPrivilege").as_ptr(), &mut luid) != 0 {
            let tp = TOKEN_PRIVILEGES {
                PrivilegeCount: 1,
                Privileges: [LUID_AND_ATTRIBUTES { Luid: luid, Attributes: SE_PRIVILEGE_ENABLED }],
            };
            AdjustTokenPrivileges(token, 0, &tp, 0, null_mut(), null_mut());
        }
        CloseHandle(token);
    }
}

/// 128 bits that differ on every call, as hex. Only makes the pipe name
/// unique: the security of the pipe rests on the PID checks, not on the name.
pub(crate) fn unique() -> String {
    use std::hash::{BuildHasher, Hasher};
    let h = || std::collections::hash_map::RandomState::new().build_hasher().finish();
    format!("{:016x}{:016x}", h(), h())
}

pub(crate) fn other(msg: &str) -> io::Error {
    io::Error::other(msg.to_string())
}
