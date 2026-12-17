//! What Heft keeps of a scan between runs, in `<data dir>/snapshots`: the
//! tree (`<key>.heft`, format in heft_core::snapshot) and the assistant's
//! findings (`<key>.ai.json`), one pair per scan root. Opening a root with a
//! snapshot shows it at once and rescans in the background (`snapshot_swap`).
//! Everything here runs on background threads.

use heft_ai::{AiHub, AiState};
use heft_core::{Scan, Tree, snapshot};
use parking_lot::{Mutex, RwLock};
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
    /// Paths removed while the refresh ran: they go from its tree too.
    pub removed: Vec<PathBuf>,
    /// The disk changed under the findings: offer to analyse again.
    pub offer: bool,
    /// The next map is not animated from the previous one (its node ids are of another tree).
    pub no_anim: bool,
    /// Print when the first rows of a snapshot are shown.
    pub log_shown: bool,
}

/// What is kept for a root, read when it is opened.
#[derive(Default)]
pub struct Opened {
    pub scan: Option<(Scan, snapshot::Meta)>,
    pub findings: Option<serde_json::Value>,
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
    let saved: Option<serde_json::Value> = std::fs::read(ai_file(root)).ok().and_then(|b| serde_json::from_slice(&b).ok());
    if let Some(v) = saved {
        if v["version"].as_u64() == Some(AI_VERSION) && v["root"].as_str() == Some(&*root.to_string_lossy()) {
            out.offer = v["offer"].as_bool().unwrap_or(false);
            out.findings = Some(v["findings"].clone());
        }
    }
    out
}

/// Writes running or queued, so a restart can wait for them.
static PENDING: AtomicUsize = AtomicUsize::new(0);
static LATEST: Mutex<Option<HashMap<PathBuf, u64>>> = Mutex::new(None);
static WRITING: Mutex<()> = Mutex::new(());

/// Run `write` on a thread, one write at a time; a newer request for the same file skips the older one.
fn queue(file: PathBuf, write: impl FnOnce() + Send + 'static) {
    let seq = {
        let mut m = LATEST.lock();
        let e = m.get_or_insert_with(HashMap::new).entry(file.clone()).or_insert(0);
        *e += 1;
        *e
    };
    PENDING.fetch_add(1, Ordering::SeqCst);
    std::thread::spawn(move || {
        let _g = WRITING.lock();
        if LATEST.lock().as_ref().and_then(|m| m.get(&file)) == Some(&seq) {
            write();
        }
        PENDING.fetch_sub(1, Ordering::SeqCst);
    });
}

/// Save a finished tree as the snapshot of its root.
pub fn save_tree(root: &Path, tree: Arc<RwLock<Tree>>, taken: u64, scan_ms: u64) {
    let file = tree_file(root);
    queue(file.clone(), move || {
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

/// Save the findings of `root` (skipped when they did not change since the last write).
pub fn save_findings(root: PathBuf, st: Arc<AiState>, offer: bool) {
    static LAST: Mutex<Option<(PathBuf, String)>> = Mutex::new(None);
    let file = ai_file(&root);
    queue(file.clone(), move || {
        let v = serde_json::json!({
            "version": AI_VERSION,
            "root": root.to_string_lossy(),
            "offer": offer,
            "findings": AiHub::export_findings(&st),
        });
        let text = serde_json::to_string(&v).unwrap_or_default();
        let mut last = LAST.lock();
        if last.as_ref().is_some_and(|(r, t)| *r == root && *t == text) {
            return;
        }
        let _ = std::fs::create_dir_all(dir());
        let tmp = file.with_extension("tmp");
        if std::fs::write(&tmp, &text).is_ok() && std::fs::rename(&tmp, &file).is_ok() {
            *last = Some((root, text));
        }
    });
}

/// Wait (at most a few seconds) until the queued writes are done.
pub fn flush() {
    let t0 = Instant::now();
    while PENDING.load(Ordering::SeqCst) > 0 && t0.elapsed() < Duration::from_secs(15) {
        std::thread::sleep(Duration::from_millis(20));
    }
}
