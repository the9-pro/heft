//! App side of the helper: launch it, own the pipe, send requests.
//!
//! Scheme: the unelevated app creates the named pipe (random name, first
//! instance flag, remote clients rejected, `CONNS` instances) and starts its
//! own executable elevated with the pipe name and its PID as arguments. The
//! helper connects as the client. Both ends check the peer by PID: the app
//! accepts only the process it launched (GetNamedPipeClientProcessId), the
//! helper only the parent named on its command line
//! (GetNamedPipeServerProcessId). One request at a time per connection, so
//! `CONNS` requests run in parallel.

use super::proto::{Msg, PROTECTED};
use super::win::{Process, other, unique, wide};
use crate::scan::{Ctx, Listing, NativePath, Shared};
use parking_lot::{Condvar, Mutex, RwLock};
use std::fs::File;
use std::io::{self, BufReader};
use std::os::windows::ffi::OsStrExt;
use std::os::windows::io::{AsRawHandle, FromRawHandle, IntoRawHandle};
use std::path::Path;
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Weak};
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{INVALID_HANDLE_VALUE, WAIT_OBJECT_0};
use windows_sys::Win32::System::Pipes::{CreateNamedPipeW, GetNamedPipeClientProcessId, PeekNamedPipe};
use windows_sys::Win32::System::Threading::{GetProcessId, WaitForSingleObject};
use windows_sys::Win32::UI::Shell::{SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW};

/// First argument of the helper process, followed by the pipe name and the parent PID.
pub(crate) const MARKER: &str = "--heft-elevated-helper";
/// Pipe instances = requests served in parallel.
pub(crate) const CONNS: usize = 4;

const PIPE_ACCESS_DUPLEX: u32 = 3;
const FILE_FLAG_FIRST_PIPE_INSTANCE: u32 = 0x0008_0000;
/// Byte stream, blocking; connections from other machines are refused.
const PIPE_REJECT_REMOTE_CLIENTS: u32 = 8;
const PIPE_BUFFER: u32 = 1 << 20;
const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);

struct Conn {
    pipe: File,
    scratch: Vec<u8>,
}

struct Helper {
    idle: Mutex<Vec<Conn>>,
    cv: Condvar,
    dead: AtomicBool,
    _process: Process,
}

static HELPER: RwLock<Option<Arc<Helper>>> = parking_lot::const_rwlock(None);
static CONNECTED: AtomicBool = AtomicBool::new(false);
static LAUNCH: Mutex<()> = parking_lot::const_mutex(());

pub(crate) fn connected() -> bool {
    CONNECTED.load(Ordering::Relaxed)
}

fn create_pipe(name: &str, first: bool) -> io::Result<File> {
    let mode = PIPE_ACCESS_DUPLEX | if first { FILE_FLAG_FIRST_PIPE_INSTANCE } else { 0 };
    let h = unsafe {
        CreateNamedPipeW(wide(name).as_ptr(), mode, PIPE_REJECT_REMOTE_CLIENTS, CONNS as u32, PIPE_BUFFER, PIPE_BUFFER, 0, null())
    };
    if h == INVALID_HANDLE_VALUE {
        return Err(io::Error::last_os_error());
    }
    Ok(unsafe { File::from_raw_handle(h) })
}

/// ShellExecuteExW "runas": the UAC prompt. Fails with ERROR_CANCELLED when declined.
fn launch_elevated(exe: &Path, params: &str) -> io::Result<Process> {
    let (verb, file, params) = (wide("runas"), wide(exe), wide(params));
    let mut info: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
    info.cbSize = size_of::<SHELLEXECUTEINFOW>() as u32;
    info.fMask = SEE_MASK_NOCLOSEPROCESS | SEE_MASK_NOASYNC;
    info.lpVerb = verb.as_ptr();
    info.lpFile = file.as_ptr();
    info.lpParameters = params.as_ptr();
    info.nShow = 0; // SW_HIDE
    if unsafe { ShellExecuteExW(&mut info) } == 0 {
        return Err(io::Error::last_os_error());
    }
    if info.hProcess.is_null() {
        return Err(other("the elevated helper did not start"));
    }
    Ok(Process(info.hProcess))
}

/// Start the helper and connect. `elevated: false` starts it as a plain
/// child process (tests): same protocol, no extra rights.
pub(crate) fn request(exe: &Path, elevated: bool) -> io::Result<()> {
    let _one = LAUNCH.lock();
    if connected() {
        return Ok(());
    }
    let me = std::process::id();
    let name = format!(r"\\.\pipe\heft-{me}-{}", unique());
    let pipes = (0..CONNS).map(|i| create_pipe(&name, i == 0)).collect::<io::Result<Vec<File>>>()?;
    let process = if elevated {
        launch_elevated(exe, &format!("{MARKER} {name} {me}"))?
    } else {
        let child = std::process::Command::new(exe).args([MARKER, &name, &me.to_string()]).spawn()?;
        Process(child.into_raw_handle())
    };
    let pid = unsafe { GetProcessId(process.0) };
    // The helper connects every instance and writes a greeting into each.
    let t0 = Instant::now();
    loop {
        let ready = pipes.iter().all(|p| {
            let mut avail = 0u32;
            unsafe { PeekNamedPipe(p.as_raw_handle(), null_mut(), 0, null_mut(), &mut avail, null_mut()) != 0 && avail > 0 }
        });
        if ready {
            break;
        }
        if unsafe { WaitForSingleObject(process.0, 0) } == WAIT_OBJECT_0 {
            return Err(other("the elevated helper exited before connecting"));
        }
        if t0.elapsed() > CONNECT_TIMEOUT {
            return Err(io::ErrorKind::TimedOut.into());
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let mut conns = Vec::new();
    for pipe in pipes {
        let mut client = 0u32;
        if unsafe { GetNamedPipeClientProcessId(pipe.as_raw_handle(), &mut client) } == 0 || client != pid || pid == 0 {
            return Err(other("the pipe was opened by a process that is not the helper"));
        }
        let mut conn = Conn { pipe, scratch: Vec::new() };
        match Msg::read(&mut &conn.pipe, &mut conn.scratch)? {
            Msg::Pong => conns.push(conn),
            _ => return Err(io::ErrorKind::InvalidData.into()),
        }
    }
    let helper = Helper { idle: Mutex::new(conns), cv: Condvar::new(), dead: AtomicBool::new(false), _process: process };
    *HELPER.write() = Some(Arc::new(helper));
    CONNECTED.store(true, Ordering::Release);
    Ok(())
}

/// Run one exchange on a free connection. Any transport error means the
/// helper is gone: the connection state is dropped and elevation can be
/// requested again.
fn with_conn<R>(f: impl FnOnce(&mut Conn) -> io::Result<R>) -> io::Result<R> {
    let helper = HELPER.read().clone().ok_or(io::ErrorKind::NotConnected)?;
    let mut conn = {
        let mut idle = helper.idle.lock();
        loop {
            if helper.dead.load(Ordering::Relaxed) {
                return Err(io::ErrorKind::NotConnected.into());
            }
            if let Some(c) = idle.pop() {
                break c;
            }
            helper.cv.wait(&mut idle);
        }
    };
    let r = f(&mut conn);
    match &r {
        Ok(_) => {
            helper.idle.lock().push(conn);
            helper.cv.notify_one();
        }
        Err(_) => {
            helper.dead.store(true, Ordering::Relaxed);
            CONNECTED.store(false, Ordering::Release);
            let mut slot = HELPER.write();
            if slot.as_ref().is_some_and(|h| Arc::ptr_eq(h, &helper)) {
                *slot = None;
            }
            // Take the lock so no waiter misses the wake-up.
            drop(helper.idle.lock());
            helper.cv.notify_all();
        }
    }
    r
}

fn exchange(conn: &mut Conn, msg: &Msg) -> io::Result<Msg> {
    msg.write(&mut &conn.pipe, &mut conn.scratch)?;
    Msg::read(&mut &conn.pipe, &mut conn.scratch)
}

#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn ping() -> io::Result<()> {
    with_conn(|c| match exchange(c, &Msg::Ping)? {
        Msg::Pong => Ok(()),
        _ => Err(io::ErrorKind::InvalidData.into()),
    })
}

/// List one directory of the scan `ctx` in the helper.
pub(crate) fn list_dir(ctx: &Ctx, path: &NativePath) -> io::Result<Listing> {
    let dup = |p: &NativePath| match p {
        NativePath::Path(p) => NativePath::Path(p.clone()),
        NativePath::Id(lo, hi) => NativePath::Id(*lo, *hi),
    };
    let NativePath::Path(root) = dup(&ctx.root) else { return Err(io::ErrorKind::InvalidInput.into()) };
    let msg = Msg::ListDir { session: session(&ctx.shared), local_ntfs: ctx.local_ntfs(), root, path: dup(path) };
    with_conn(|c| match exchange(c, &msg)? {
        Msg::Listing(l) => Ok(l),
        _ => Err(io::ErrorKind::InvalidData.into()),
    })
}

pub(crate) fn delete(path: &Path, to_trash: bool) -> io::Result<()> {
    let path: Vec<u16> = path.as_os_str().encode_wide().collect();
    let (code, message) = with_conn(|c| match exchange(c, &Msg::Delete { path, to_trash })? {
        Msg::Result { code, message } => Ok((code, message)),
        _ => Err(io::ErrorKind::InvalidData.into()),
    })?;
    match code {
        0 => Ok(()),
        PROTECTED => Err(crate::platform::refuse(crate::platform::Refusal::Protected)),
        c if c > 0 => Err(io::Error::from_raw_os_error(c)),
        _ => Err(io::Error::other(message)),
    }
}

/// Stream an MFT scan. `on_progress` gets absolute counters while the helper
/// parses, `on_listing` every listing in breadth-first order. Ok(false):
/// the helper could not read the volume and sent no listing.
pub(crate) fn mft_scan(
    volume: &str,
    on_progress: &dyn Fn(u64, u64, u64, u64),
    on_listing: &mut dyn FnMut(Listing),
) -> io::Result<bool> {
    with_conn(|c| {
        Msg::MftScan { volume: volume.to_string() }.write(&mut &c.pipe, &mut c.scratch)?;
        let mut r = BufReader::with_capacity(PIPE_BUFFER as usize, &c.pipe);
        loop {
            match Msg::read(&mut r, &mut c.scratch)? {
                Msg::Progress { files, dirs, bytes, allocated } => on_progress(files, dirs, bytes, allocated),
                Msg::Listing(l) => on_listing(l),
                Msg::End { ok } => return Ok(ok),
                _ => return Err(io::ErrorKind::InvalidData.into()),
            }
        }
    })
}

/// Scans that used the helper: (scan, session id). The helper keeps the root
/// of each, which file ids are relative to.
static SESSIONS: Mutex<Vec<(Weak<Shared>, u64)>> = parking_lot::const_mutex(Vec::new());
static NEXT_SESSION: AtomicU64 = AtomicU64::new(1);

fn session(shared: &Arc<Shared>) -> u64 {
    let mut ended = Vec::new();
    let id = {
        let mut s = SESSIONS.lock();
        s.retain(|(scan, id)| {
            let alive = scan.strong_count() > 0;
            if !alive {
                ended.push(*id);
            }
            alive
        });
        match s.iter().find(|(scan, _)| std::ptr::eq(scan.as_ptr(), Arc::as_ptr(shared))) {
            Some(&(_, id)) => id,
            None => {
                let id = NEXT_SESSION.fetch_add(1, Ordering::Relaxed);
                s.push((Arc::downgrade(shared), id));
                id
            }
        }
    };
    // Scans that were dropped: let the helper forget them.
    for session in ended {
        let _ = with_conn(|c| Msg::EndSession { session }.write(&mut &c.pipe, &mut c.scratch));
    }
    id
}
