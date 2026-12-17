//! Helper side: the elevated copy of the executable. Connects `CONNS` pipe
//! instances and serves one request loop per connection until the pipe
//! closes. A watcher thread waits on the parent process, so the helper never
//! outlives the app.

use super::client::{CONNS, MARKER};
use super::proto::Msg;
use super::win::{Process, enable_backup_privilege, other};
use crate::scan::privileged::Lister;
use crate::scan::{Ctx, Listing, NativePath};
use parking_lot::Mutex;
use std::collections::HashMap;
use std::ffi::OsString;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::os::windows::ffi::OsStringExt;
use std::os::windows::io::AsRawHandle;
use std::path::PathBuf;
use std::sync::Arc;
use windows_sys::Win32::System::Pipes::GetNamedPipeServerProcessId;
use windows_sys::Win32::System::Threading::{INFINITE, OpenProcess, WaitForSingleObject};

const SYNCHRONIZE: u32 = 0x0010_0000;
const PROCESS_QUERY_LIMITED_INFORMATION: u32 = 0x1000;

/// True when process `h` runs the same executable as this one.
fn same_image(h: windows_sys::Win32::Foundation::HANDLE) -> bool {
    use windows_sys::Win32::System::Threading::QueryFullProcessImageNameW;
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

/// Hard link sets, one per scan of the app.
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
    // The lister holds the root handle of its scan, so one per session.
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
                let r = if to_trash { crate::platform::trash(&path) } else { crate::platform::delete_permanently(&path) };
                match r {
                    Ok(()) => Msg::Result { code: 0, message: String::new() },
                    Err(e) => Msg::Result { code: e.raw_os_error().unwrap_or(-1), message: e.to_string() },
                }
            }
            Msg::MftScan { volume } => {
                mft(&volume, pipe)?;
                continue;
            }
            Msg::EndSession { session } => {
                sessions.lock().remove(&session);
                continue;
            }
            _ => return Err(io::ErrorKind::InvalidData.into()),
        };
        reply.write(&mut pipe, &mut out)?;
    }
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
