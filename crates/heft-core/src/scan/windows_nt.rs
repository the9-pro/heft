//! The NT calls behind the Windows backend: open a directory, list it, ask
//! one file for its real size.

use std::ffi::c_void;
use std::ptr::{null, null_mut};

pub(super) type Handle = *mut c_void;

/// How to open a directory.
#[derive(Clone)]
pub enum NativePath {
    /// `\??\C:\dir` (NT namespace), no terminating zero.
    Path(Vec<u16>),
    /// 128-bit file id (low, high) on the scan root's volume.
    Id(u64, u64),
}

const FILE_LIST_DIRECTORY: u32 = 0x0001;
const FILE_READ_ATTRIBUTES: u32 = 0x0080;
const SYNCHRONIZE: u32 = 0x0010_0000;
const FILE_SHARE_ALL: u32 = 7;
const FILE_DIRECTORY_FILE: u32 = 0x0001;
const FILE_SYNCHRONOUS_IO_NONALERT: u32 = 0x0020;
const FILE_NON_DIRECTORY_FILE: u32 = 0x0040;
const FILE_OPEN_BY_FILE_ID: u32 = 0x2000;
const FILE_OPEN_FOR_BACKUP_INTENT: u32 = 0x4000;
const FILE_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
const OBJ_CASE_INSENSITIVE: u32 = 0x40;
pub(super) const FILE_FULL_DIRECTORY_INFORMATION: u32 = 2;
pub(super) const FILE_ID_EXTD_DIRECTORY_INFORMATION: u32 = 60;
const FILE_STANDARD_INFORMATION: u32 = 5;
pub(super) const STATUS_NO_MORE_FILES: i32 = 0x8000_0006u32 as i32;
pub(super) const STATUS_NO_SUCH_FILE: i32 = 0xC000_000Fu32 as i32;

#[repr(C)]
pub(super) struct UnicodeString {
    pub length: u16,
    pub maximum_length: u16,
    pub buffer: *const u16,
}

#[repr(C)]
struct ObjectAttributes {
    length: u32,
    root_directory: Handle,
    object_name: *const UnicodeString,
    attributes: u32,
    security_descriptor: *const c_void,
    security_qos: *const c_void,
}

#[repr(C)]
pub(super) struct IoStatusBlock {
    pub status: isize,
    pub information: usize,
}

#[link(name = "ntdll", kind = "raw-dylib")]
unsafe extern "system" {
    fn NtOpenFile(handle: *mut Handle, access: u32, oa: *const ObjectAttributes, iosb: *mut IoStatusBlock, share: u32, options: u32) -> i32;
    #[allow(clippy::too_many_arguments)]
    pub(super) fn NtQueryDirectoryFile(
        handle: Handle,
        event: Handle,
        apc_routine: *const c_void,
        apc_context: *const c_void,
        iosb: *mut IoStatusBlock,
        buf: *mut c_void,
        len: u32,
        class: u32,
        return_single_entry: u8,
        file_name: *const UnicodeString,
        restart_scan: u8,
    ) -> i32;
    fn NtQueryInformationFile(handle: Handle, iosb: *mut IoStatusBlock, buf: *mut c_void, len: u32, class: u32) -> i32;
    pub(super) fn NtClose(handle: Handle) -> i32;
}

/// Open a directory for listing; `root` is the handle ids are relative to.
pub(super) fn open_dir(path: &NativePath, root: Handle) -> Result<Handle, i32> {
    let id: [u64; 2];
    let (name, root, options) = match path {
        NativePath::Path(p) => (
            UnicodeString { length: (p.len() * 2) as u16, maximum_length: (p.len() * 2) as u16, buffer: p.as_ptr() },
            null_mut(),
            0,
        ),
        NativePath::Id(lo, hi) => {
            id = [*lo, *hi];
            // NTFS takes the 8-byte file reference (16 bytes would mean an
            // object id there); ReFS ids use all 16.
            let len = if *hi == 0 { 8 } else { 16 };
            (UnicodeString { length: len, maximum_length: len, buffer: id.as_ptr().cast() }, root, FILE_OPEN_BY_FILE_ID)
        }
    };
    open(&name, root, FILE_LIST_DIRECTORY, FILE_DIRECTORY_FILE | options)
}

/// `name` is relative to `root` unless that is null.
fn open(name: &UnicodeString, root: Handle, access: u32, options: u32) -> Result<Handle, i32> {
    let oa = ObjectAttributes {
        length: size_of::<ObjectAttributes>() as u32,
        root_directory: root,
        object_name: name,
        attributes: OBJ_CASE_INSENSITIVE,
        security_descriptor: null(),
        security_qos: null(),
    };
    let mut h: Handle = null_mut();
    let mut iosb = IoStatusBlock { status: 0, information: 0 };
    let options = FILE_SYNCHRONOUS_IO_NONALERT | FILE_OPEN_FOR_BACKUP_INTENT | options;
    let status = unsafe { NtOpenFile(&mut h, access | SYNCHRONIZE, &oa, &mut iosb, FILE_SHARE_ALL, options) };
    if status < 0 { Err(status) } else { Ok(h) }
}

/// (size, size on disk) as the file itself says. Opened for attributes only:
/// that conflicts with no other program and reads no data, so nothing is
/// decompressed or downloaded.
pub(super) fn file_size(name: &UnicodeString, root: Handle) -> Option<(u64, u64)> {
    let h = open(name, root, FILE_READ_ATTRIBUTES, FILE_NON_DIRECTORY_FILE | FILE_OPEN_REPARSE_POINT).ok()?;
    // FILE_STANDARD_INFORMATION: AllocationSize@0 EndOfFile@8, 24 bytes in all.
    let mut info = [0i64; 3];
    let mut iosb = IoStatusBlock { status: 0, information: 0 };
    let status = unsafe { NtQueryInformationFile(h, &mut iosb, info.as_mut_ptr().cast(), 24, FILE_STANDARD_INFORMATION) };
    unsafe { NtClose(h) };
    (status >= 0).then(|| (info[1].max(0) as u64, info[0].max(0) as u64))
}
