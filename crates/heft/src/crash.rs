//! Panics: every one goes to `<data>\crash.log`; none takes the app down silently.
//!
//! - A background task or thread: its panic is caught (gpui's background executor,
//!   see `vendor/gpui-pre/HEFT_PATCH.md`; `guard` in Heft's own jobs; the assistant's
//!   driver), the window says so once and keeps working.
//! - The UI thread: gpui's state is half updated (the entity being updated is lost),
//!   so the app cannot go on. The hook starts Heft again on the same folder (from its
//!   snapshot) and ends this process, once: a second crash within a minute of such a
//!   restart only writes the log.

use std::any::Any;
use std::io::Write as _;
use std::panic::{AssertUnwindSafe, PanicHookInfo};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::thread::ThreadId;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

/// The log is cut to its newer half above this.
const MAX_LOG: u64 = 256 << 10;
const RESTARTED: &str = "HEFT_CRASH_RESTARTED";

static UI_THREAD: OnceLock<ThreadId> = OnceLock::new();
static STARTED: OnceLock<Instant> = OnceLock::new();
static ROOT: Mutex<Option<PathBuf>> = Mutex::new(None);
static RESTARTING: AtomicBool = AtomicBool::new(false);
/// Panics caught off the UI thread, and how many the window has reported.
static CAUGHT: AtomicU64 = AtomicU64::new(0);
static REPORTED: AtomicU64 = AtomicU64::new(0);
static LAST: Mutex<String> = Mutex::new(String::new());

thread_local! {
    /// `guard` runs on this thread right now: a panic here is caught, not fatal.
    static GUARDED: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// First thing in main.
pub fn install() {
    STARTED.get_or_init(Instant::now);
    std::panic::set_hook(Box::new(hook));
}

/// From the UI thread once the window is about to open: from now on a panic there restarts the app.
pub fn ui_started() {
    UI_THREAD.get_or_init(|| std::thread::current().id());
}

/// The folder the window shows, for the restart.
pub fn set_root(path: Option<PathBuf>) {
    *ROOT.lock().unwrap_or_else(|e| e.into_inner()) = path;
}

/// Run `f`, `None` when it panicked (the hook has logged it).
pub fn guard<T>(f: impl FnOnce() -> T) -> Option<T> {
    GUARDED.with(|g| g.set(g.get() + 1));
    let r = std::panic::catch_unwind(AssertUnwindSafe(f)).ok();
    GUARDED.with(|g| g.set(g.get() - 1));
    r
}

/// The message of a panic caught since the last call, for a notification.
pub fn take_caught() -> Option<String> {
    let n = CAUGHT.load(Ordering::Acquire);
    if REPORTED.swap(n, Ordering::AcqRel) == n {
        return None;
    }
    Some(LAST.lock().unwrap_or_else(|e| e.into_inner()).clone())
}

/// The log file.
pub fn log_path() -> PathBuf {
    heft_ai::data_dir().join("crash.log")
}

fn hook(info: &PanicHookInfo) {
    let thread = std::thread::current();
    let on_ui = UI_THREAD.get() == Some(&thread.id()) && GUARDED.with(|g| g.get()) == 0;
    let msg = redact(&payload_text(info.payload()));
    let place = info.location().map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column())).unwrap_or_default();
    let name = thread.name().unwrap_or("unnamed");
    // A release build has no symbols: keep only the frames that have a name (system DLLs).
    let bt = std::backtrace::Backtrace::force_capture().to_string();
    let bt: String = bt.lines().filter(|l| !l.trim_end().ends_with("<unknown>")).map(|l| format!("{l}\n")).collect();
    let entry = format!(
        "=== {} · Heft {} · {} · thread {name}{}\n{msg}\nat {place}\n{bt}",
        utc_now(),
        crate::version::label(),
        std::env::consts::OS,
        if on_ui { " (UI)" } else { "" },
    );
    write_log(&entry);
    eprintln!("panic in thread {name}: {msg} at {place}");
    if !on_ui {
        *LAST.lock().unwrap_or_else(|e| e.into_inner()) = msg;
        CAUGHT.fetch_add(1, Ordering::AcqRel);
        return;
    }
    // Unwinding the UI thread ends in an abort at the window procedure (or leaves
    // gpui without the entity it was updating): restart instead, once.
    if RESTARTING.swap(true, Ordering::AcqRel) {
        end_process();
    }
    let again = std::env::var_os(RESTARTED).is_some() && STARTED.get().is_some_and(|s| s.elapsed().as_secs() < 60);
    if !again {
        if let Some(exe) = crate::version::exe_path() {
            let root = ROOT.try_lock().ok().and_then(|r| r.clone());
            let mut cmd = std::process::Command::new(exe);
            cmd.args(root).env(RESTARTED, "1");
            match cmd.spawn() {
                Ok(_) => write_log("restarted\n"),
                Err(e) => write_log(&format!("restart failed: {e}\n")),
            }
        }
    }
    end_process();
}

/// Quit at once, without the abort's error report and dump.
fn end_process() -> ! {
    #[cfg(windows)]
    unsafe {
        use windows_sys::Win32::System::Threading::{GetCurrentProcess, TerminateProcess};
        TerminateProcess(GetCurrentProcess(), 3);
    }
    #[cfg(unix)]
    unsafe {
        unsafe extern "C" {
            fn _exit(code: i32) -> !;
        }
        _exit(3);
    }
    #[allow(unreachable_code)]
    std::process::abort()
}

pub fn payload_text(p: &(dyn Any + Send)) -> String {
    p.downcast_ref::<&str>().map(|s| s.to_string()).or_else(|| p.downcast_ref::<String>().cloned()).unwrap_or_else(|| "panic".into())
}

/// Keys never reach the log, even inside a panic message.
fn redact(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find("sk-") {
        out.push_str(&rest[..i]);
        let tail = &rest[i + 3..];
        let n = tail.find(|c: char| !(c.is_ascii_alphanumeric() || c == '-' || c == '_')).unwrap_or(tail.len());
        out.push_str(if n >= 8 { "sk-…" } else { &rest[i..i + 3 + n] });
        rest = &tail[n..];
    }
    out.push_str(rest);
    out.chars().take(4000).collect()
}

fn write_log(entry: &str) {
    let path = log_path();
    let _ = std::fs::create_dir_all(heft_ai::data_dir());
    if std::fs::metadata(&path).is_ok_and(|m| m.len() > MAX_LOG) {
        // Keep the newer half.
        if let Ok(old) = std::fs::read(&path) {
            let cut = old.len() / 2;
            let start = old[cut..].iter().position(|&b| b == b'\n').map_or(old.len(), |i| cut + i + 1);
            let _ = std::fs::write(&path, &old[start..]);
        }
    }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(&path) {
        let _ = f.write_all(entry.as_bytes());
    }
}

/// `2026-12-20 14:03:07 UTC`.
fn utc_now() -> String {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()) as i64;
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Days to a civil date (H. Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02} UTC", rem / 3600, rem % 3600 / 60, rem % 60)
}
