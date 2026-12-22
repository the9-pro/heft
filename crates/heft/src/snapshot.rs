//! What Heft keeps of a scan between runs, in `<data dir>/snapshots`: the
//! tree (`<key>.heft`, format in heft_core::snapshot) and the assistant's
//! findings (`<key>.ai.json`), one pair per scan root. Opening a root with a
//! snapshot shows it at once and rescans in the background (`snapshot_swap`).
//! Everything here runs on background threads.

use heft_ai::{AiHub, AiState};
use heft_core::{Scan, Tree, snapshot};
use parking_lot::{Mutex, RwLock};
use serde_json::Value;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant, SystemTime};

const AI_VERSION: u64 = 1;

/// The app's side of snapshots.
#[derive(Default)]
pub struct SnapUi {
    /// The tree shown is the snapshot taken then (Unix seconds), until the refresh replaces it.
    pub shown: Option<u64>,
    /// When the data shown was scanned; written into the next snapshot.
    pub taken: u64,
    /// The background scan that replaces the snapshot.
    pub refresh: Option<Scan>,
    pub swapping: bool,
    /// How often the swap was prepared again because the person changed something meanwhile.
    pub retries: u8,
    /// The folder could not be read by the last refresh that ended (its drive is away): the snapshot stays.
    pub lost: bool,
    /// Paths removed while a scan ran, which may have listed them before: they go from its tree too.
    pub removed: Vec<PathBuf>,
    /// The disk changed under the findings: offer to analyse again.
    pub offer: bool,
    /// The next map is not animated from the previous one (its node ids are of another tree).
    pub no_anim: bool,
    /// The map shown is still of the tree that was replaced: its node ids say nothing now.
    pub map_stale: bool,
    /// Print when the first rows of a snapshot are shown.
    pub log_shown: bool,
}

/// What is kept for a root, read when it is opened.
#[derive(Default)]
pub struct Opened {
    pub scan: Option<(Scan, snapshot::Meta)>,
    pub findings: Option<Value>,
    pub offer: bool,
}

pub fn now() -> u64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Time since the process started, for the timing lines.
pub fn since_start() -> Duration {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    START.get_or_init(Instant::now).elapsed()
}

fn dir() -> PathBuf {
    heft_ai::data_dir().join("snapshots")
}

fn tree_file(root: &Path) -> PathBuf {
    snapshot::file_in(&dir(), root)
}

fn ai_file(root: &Path) -> PathBuf {
    dir().join(format!("{}.ai.json", snapshot::key(root)))
}

pub fn exists(root: &Path) -> bool {
    tree_file(root).is_file()
}

/// Read what is kept for `root`: the tree, when `tree`, and the findings.
pub fn open(root: &Path, tree: bool) -> Opened {
    let mut out = Opened::default();
    if tree {
        let t0 = Instant::now();
        let file = tree_file(root);
        if let Some((t, meta)) = snapshot::load(&file, root) {
            let bytes = std::fs::metadata(&file).map_or(0, |m| m.len());
            eprintln!(
                "[snapshot] loaded {} nodes, {:.1} MB, in {} ms ({} ms after start)",
                meta.nodes,
                bytes as f64 / 1e6,
                t0.elapsed().as_millis(),
                since_start().as_millis()
            );
            out.scan = Some((Scan::from_snapshot(t, &meta), meta));
        }
    }
    let file = ai_file(root);
    let at = modified(&file);
    let saved: Option<Value> = std::fs::read(&file).ok().and_then(|b| serde_json::from_slice(&b).ok());
    SEEN.lock().get_or_insert_with(HashMap::new).insert(file, Seen { at, saved: saved.clone().unwrap_or_default() });
    if let Some(v) = saved {
        if v["version"].as_u64() == Some(AI_VERSION) && v["root"].as_str() == Some(&*root.to_string_lossy()) {
            out.offer = v["offer"].as_bool().unwrap_or(false);
            out.findings = Some(v["findings"].clone());
        }
    }
    out
}

/// Writes running or queued, so the exit can wait for them.
static PENDING: AtomicUsize = AtomicUsize::new(0);
static LATEST: Mutex<Option<HashMap<PathBuf, u64>>> = Mutex::new(None);
/// One write at a time, but the small findings do not wait for a big tree.
static WRITING_TREE: Mutex<()> = Mutex::new(());
static WRITING_AI: Mutex<()> = Mutex::new(());

/// Something is being written until this is dropped: `flush` waits for it.
pub struct Pending(());

pub fn pending() -> Pending {
    PENDING.fetch_add(1, Ordering::SeqCst);
    Pending(())
}

impl Drop for Pending {
    fn drop(&mut self) {
        PENDING.fetch_sub(1, Ordering::SeqCst);
    }
}

/// Run `write` on a thread, one at a time per `turn`; a newer request for the same file skips the older one.
fn queue(file: PathBuf, turn: &'static Mutex<()>, write: impl FnOnce() + Send + 'static) {
    let seq = {
        let mut m = LATEST.lock();
        let e = m.get_or_insert_with(HashMap::new).entry(file.clone()).or_insert(0);
        *e += 1;
        *e
    };
    let pending = pending();
    std::thread::spawn(move || {
        let _pending = pending;
        let _g = turn.lock();
        if LATEST.lock().as_ref().and_then(|m| m.get(&file)) == Some(&seq) {
            write();
        }
    });
}

/// Save a finished tree as the snapshot of its root.
pub fn save_tree(root: &Path, tree: Arc<RwLock<Tree>>, taken: u64, scan_ms: u64) {
    // This one is newer than what waits for the same root.
    SOON.lock().take_if(|s| s.root == root);
    let file = tree_file(root);
    queue(file.clone(), &WRITING_TREE, move || {
        let t0 = Instant::now();
        match snapshot::save(&tree, taken, scan_ms, &file) {
            Ok(m) => {
                let bytes = std::fs::metadata(&file).map_or(0, |m| m.len());
                eprintln!("[snapshot] saved {} nodes, {:.1} MB, in {} ms", m.nodes, bytes as f64 / 1e6, t0.elapsed().as_millis());
            }
            Err(e) => eprintln!("[snapshot] not saved: {e}"),
        }
    });
}

/// A tree that changed and is saved once it has been left alone for a while.
struct Soon {
    at: Instant,
    root: PathBuf,
    tree: Arc<RwLock<Tree>>,
    taken: u64,
    scan_ms: u64,
}

impl Soon {
    fn save(self) {
        save_tree(&self.root, self.tree, self.taken, self.scan_ms);
    }
}

static SOON: Mutex<Option<Soon>> = Mutex::new(None);
const CALM: Duration = Duration::from_secs(6);

/// `save_tree` after the last of several changes in a row: a whole disk is tens of megabytes, too
/// much to write after every deleted file. `flush` does not wait for the pause.
pub fn save_tree_soon(root: &Path, tree: Arc<RwLock<Tree>>, taken: u64, scan_ms: u64) {
    let new = Soon { at: Instant::now(), root: root.to_path_buf(), tree, taken, scan_ms };
    let old = SOON.lock().replace(new);
    match old {
        Some(o) if o.root != root => o.save(),
        Some(_) => {}
        None => {
            std::thread::spawn(|| {
                loop {
                    std::thread::sleep(Duration::from_millis(500));
                    let mut s = SOON.lock();
                    match &*s {
                        None => return,
                        Some(x) if x.at.elapsed() < CALM => {}
                        Some(_) => {
                            let x = s.take();
                            drop(s);
                            return x.into_iter().for_each(Soon::save);
                        }
                    }
                }
            });
        }
    }
}

/// A findings file as this window last read or wrote it.
struct Seen {
    at: Option<SystemTime>,
    saved: Value,
}

static SEEN: Mutex<Option<HashMap<PathBuf, Seen>>> = Mutex::new(None);

fn modified(file: &Path) -> Option<SystemTime> {
    std::fs::metadata(file).and_then(|m| m.modified()).ok()
}

/// Does `new` say anything `old` does not? Other sizes and fewer paths do not count: those come from
/// a scan or a removal, which another window sees by itself.
fn adds(old: &Value, new: &Value) -> bool {
    let list = |v: &Value, k: &str| v[k].as_array().cloned().unwrap_or_default();
    let split = |mut v: Value| {
        let o = v.as_object_mut();
        let paths = o.and_then(|o| {
            o.remove("bytes");
            o.remove("paths")
        });
        (v, paths.and_then(|p| p.as_array().cloned()).unwrap_or_default())
    };
    ["suggestions", "highlights", "summary", "tips"].iter().any(|k| {
        let old: Vec<_> = list(old, k).into_iter().map(split).collect();
        list(new, k).into_iter().map(split).any(|(v, paths)| !old.iter().any(|(o, had)| *o == v && paths.iter().all(|p| had.contains(p))))
    })
}

/// Save the findings of `root` (skipped when they did not change since the last write).
pub fn save_findings(root: PathBuf, st: Arc<AiState>, offer: bool) {
    let file = ai_file(&root);
    queue(file.clone(), &WRITING_AI, move || {
        let v = serde_json::json!({
            "version": AI_VERSION,
            "root": root.to_string_lossy(),
            "offer": offer,
            "findings": AiHub::export_findings(&st),
        });
        let mut seen = SEEN.lock();
        let seen = seen.get_or_insert_with(HashMap::new);
        if let Some(last) = seen.get(&file) {
            // Another window on the same folder wrote its findings since: only news replaces them.
            let foreign = last.at != modified(&file);
            if last.saved == v || foreign && !adds(&last.saved["findings"], &v["findings"]) {
                return;
            }
        }
        let _ = std::fs::create_dir_all(dir());
        let tmp = file.with_extension(format!("{}.tmp", std::process::id()));
        if std::fs::write(&tmp, v.to_string()).is_ok() && std::fs::rename(&tmp, &file).is_ok() {
            let at = modified(&file);
            seen.insert(file, Seen { at, saved: v });
        } else {
            let _ = std::fs::remove_file(&tmp);
        }
    });
}

/// Wait (at most a few seconds) until everything is written.
pub fn flush() {
    flush_for(Duration::from_secs(15));
}

pub fn flush_for(max: Duration) {
    let soon = SOON.lock().take();
    soon.into_iter().for_each(Soon::save);
    let t0 = Instant::now();
    while PENDING.load(Ordering::SeqCst) > 0 && t0.elapsed() < max {
        std::thread::sleep(Duration::from_millis(20));
    }
}
