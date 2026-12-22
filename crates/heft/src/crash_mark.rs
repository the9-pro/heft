//! How many times in a row the window crashed, in `<data>\crashed`, so that a folder that
//! crashes Heft is not opened again and again. Forgotten once Heft has worked quietly for a while.
//! `add` runs inside the panic hook: plain file calls, errors ignored.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// In a process started by the hook: how many crashes in a row led to it.
pub const RESTARTED: &str = "HEFT_CRASH_RESTARTED";
/// Crashes further apart than this are not one row.
const ROW_SECS: u64 = 600;
/// A finished scan shown this long without a crash ends the row.
const CALM: Duration = Duration::from_secs(180);

struct Mark {
    count: u32,
    at: u64,
    /// The folder shown at the last crash, "" = none.
    root: String,
}

/// The crashes before this start, until they are forgotten.
static BEFORE: Mutex<Option<Mark>> = Mutex::new(None);
static CALM_SINCE: Mutex<Option<Instant>> = Mutex::new(None);
/// The folder Heft was restarted without, until the window has said so.
static LEFT_OUT: Mutex<Option<String>> = Mutex::new(None);

fn lock<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

fn file() -> PathBuf {
    heft_ai::data_dir().join("crashed")
}

fn read() -> Option<Mark> {
    let s = std::fs::read_to_string(file()).ok()?;
    let mut it = s.splitn(3, '\n');
    Some(Mark { count: it.next()?.parse().ok()?, at: it.next()?.parse().ok()?, root: it.next()?.to_string() })
}

/// 0 = started by the person.
fn restarted() -> u32 {
    std::env::var(RESTARTED).ok().and_then(|v| v.parse().ok()).unwrap_or(0)
}

/// At start.
pub fn load() {
    let mark = read();
    if let Some(m) = mark.as_ref().filter(|m| m.count == 2 && !m.root.is_empty() && restarted() == 2) {
        *lock(&LEFT_OUT) = Some(m.root.clone());
    }
    *lock(&BEFORE) = mark;
}

/// Count a crash in. Returns how many in a row.
pub fn add(root: Option<&Path>) -> u32 {
    let old = read();
    let at = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    // A mark still there in a restarted process means it never became calm, however long it ran.
    let mut count = old.as_ref().filter(|m| restarted() > 0 || at.saturating_sub(m.at) < ROW_SECS).map_or(1, |m| m.count + 1);
    // Also when the file cannot be written: never restart without end.
    if crate::snapshot::since_start() < Duration::from_secs(60) {
        count = count.max(restarted() + 1);
    }
    let root = root.map(|r| r.to_string_lossy().into_owned()).or(old.map(|m| m.root)).unwrap_or_default();
    let _ = std::fs::write(file(), format!("{count}\n{at}\n{root}"));
    count
}

/// Heft crashed twice in a row with this folder: do not open it by itself.
pub fn skips(root: &Path) -> bool {
    lock(&BEFORE).as_ref().is_some_and(|m| m.count >= 2 && (m.root.is_empty() || m.root == root.to_string_lossy()))
}

/// The folder Heft was just restarted without, once, for a notification.
pub fn take_left_out() -> Option<String> {
    lock(&LEFT_OUT).take()
}

/// From the UI timer, `quiet` when a finished scan is shown and nothing runs.
pub fn calm(quiet: bool) {
    let mut before = lock(&BEFORE);
    if before.is_none() {
        return;
    }
    let mut since = lock(&CALM_SINCE);
    if !quiet {
        *since = None;
    } else if since.get_or_insert_with(Instant::now).elapsed() >= CALM {
        *before = None;
        std::thread::spawn(|| std::fs::remove_file(file()));
    }
}
