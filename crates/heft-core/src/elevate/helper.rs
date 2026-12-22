//! Helper side: the elevated copy of the executable. Connects `CONNS` pipe
//! instances and serves one request loop per connection until the pipe
//! closes. A watcher thread waits on the parent process, so the helper never
//! outlives the app.

use super::client::{CONNS, MARKER};
use super::proto::{Msg, PROTECTED};
use super::win::{Process, enable_backup_privilege, other, same_image};
use crate::scan::privileged::Lister;
use crate::scan::{Ctx, Listing, NativePath};
use parking_lot::Mutex;
use std::collections::HashMap;
use std::ffi::OsString;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::os::windows::ffi::OsStringExt;
use std::os::windows::io::AsRawHandle;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use windows_sys::Win32::System::LibraryLoader::{LOAD_LIBRARY_SEARCH_SYSTEM32, SetDefaultDllDirectories};
use windows_sys::Win32::System::Pipes::GetNamedPipeServerProcessId;
use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;
use windows_sys::Win32::System::Threading::{INFINITE, OpenProcess, WaitForSingleObject};

const SYNCHRONIZE: u32 = 0x0010_0000;
const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;

/// Scans of the app, by session.
type Sessions = Mutex<HashMap<u64, Arc<Ctx>>>;

pub(crate) fn main(args: &[OsString]) -> Option<i32> {
    let at = args.iter().position(|a| a == MARKER)?;
    let name = args.get(at + 1).and_then(|a| a.to_str());
    let parent = args.get(at + 2).and_then(|a| a.to_str()).and_then(|a| a.parse::<u32>().ok());
    let (Some(name), Some(parent)) = (name, parent) else { return Some(2) };
    Some(if serve(name, parent).is_ok() { 0 } else { 1 })
}

fn serve(name: &str, parent_pid: u32) -> io::Result<()> {
    // Only a pipe of this shape is ever opened, whatever the command line says.
    if !name.starts_with(r"\\.\pipe\heft-") {
        return Err(other("not a helper pipe"));
    }
    // DLLs loaded from here on come from the system, not from the folder of the exe, which any program may write to.
    unsafe { SetDefaultDllDirectories(LOAD_LIBRARY_SEARCH_SYSTEM32) };
    enable_backup_privilege();
    let parent = unsafe { OpenProcess(SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, 0, parent_pid) };
    if parent.is_null() {
        return Err(io::Error::last_os_error());
    }
    let parent = Process(parent);
    // The pipe name and the parent pid come from the command line, so any
    // process of this user could start Heft elevated against a pipe of its
    // own and borrow the UAC prompt of a program the user trusts. With
    // rights to give away, serve only another copy of this executable.
    // (An unelevated helper, as the tests start it, has nothing to protect.)
    if crate::platform::is_elevated() && !same_image(parent.0) {
        return Err(other("the parent process is not this application"));
    }
    std::thread::spawn(move || {
        // Capture the whole handle wrapper (it is Send), not its raw field.
        let parent = &parent;
        unsafe { WaitForSingleObject(parent.0, INFINITE) };
        std::process::exit(0);
    });
    let mut pipes = Vec::new();
    for _ in 0..CONNS {
        let pipe = std::fs::OpenOptions::new().read(true).write(true).open(name)?;
        let mut server = 0u32;
        if unsafe { GetNamedPipeServerProcessId(pipe.as_raw_handle(), &mut server) } == 0 || server != parent_pid {
            return Err(other("the pipe does not belong to the parent process"));
        }
        pipes.push(pipe);
    }
    let sessions: Sessions = Mutex::new(HashMap::new());
    std::thread::scope(|s| {
        for pipe in pipes {
            let sessions = &sessions;
            s.spawn(move || {
                let _ = connection(&pipe, sessions);
            });
        }
    });
    Ok(())
}

fn connection(pipe: &File, sessions: &Sessions) -> io::Result<()> {
    let mut scratch = Vec::new();
    let mut out = Vec::new();
    let mut pipe = pipe;
    Msg::Pong.write(&mut pipe, &mut out)?;
    // The lister belongs to the root of its scan, so one per session.
    let mut lister: Option<(u64, Lister)> = None;
    loop {
        let reply = match Msg::read(&mut pipe, &mut scratch)? {
            Msg::Ping => Msg::Pong,
            Msg::ListDir { session, local_ntfs, root, path } => {
                let ctx = sessions
                    .lock()
                    .entry(session)
                    .or_insert_with(|| Arc::new(Ctx::detached(NativePath::Path(root), local_ntfs)))
                    .clone();
                if lister.as_ref().is_none_or(|(s, _)| *s != session) {
                    lister = Some((session, Lister::new(&ctx)));
                }
                let mut listing = Listing::default();
                lister.as_mut().unwrap().1.list(&path, &ctx, &mut listing);
                Msg::Listing(listing)
            }
            Msg::Delete { path, to_trash } => {
                let path = PathBuf::from(OsString::from_wide(&path));
                if protected(&path) {
                    Msg::Result { code: PROTECTED, message: String::new() }
                } else {
                    let remove = if to_trash { crate::platform::trash } else { crate::platform::delete_permanently };
                    match remove(&path) {
                        Ok(()) => Msg::Result { code: 0, message: String::new() },
                        Err(e) => Msg::Result { code: e.raw_os_error().unwrap_or(-1), message: e.to_string() },
                    }
                }
            }
            Msg::MftScan { volume } => {
                mft(&volume, pipe)?;
                continue;
            }
            Msg::EndSession { session } => {
                sessions.lock().remove(&session);
                lister = lister.filter(|(s, _)| *s != session);
                continue;
            }
            _ => return Err(io::ErrorKind::InvalidData.into()),
        };
        reply.write(&mut pipe, &mut out)?;
    }
}

/// Never removed with administrator rights, whatever was asked: a drive as a
/// whole, and the folders Windows, its programs and the user profiles are in.
fn protected(path: &Path) -> bool {
    if path.parent().is_none() {
        return true;
    }
    // What cannot be opened is not removed either; the removal itself reports why.
    let Ok(path) = crate::platform::names::exact(path) else { return false };
    // A link is removed without what it points to.
    if std::fs::symlink_metadata(&path).is_ok_and(|m| m.file_type().is_symlink()) {
        return false;
    }
    let real = std::fs::canonicalize(&path).unwrap_or(path);
    let mut buf = [0u16; 512];
    let len = unsafe { GetSystemDirectoryW(buf.as_mut_ptr(), buf.len() as u32) } as usize;
    let system = PathBuf::from(OsString::from_wide(&buf[..len.min(buf.len())]));
    // PUBLIC is a folder next to the profiles.
    let vars = ["ProgramFiles", "ProgramFiles(x86)", "ProgramW6432", "ProgramData", "PUBLIC"];
    std::iter::once(system)
        .chain(vars.iter().filter_map(std::env::var_os).map(PathBuf::from))
        .filter_map(|p| std::fs::canonicalize(p).ok())
        .any(|p| p.starts_with(&real))
}

/// Stream the MFT of a volume: Progress frames while reading, then the
/// listings, then End.
fn mft(volume: &str, pipe: &File) -> io::Result<()> {
    let mut w = BufWriter::with_capacity(1 << 20, pipe);
    let mut scratch = Vec::new();
    let b = volume.as_bytes();
    // Only drive letters: the name goes into a device path.
    let ok = b.len() == 2 && b[0].is_ascii_alphabetic() && b[1] == b':' && {
        let w = std::cell::RefCell::new((&mut w, &mut scratch));
        crate::scan::ntfs_mft::serve(
            volume,
            &mut |files, dirs, bytes, allocated| {
                let (w, scratch) = &mut *w.borrow_mut();
                Msg::Progress { files, dirs, bytes, allocated }.write(w, scratch).and_then(|()| w.flush()).is_ok()
            },
            &mut |listing| {
                let (w, scratch) = &mut *w.borrow_mut();
                Msg::Listing(listing).write(w, scratch).is_ok()
            },
        )
    };
    Msg::End { ok }.write(&mut w, &mut scratch)?;
    w.flush()
}
