//! The scans `heft mcp` keeps in memory between calls, one per root. A path not under any of them
//! opens the nearest snapshot (the window's, same data folder) or is scanned. A snapshot older than
//! `FRESH` is shown at once and rescanned in the background, like the window does; a finished scan
//! is saved as the snapshot of its root. Scans nobody asks about any more are let go.

use crate::hub::Inner;
use crate::tools::common::{above, resolve_abs};
use heft_core::{Scan, ScanOptions, Tree, platform, snapshot};
use parking_lot::RwLock;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant, SystemTime};

/// How long after a scan started its calls still wait for it; later ones answer from the part found so far.
const WAIT: Duration = Duration::from_secs(50);
/// The least a call waits, and the most once the client has closed its end.
const WAIT_MIN: Duration = Duration::from_secs(1);
const WAIT_CLOSED: Duration = Duration::from_secs(5);
/// A snapshot younger than this is used as it is.
const FRESH: u64 = 120;
/// Roots kept in memory; the least recently used goes first.
const KEEP: usize = 4;
/// A tree not asked about for this long leaves memory; its snapshot brings it back.
const IDLE: Duration = Duration::from_secs(10 * 60);

struct Loaded {
    root: PathBuf,
    inner: Arc<Inner>,
    scan: Scan,
    /// When the scan started, Unix seconds (0: read from a snapshot).
    started: u64,
    /// Unix seconds the data is from; `None` while the scan runs.
    taken: Option<u64>,
    /// A newer scan of the same root and when it started.
    refresh: Option<(Scan, u64)>,
    saved: bool,
    used: Instant,
}

pub struct Trees {
    loaded: Vec<Loaded>,
    /// The root of the last call, to open again when it was let go.
    last: Option<PathBuf>,
    host: Arc<dyn crate::Host>,
    /// Snapshot writes in flight: the process waits for them before it exits.
    saving: Vec<std::thread::JoinHandle<()>>,
    /// Set when the client closed its end: long waits are over.
    closed: Arc<OnceLock<Instant>>,
}

/// The tree a call works on and a line about where its data comes from.
pub struct Pick {
    pub inner: Arc<Inner>,
    pub info: Value,
    /// The path asked for in its real form (case and links as in the tree).
    pub real: String,
    /// The scan behind the tree still runs.
    pub running: bool,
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

impl Loaded {
    /// Can this tree answer about `path`? Not when a finished scan lacks it (made later) or it lies
    /// behind a mount point the scan did not enter.
    fn holds(&self, path: &Path) -> bool {
        if !path.starts_with(&self.root) {
            return false;
        }
        let t = self.scan.tree().read();
        match resolve_abs(&t, &path.to_string_lossy()) {
            Some(id) => !above(&t, id).any(|x| t.get(x).flags.boundary),
            None => !self.scan.is_finished(),
        }
    }

    /// Is the item itself listed to the end, though the scan of the whole root still runs?
    fn listed(&self, path: &Path) -> bool {
        let Some(t) = self.scan.try_read(Duration::from_millis(5)) else { return false };
        resolve_abs(&t, &path.to_string_lossy()).is_some_and(|id| t.is_complete(id))
    }
}

fn drop_later<T: Send + 'static>(x: T) {
    std::thread::spawn(move || drop(x));
}

impl Trees {
    pub fn new(host: Arc<dyn crate::Host>, closed: Arc<OnceLock<Instant>>) -> Trees {
        Trees { loaded: Vec::new(), last: None, host, saving: Vec::new(), closed }
    }

    /// Before exit: stop what still runs, save scans that finished meanwhile and wait for the writes.
    pub fn finish(&mut self) {
        self.poll();
        for l in &self.loaded {
            l.scan.cancel();
            if let Some((r, _)) = &l.refresh {
                r.cancel();
            }
        }
        for h in self.saving.drain(..) {
            let _ = h.join();
        }
    }

    /// Between calls, about once a second: take finished scans in, let idle ones go.
    pub fn tick(&mut self) {
        self.poll();
        let idle = |l: &mut Loaded| l.used.elapsed() >= IDLE && l.scan.is_finished() && l.saved && l.refresh.is_none();
        let old: Vec<Loaded> = self.loaded.extract_if(.., idle).collect();
        drop(old);
    }

    /// Every tree in memory, the one used last first: for tools that only look things up.
    pub fn all(&self) -> Vec<Arc<RwLock<Tree>>> {
        let mut all: Vec<&Loaded> = self.loaded.iter().collect();
        all.sort_by_key(|l| std::cmp::Reverse(l.used));
        all.into_iter().map(|l| l.scan.tree().clone()).collect()
    }

    /// The tree for `path` (an existing file or folder), opening or scanning it when needed.
    /// `None` path: the tree used last. `rescan`: scan `path` again now, ignoring what is kept.
    /// `whole`: the tool needs the finished scan, not only the folder asked about.
    pub fn pick(&mut self, path: Option<&str>, rescan: bool, whole: bool) -> Result<Pick, String> {
        self.poll();
        let last = || self.loaded.iter().max_by_key(|l| l.used).map(|l| &l.root).or(self.last.as_ref()).map(|r| r.to_string_lossy().into_owned());
        let path = path.map(str::to_string).or_else(last).ok_or("No scan yet: pass path, an absolute folder path.")?;
        let (real, at) = self.locate(&path, rescan)?;
        let l = &mut self.loaded[at];
        l.used = Instant::now();
        self.last = Some(l.root.clone());
        let l = &self.loaded[at];
        let t0 = Instant::now();
        // With everything listed the scan settles the sizes of linked files, for a few seconds at most.
        while !l.scan.is_finished() && (whole || !l.listed(&real) || l.listed(&l.root)) {
            // From the start of the scan, not of the call: calls sent together must not add their waits up.
            let over = t0.elapsed() >= WAIT_MIN && l.scan.progress().elapsed >= WAIT;
            if over || self.closed.get().is_some_and(|c| c.elapsed() >= WAIT_CLOSED) {
                break;
            }
            std::thread::sleep(Duration::from_millis(40));
        }
        self.poll();
        let l = &self.loaded[at];
        Ok(Pick { inner: l.inner.clone(), info: info(l, &real), real: real.to_string_lossy().into_owned(), running: !l.scan.is_finished() })
    }

    /// The path in its real form and the loaded tree that answers for it.
    fn locate(&mut self, path: &str, rescan: bool) -> Result<(PathBuf, usize), String> {
        // Relative to what? This server's own folder means nothing to the person ("C:" is read as the drive).
        let bare = path.trim();
        if !Path::new(bare).is_absolute() && !(cfg!(windows) && bare.len() == 2 && bare.ends_with(':')) {
            let example = if cfg!(windows) { "C:\\ or D:\\Projects" } else { "/Users/me" };
            return Err(format!("Pass an absolute path, e.g. {example}, not {path:?}"));
        }
        let real = platform::real_path(Path::new(path)).or_else(|| platform::real_path(Path::new(bare)));
        // Windows drops a dot or a space at the end of a name, and some folders exist but cannot be
        // opened: a tree that lists such a path answers for it.
        let odd = cfg!(windows) && Path::new(path.trim_end_matches(['/', '\\'])).file_name().is_some_and(|n| n.to_string_lossy().ends_with(['.', ' ']));
        if (odd || real.is_none()) && !rescan {
            let listed = self.loaded.iter().enumerate().find_map(|(i, l)| {
                let t = l.scan.tree().read();
                resolve_abs(&t, path).map(|id| (i, t.path(id)))
            });
            if let Some((i, exact)) = listed {
                if platform::stat(&exact).is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound) {
                    return Err(format!("Path not found: {path}. It was there at the last scan and is not on the disk any more; scan the folder above with rescan=true for fresh numbers."));
                }
                return Ok((PathBuf::from(path), i));
            }
        }
        let real = real.ok_or_else(|| match std::fs::canonicalize(bare) {
            Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => format!("No permission to read: {path}"),
            _ => format!("Path not found: {path}"),
        })?;
        let dir = if real.is_dir() { real.clone() } else { real.parent().map(Path::to_path_buf).unwrap_or(real.clone()) };
        let at = if rescan {
            // Older scans of folders inside would go on answering for them.
            drop_later(self.loaded.extract_if(.., |l| l.root.starts_with(&dir)).collect::<Vec<_>>());
            self.scan(&dir)
        } else if let Some(i) = self.choose(&real).or_else(|| self.choose(&dir)) {
            i
        } else {
            self.open(&dir)
        };
        Ok((real, at))
    }

    /// Of the trees that hold the path the one with the newest data, then the smallest.
    fn choose(&self, path: &Path) -> Option<usize> {
        let fit = self.loaded.iter().enumerate().filter(|(_, l)| l.holds(path));
        fit.max_by_key(|(_, l)| (l.taken, l.root.as_os_str().len())).map(|(i, _)| i)
    }

    /// The nearest snapshot of `dir` or of a folder above it, else a new scan of `dir`.
    fn open(&mut self, dir: &Path) -> usize {
        let t0 = Instant::now();
        for root in dir.ancestors() {
            // Already asked: that scan does not have the folder.
            if self.loaded.iter().any(|l| l.root == root) {
                break;
            }
            let file = snapshot::file_in(&snap_dir(), root);
            if !file.is_file() {
                continue;
            }
            if let Some((tree, meta)) = snapshot::load(&file, root) {
                eprintln!("[mcp] snapshot of {} ({} nodes) loaded in {} ms", root.display(), meta.nodes, t0.elapsed().as_millis());
                let at = self.add(root.to_path_buf(), Scan::from_snapshot(tree, &meta), 0, Some(meta.taken));
                if self.loaded[at].holds(dir) {
                    return at;
                }
                break;
            }
        }
        self.scan(dir)
    }

    fn scan(&mut self, dir: &Path) -> usize {
        self.add(dir.to_path_buf(), Scan::start(dir.to_path_buf(), ScanOptions::default()), now(), None)
    }

    fn add(&mut self, root: PathBuf, scan: Scan, started: u64, taken: Option<u64>) -> usize {
        if self.loaded.len() >= KEEP {
            if let Some(i) = self.loaded.iter().enumerate().min_by_key(|(_, l)| l.used).map(|(i, _)| i) {
                drop_later(self.loaded.swap_remove(i));
            }
        }
        let inner = Arc::new(Inner::new(self.host.clone()));
        inner.set_scan(Some(scan.tree().clone()), scan.is_finished());
        let refresh = taken.filter(|&t| now().saturating_sub(t) > FRESH).map(|_| (Scan::start(root.clone(), ScanOptions::default()), now()));
        self.loaded.push(Loaded { root, inner, scan, started, saved: taken.is_some(), taken, refresh, used: Instant::now() });
        self.loaded.len() - 1
    }

    /// Take in scans that finished since the last call: tell the tools, swap a refresh in, save snapshots.
    fn poll(&mut self) {
        for l in &mut self.loaded {
            if let Some((fresh, started)) = l.refresh.take_if(|r| r.0.is_finished()) {
                // A folder that cannot be read any more must not wipe what is known about it.
                if !fresh.progress().cancelled && snapshot::reached(fresh.tree()) {
                    drop_later(std::mem::replace(&mut l.scan, fresh));
                    l.started = started;
                    l.saved = false;
                }
            }
            if l.scan.is_finished() && !l.saved {
                l.saved = true;
                l.inner.set_scan(Some(l.scan.tree().clone()), true);
                let p = l.scan.progress();
                let ended = l.scan.ended();
                let taken = ended.duration_since(SystemTime::UNIX_EPOCH).map_or(0, |d| d.as_secs());
                l.taken = Some(taken);
                if !p.cancelled {
                    let (tree, file, ms) = (l.scan.tree().clone(), snapshot::file_in(&snap_dir(), &l.root), p.elapsed.as_millis() as u64);
                    self.saving.retain(|h| !h.is_finished());
                    self.saving.push(std::thread::spawn(move || {
                        // The window saved this root after our scan ended (it knows what was deleted since).
                        if std::fs::metadata(&file).and_then(|m| m.modified()).is_ok_and(|at| at > ended) {
                            return;
                        }
                        if let Err(e) = snapshot::save(&tree, taken, ms, &file) {
                            eprintln!("[mcp] snapshot not saved: {e}");
                        }
                    }));
                }
            }
        }
    }
}

/// Where the data of a tree comes from, for the agent: `{"root", "data"}`.
fn info(l: &Loaded, asked: &Path) -> Value {
    let p = l.scan.progress();
    let data = match l.taken {
        Some(t) => {
            let age = now().saturating_sub(t);
            let what = if l.started == 0 { "snapshot".to_string() } else { format!("scanned {} files in {:.1} s,", p.files, p.elapsed.as_secs_f64()) };
            let from = if l.started == 0 { "from " } else { "" };
            let next = match &l.refresh {
                Some(_) => "; a fresh scan runs in the background, later calls get it",
                None if age > FRESH => "; scan(path, rescan=true) for fresh numbers",
                None => "",
            };
            format!("{what} {from}{} ago{next}", ago(age))
        }
        None if l.listed(asked) => format!("just read; the scan of {} still runs ({} files so far), sizes of hard-linked files are not final yet", l.root.display(), p.files),
        None => format!("scan still running ({} files so far, {:.0} s): numbers will grow, call again in half a minute", p.files, p.elapsed.as_secs_f64()),
    };
    json!({ "root": l.root.to_string_lossy(), "data": data })
}
