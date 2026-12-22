//! Child processes of the harness backends: no console window on Windows, and the whole tree of a turn
//! (the agent, its MCP servers, its helpers) killed together on Stop or when the app closes: a job object
//! on Windows, a process group on macOS.

use std::io::Read;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// A command for an agent's executable, without a console window.
pub fn command(exe: &Path) -> Command {
    let mut c = Command::new(exe);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        c.creation_flags(CREATE_NO_WINDOW);
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        c.process_group(0);
    }
    // Started from inside an agent's own session (development), the agent would think it is nested.
    c.env_remove("CLAUDECODE");
    // cmd.exe (an npm `.cmd` shim calling a bare `node`) looks in the current folder first otherwise.
    #[cfg(windows)]
    c.env("NoDefaultCurrentDirectoryInExePath", "1");
    // A GUI app on macOS gets a short PATH: an npm-installed agent (`#!/usr/bin/env node`) needs node,
    // so the agent's own folder and the usual install folders go first.
    let mut dirs: Vec<std::path::PathBuf> = exe.parent().map(Path::to_path_buf).into_iter().collect();
    dirs.extend(crate::detect::common_dirs());
    dirs.extend(crate::detect::path_dirs());
    if let Ok(path) = std::env::join_paths(dirs) {
        c.env("PATH", path);
    }
    c
}

/// Process groups of running turns, killed when the app exits (macOS: nothing like a job object does it).
#[cfg(unix)]
static GROUPS: parking_lot::Mutex<Vec<i32>> = parking_lot::Mutex::new(Vec::new());

#[cfg(unix)]
extern "C" fn kill_groups() {
    if let Some(g) = GROUPS.try_lock() {
        for p in g.iter() {
            unsafe { libc::kill(-p, libc::SIGKILL) };
        }
    }
}

/// Windows: below normal priority as well (the agent's children inherit the class). Elsewhere nothing.
pub fn lower(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        const BELOW_NORMAL_PRIORITY_CLASS: u32 = 0x0000_4000;
        cmd.creation_flags(CREATE_NO_WINDOW | BELOW_NORMAL_PRIORITY_CLASS);
    }
    #[cfg(not(windows))]
    let _ = cmd;
}

/// How long the output may stay open after the process itself is gone (a helper it left holds the pipe).
const DRAIN: Duration = Duration::from_secs(1);

/// Run to the end: exit success and stdout. None when it could not start or did not end within
/// `timeout` (killed with everything it started): it told nothing.
pub fn output(mut cmd: Command, timeout: Duration) -> Option<(bool, String)> {
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    let mut child = cmd.spawn().ok()?;
    let tree = Tree::adopt(&child);
    let mut out = child.stdout.take()?;
    let text = Arc::new(parking_lot::Mutex::new(Vec::new()));
    let (done, closed) = std::sync::mpsc::channel::<()>();
    let sink = text.clone();
    // Never joined: something outside the tree could keep the pipe open for as long as it lives.
    std::thread::spawn(move || {
        let _done = done;
        let mut buf = [0u8; 8192];
        while let Ok(n @ 1..) = out.read(&mut buf) {
            sink.lock().extend_from_slice(&buf[..n]);
        }
    });
    let t0 = Instant::now();
    let ok = loop {
        match child.try_wait() {
            Ok(Some(st)) => break Some(st.success()),
            Ok(None) if t0.elapsed() < timeout => std::thread::sleep(Duration::from_millis(40)),
            _ => {
                tree.kill();
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
        }
    };
    if ok.is_some() && closed.recv_timeout(DRAIN) == Err(std::sync::mpsc::RecvTimeoutError::Timeout) {
        tree.kill();
    }
    tree.done();
    let text = String::from_utf8_lossy(&text.lock()).into_owned();
    ok.map(|ok| (ok, text))
}

/// Kills a started process with everything it started. On Windows dropping it does the same (the job
/// closes), so nothing outlives the turn or the app.
pub struct Tree {
    #[cfg(windows)]
    job: isize,
    #[cfg(unix)]
    pgid: i32,
}

impl Tree {
    /// Put `child` (just spawned with `command`) under a tree handle.
    pub fn adopt(child: &Child) -> Tree {
        #[cfg(windows)]
        {
            use std::os::windows::io::AsRawHandle;
            use windows_sys::Win32::System::JobObjects::*;
            unsafe {
                let job = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if !job.is_null() {
                    let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                    info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                    SetInformationJobObject(job, JobObjectExtendedLimitInformation, &info as *const _ as *const _, std::mem::size_of_val(&info) as u32);
                    AssignProcessToJobObject(job, child.as_raw_handle() as _);
                }
                Tree { job: job as isize }
            }
        }
        #[cfg(unix)]
        {
            static HOOK: std::sync::Once = std::sync::Once::new();
            HOOK.call_once(|| unsafe {
                libc::atexit(kill_groups);
            });
            let pgid = child.id() as i32;
            GROUPS.lock().push(pgid);
            Tree { pgid }
        }
    }

    /// The agent exited: its group is no longer ours to kill (the id may be reused).
    pub fn done(&self) {
        #[cfg(unix)]
        GROUPS.lock().retain(|p| *p != self.pgid);
    }

    pub fn kill(&self) {
        #[cfg(windows)]
        unsafe {
            if self.job != 0 {
                windows_sys::Win32::System::JobObjects::TerminateJobObject(self.job as _, 1);
            }
        }
        #[cfg(unix)]
        unsafe {
            if self.pgid > 0 {
                libc::kill(-self.pgid, libc::SIGKILL);
            }
        }
    }
}

impl Drop for Tree {
    fn drop(&mut self) {
        #[cfg(windows)]
        unsafe {
            if self.job != 0 {
                windows_sys::Win32::Foundation::CloseHandle(self.job as _);
            }
        }
        // Unix: no kill here. Once the group is gone its id may be reused by someone else's group; Stop
        // kills while the turn still runs, and the app exiting kills the groups still listed (`kill_groups`).
    }
}
