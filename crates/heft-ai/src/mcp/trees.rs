//! The scans `heft mcp` keeps in memory between calls, one per root. A path not under any of them
//! opens the nearest snapshot (the window's, same data folder) or is scanned. A snapshot older than
//! `FRESH` is shown at once and rescanned in the background, like the window does; a finished scan
//! is saved as the snapshot of its root.

use crate::hub::Inner;
use heft_core::{Scan, ScanOptions, snapshot};
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime};

/// How long a call waits for a scan before it answers from the part found so far.
const WAIT: Duration = Duration::from_secs(50);
/// A snapshot younger than this is used as it is.
const FRESH: u64 = 120;
/// Roots kept in memory; the least recently used goes first.
const KEEP: usize = 4;

struct Loaded {
    root: PathBuf,
    inner: Arc<Inner>,
    scan: Scan,
    /// Unix seconds the data was scanned at, when it came from a snapshot that is still shown.
    snap_taken: Option<u64>,
    refresh: Option<Scan>,
    saved: bool,
    used: Instant,
}

pub struct Trees {
    loaded: Vec<Loaded>,
    /// For tools without a tree (installed_apps before any scan).
    blank: Arc<Inner>,
    host: Arc<dyn crate::Host>,
    /// Snapshot writes in flight: the process waits for them before it exits.
    saving: Vec<std::thread::JoinHandle<()>>,
}

/// The tree a call works on and a line about where its data comes from.
pub struct Pick {
    pub inner: Arc<Inner>,
    pub info: Value,
    /// The path asked for in its real form (case and links as in the tree).
    pub real: Option<String>,
}

fn now() -> u64 {
    SystemTime::now().duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn snap_dir() -> PathBuf {
    crate::data_dir().join("snapshots")
}

fn ago(secs: u64) -> String {
    match secs {
        0..120 => format!("{secs} s"),
        120..7200 => format!("{} min", secs / 60),
        7200..172_800 => format!("{} h", secs / 3600),
        _ => format!("{} days", secs / 86400),
    }
}

impl Trees {
    pub fn new(host: Arc<dyn crate::Host>) -> Trees {
        Trees { loaded: Vec::new(), blank: Arc::new(Inner::new(host.clone())), host, saving: Vec::new() }
    }

    /// Before exit: save scans that finished meanwhile and wait for the writes.
    pub fn finish(mut self) {
        self.poll();
        for h in self.saving.drain(..) {
            let _ = h.join();
        }
    }

    /// The tree for `path` (an existing file or folder), opening or scanning it when needed.
    /// `None` path: the tree used last. `rescan`: scan `path` again now, ignoring what is kept.
    pub fn pick(&mut self, path: Option<&str>, rescan: bool) -> Result<Pick, String> {
        self.poll();
        let Some(path) = path else {
            let l = self.loaded.iter_mut().max_by_key(|l| l.used).ok_or("No scan yet: pass path, an absolute folder path.")?;
            l.used = Instant::now();
            return Ok(Pick { inner: l.inner.clone(), info: info(l), real: None });
        };
        let real = heft_core::platform::real_path(Path::new(path)).ok_or_else(|| format!("Path not found: {path}"))?;
        let dir = if real.is_dir() { real.clone() } else { real.parent().map(Path::to_path_buf).unwrap_or(real.clone()) };
        if rescan {
            self.loaded.retain(|l| l.root != dir);
            self.add(dir.clone(), Scan::start(dir.clone(), ScanOptions::default()), None);
        } else if !self.loaded.iter().any(|l| real.starts_with(&l.root)) {
            self.open(&dir);
        }
        // The deepest root holding the path: the smallest tree.
        let l = self.loaded.iter_mut().filter(|l| real.starts_with(&l.root)).max_by_key(|l| l.root.as_os_str().len()).ok_or("not loaded")?;
        l.used = Instant::now();
        let t0 = Instant::now();
        while !l.scan.is_finished() && t0.elapsed() < WAIT {
            std::thread::sleep(Duration::from_millis(40));
        }
        let inner = l.inner.clone();
        self.poll();
        let l = self.loaded.iter().find(|l| Arc::ptr_eq(&l.inner, &inner)).ok_or("not loaded")?;
        Ok(Pick { inner, info: info(l), real: Some(real.to_string_lossy().into_owned()) })
    }

    pub fn blank(&self) -> Arc<Inner> {
        self.blank.clone()
    }

    /// The nearest snapshot of `dir` or of a folder above it, else a new scan of `dir`.
    fn open(&mut self, dir: &Path) {
        let t0 = Instant::now();
        for root in dir.ancestors() {
            let file = snapshot::file_in(&snap_dir(), root);
            if !file.is_file() {
                continue;
            }
            if let Some((tree, meta)) = snapshot::load(&file, root) {
                eprintln!("[mcp] snapshot of {} ({} nodes) loaded in {} ms", root.display(), meta.nodes, t0.elapsed().as_millis());
                let scan = Scan::from_snapshot(tree, &meta);
                self.add(root.to_path_buf(), scan, Some(meta.taken));
                return;
            }
        }
        self.add(dir.to_path_buf(), Scan::start(dir.to_path_buf(), ScanOptions::default()), None);
    }

    fn add(&mut self, root: PathBuf, scan: Scan, snap_taken: Option<u64>) {
        if self.loaded.len() >= KEEP {
            if let Some(i) = self.loaded.iter().enumerate().min_by_key(|(_, l)| l.used).map(|(i, _)| i) {
                let old = self.loaded.swap_remove(i);
                std::thread::spawn(move || drop(old));
            }
        }
        let inner = Arc::new(Inner::new(self.host.clone()));
        inner.set_scan(Some(scan.tree().clone()), scan.is_finished());
        let refresh = snap_taken.filter(|&t| now().saturating_sub(t) > FRESH).map(|_| Scan::start(root.clone(), ScanOptions::default()));
        self.loaded.push(Loaded { root, inner, scan, saved: snap_taken.is_some(), snap_taken, refresh, used: Instant::now() });
    }

    /// Take in scans that finished since the last call: tell the tools, swap a refresh in, save snapshots.
    fn poll(&mut self) {
        for l in &mut self.loaded {
            if l.refresh.as_ref().is_some_and(Scan::is_finished) {
                let fresh = l.refresh.take().expect("refresh");
                if !fresh.progress().cancelled {
                    let old = std::mem::replace(&mut l.scan, fresh);
                    std::thread::spawn(move || drop(old));
                    l.snap_taken = None;
                    l.saved = false;
                }
            }
            if l.scan.is_finished() && !l.saved {
                l.saved = true;
                l.inner.set_scan(Some(l.scan.tree().clone()), true);
                let p = l.scan.progress();
                if !p.cancelled {
                    let (tree, file, ms) = (l.scan.tree().clone(), snapshot::file_in(&snap_dir(), &l.root), p.elapsed.as_millis() as u64);
                    self.saving.retain(|h| !h.is_finished());
                    self.saving.push(std::thread::spawn(move || {
                        if let Err(e) = snapshot::save(&tree, now(), ms, &file) {
                            eprintln!("[mcp] snapshot not saved: {e}");
                        }
                    }));
                }
            }
        }
    }
}

/// Where the data of a tree comes from, for the agent: `{"root", "data"}`.
fn info(l: &Loaded) -> Value {
    let p = l.scan.progress();
    let data = match (l.snap_taken, p.finished, &l.refresh) {
        (Some(t), _, Some(_)) => format!("snapshot from {} ago; a fresh scan runs in the background, later calls get it", ago(now().saturating_sub(t))),
        (Some(t), _, None) => format!("snapshot from {} ago; scan(path, rescan=true) for fresh numbers", ago(now().saturating_sub(t))),
        (None, true, _) => format!("scanned {} files in {:.1} s", p.files, p.elapsed.as_secs_f64()),
        (None, false, _) => format!("scan still running ({} files so far, {:.0} s): numbers will grow, call again", p.files, p.elapsed.as_secs_f64()),
    };
    json!({ "root": l.root.to_string_lossy(), "data": data })
}
