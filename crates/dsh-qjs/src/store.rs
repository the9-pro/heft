//! Host-side backing for the engine's VFS mirror (its IndexedDB persistence layer). The worker writes
//! `home/**` and `workspace/**` through IndexedDB database `the9pro-engine-vfs`, store `files`; js/idb.js
//! gives it an IndexedDB shaped exactly as big as that code uses, and every committed transaction
//! lands here as one batch. One file per key under `<data>/vfs/`, written tmp+rename (`record.rs`).
//!
//! A write that fails is never reported to the engine: its mirror would stay off until the next start and
//! lose everything after it. The record waits here and is tried again until the disk takes it.
use crate::credentials;
use crate::record::{Record, SECRET_KEY, Unread, decode, encode, keychain};
use sha2::Digest;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// How often waiting records are tried again and session files are flushed to the disk.
const TICK: Duration = Duration::from_secs(5);

/// What the app may want to tell the person, shared with [`crate::Handle`].
#[derive(Default)]
pub struct Status {
    /// Why the last write failed, while something still waits to be saved.
    pub save_error: Option<String>,
    /// Why the API keys as last changed could not be saved, when only another change of them tries again.
    pub keys_unsaved: Option<String>,
    /// The saved API keys were there at start but could not be read.
    pub keys_unreadable: bool,
}
pub type StatusRef = Arc<Mutex<Status>>;

pub struct Store {
    dir: PathBuf,
    index: BTreeMap<String, PathBuf>,
    loaded: bool,
    /// Records the disk did not take yet: the last content of each key.
    pending: BTreeMap<String, Record>,
    /// Files that could not be read at load: copied aside before they are replaced.
    unreadable: HashSet<PathBuf>,
    /// Files replaced without a flush to the disk; the last flushed one waits next to them as `.bak`.
    unsynced: HashSet<PathBuf>,
    /// The credentials document as the engine knows it. The one on disk may hold keys another process saved.
    seen_secret: String,
    /// Each file as this process last read or wrote it.
    stamps: HashMap<PathBuf, Stamp>,
    next_tick: Instant,
    status: StatusRef,
}

#[derive(serde::Deserialize)]
#[serde(tag = "op", rename_all = "camelCase")]
pub enum Op {
    Put { key: String, mode: u32, mtime: f64, off: usize, len: usize },
    Tomb { key: String },
    Del { key: String },
    DelRange { lo: String, hi: String },
}

fn file_name(key: &str) -> String {
    let h = sha2::Sha256::digest(key.as_bytes());
    h[..16].iter().map(|b| format!("{b:02x}")).collect::<String>() + ".rec"
}

/// Conversation journals are rewritten several times a second while an answer streams: a flush each time
/// would stall the engine thread on a slow disk.
fn lazy(key: &str) -> bool { key.ends_with(".jsonl") }

/// The Keychain asks the person: only their own saving of a key may try again.
fn retryable(key: &str) -> bool { !(cfg!(target_os = "macos") && key == SECRET_KEY) }

/// A short wait for another program (an antivirus, a backup) to let go of a file.
fn patient<T>(mut f: impl FnMut() -> std::io::Result<T>) -> std::io::Result<T> {
    for _ in 0..4 {
        match f() {
            Err(e) if cfg!(windows) && matches!(e.raw_os_error(), Some(5 | 32 | 33)) => std::thread::sleep(Duration::from_millis(25)),
            r => return r,
        }
    }
    f()
}

fn read(p: &Path, dir: &Path) -> Result<(String, Record), Unread> {
    let (key, rec) = decode(&patient(|| std::fs::read(p)).map_err(|e| e.to_string())?, dir)?;
    match &rec {
        // Power lost before the data reached the disk leaves zeros.
        Record::File { bytes, .. } if lazy(&key) && bytes.contains(&0) => Err("zeros in the text".into()),
        _ => Ok((key, rec)),
    }
}

type Stamp = Option<(std::time::SystemTime, u64)>;
fn stamp(p: &Path) -> Stamp { std::fs::metadata(p).ok().and_then(|m| Some((m.modified().ok()?, m.len()))) }

fn text(rec: &Record) -> String {
    match rec { Record::File { bytes, .. } => String::from_utf8_lossy(bytes).into_owned(), Record::Tomb => String::new() }
}

impl Store {
    pub fn open(data: &Path, status: StatusRef) -> std::io::Result<Store> {
        let dir = data.join("vfs");
        std::fs::create_dir_all(&dir)?;
        Ok(Store {
            dir, index: BTreeMap::new(), loaded: false, pending: BTreeMap::new(), unreadable: HashSet::new(), unsynced: HashSet::new(),
            seen_secret: String::new(), stamps: HashMap::new(), next_tick: Instant::now(), status,
        })
    }

    /// All records (key order). Builds the key index on first call.
    pub fn load(&mut self) -> Vec<(String, Record)> {
        let mut out = BTreeMap::new();
        self.index.clear();
        let mut files = BTreeSet::new();
        for e in std::fs::read_dir(&self.dir).into_iter().flatten().flatten() {
            let p = e.path();
            match p.extension().and_then(|x| x.to_str()) {
                Some("rec" | "bak") => { files.insert(p.with_extension("rec")); }
                Some("tmp") if e.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|d| d > Duration::from_secs(86_400))) => { let _ = std::fs::remove_file(p); }
                _ => {}
            }
        }
        for p in files {
            self.stamps.insert(p.clone(), stamp(&p));
            let r = read(&p, &self.dir).or_else(|e| {
                eprintln!("[store] unreadable record {}: {}", p.display(), e.text);
                if p.exists() { self.unreadable.insert(p.clone()); }
                read(&p.with_extension("bak"), &self.dir)
            });
            if let Ok((key, rec)) = r { self.index.insert(key.clone(), p); out.insert(key, rec); }
        }
        let secret = self.dir.join(file_name(SECRET_KEY));
        self.status.lock().unwrap_or_else(|e| e.into_inner()).keys_unreadable = self.unreadable.contains(&secret);
        self.seen_secret = out.get(SECRET_KEY).map(text).unwrap_or_default();
        out.extend(self.pending.clone());
        self.loaded = true;
        out.into_iter().collect()
    }

    pub fn commit(&mut self, ops: Vec<Op>, blob: &[u8]) {
        if !self.loaded { self.load(); }
        for op in ops {
            match op {
                Op::Put { key, mode, mtime, off, len } => match blob.get(off..off + len) {
                    Some(bytes) => self.put(key, Record::File { mode, mtime, bytes: bytes.to_vec() }),
                    None => eprintln!("[store] put {key}: bytes out of range"),
                },
                Op::Tomb { key } => self.put(key, Record::Tomb),
                Op::Del { key } => self.remove(&key),
                Op::DelRange { lo, hi } => {
                    // IDBKeyRange compares UTF-16 code units (the engine uses `${tree}/￿` as the upper bound).
                    let u16 = |s: &str| s.encode_utf16().collect::<Vec<u16>>();
                    let (lo, hi) = (u16(&lo), u16(&hi));
                    let keys: BTreeSet<String> = self.index.keys().chain(self.pending.keys()).filter(|k| { let k = u16(k); k >= lo && k <= hi }).cloned().collect();
                    for k in keys { self.remove(&k) }
                }
            }
        }
        self.report(None);
    }

    fn put(&mut self, key: String, rec: Record) {
        self.pending.remove(&key);
        if let Err(e) = self.write(&key, &rec) {
            eprintln!("[store] {key} not saved yet: {e}");
            self.arm();
            let again = retryable(&key);
            self.pending.insert(key, rec);
            if again { self.report(Some(e)) } else { self.status.lock().unwrap_or_else(|e| e.into_inner()).keys_unsaved = Some(e) }
        }
    }

    /// Time of the next `tick`, None when nothing waits.
    pub fn due(&self) -> Option<Duration> {
        (!self.unsynced.is_empty() || self.pending.keys().any(|k| retryable(k))).then(|| self.next_tick.saturating_duration_since(Instant::now()))
    }

    fn arm(&mut self) {
        if self.due().is_none() { self.next_tick = Instant::now() + TICK }
    }

    /// Save what waits, when it is time to.
    pub fn tick(&mut self) {
        if self.due().is_some_and(|d| d.is_zero()) { self.settle() }
    }

    /// Flush the files written without it, and try the waiting records again.
    pub fn settle(&mut self) {
        for p in std::mem::take(&mut self.unsynced) {
            // Opened for writing: Windows flushes only such a handle.
            match std::fs::OpenOptions::new().write(true).open(&p).and_then(|f| f.sync_all()) {
                Ok(()) => { let _ = std::fs::remove_file(p.with_extension("bak")); }
                Err(_) if !p.exists() => {}
                Err(_) => { self.unsynced.insert(p); }
            }
        }
        let keys: Vec<String> = self.pending.keys().filter(|k| retryable(k)).cloned().collect();
        let mut error = None;
        for k in keys {
            let Some(rec) = self.pending.remove(&k) else { continue };
            if let Err(e) = self.write(&k, &rec) { self.pending.insert(k, rec); error = Some(e) }
        }
        self.next_tick = Instant::now() + TICK;
        self.report(error);
    }

    fn report(&self, error: Option<String>) {
        let mut s = self.status.lock().unwrap_or_else(|e| e.into_inner());
        if !self.pending.contains_key(SECRET_KEY) { s.keys_unsaved = None }
        if !self.pending.keys().any(|k| retryable(k)) { s.save_error = None } else if error.is_some() { s.save_error = error }
    }

    fn write(&mut self, key: &str, rec: &Record) -> Result<(), String> {
        let p = self.dir.join(file_name(key));
        let merged = if key == SECRET_KEY { self.merge_secret(&p, rec)? } else { None };
        let bytes = encode(key, merged.as_ref().unwrap_or(rec), &self.dir)?;
        // Two processes may share the folder.
        let tmp = p.with_extension(format!("{}.tmp", std::process::id()));
        let r = self.replace(&tmp, &p, &bytes, lazy(key));
        if r.is_err() { let _ = std::fs::remove_file(&tmp); }
        r.map_err(|e| e.to_string())?;
        self.unreadable.remove(&p);
        if key == SECRET_KEY {
            self.seen_secret = text(rec);
            self.status.lock().unwrap_or_else(|e| e.into_inner()).keys_unreadable = false;
        }
        self.stamps.insert(p.clone(), stamp(&p));
        self.index.insert(key.to_string(), p);
        Ok(())
    }

    fn replace(&mut self, tmp: &Path, p: &Path, bytes: &[u8], lazy: bool) -> std::io::Result<()> {
        let mut f = std::fs::File::create(tmp)?;
        std::io::Write::write_all(&mut f, bytes)?;
        if !lazy { f.sync_all()?; }
        drop(f);
        // An unreadable file is put aside for good (an older `.bak` may have been loaded instead of it: that one
        // stays). A flushed journal is good for sure: it stays as `.bak` until the new one is flushed too.
        let aside = if self.unreadable.contains(p) { Some("bad") } else if lazy && !self.unsynced.contains(p) { Some("bak") } else { None };
        let aside = aside.map(|x| p.with_extension(x)).filter(|to| patient(|| std::fs::rename(p, to)).is_ok());
        if let Err(e) = patient(|| std::fs::rename(tmp, p)) {
            if let Some(old) = aside { let _ = std::fs::rename(old, p); }
            return Err(e);
        }
        if lazy {
            self.arm();
            self.unsynced.insert(p.to_path_buf());
        }
        Ok(())
    }

    /// Keys on disk the engine does not know (saved by another process since, or unreadable at start) stay.
    fn merge_secret(&self, p: &Path, rec: &Record) -> Result<Option<Record>, String> {
        let Record::File { mode, mtime, bytes } = rec else { return Ok(None) };
        if !p.exists() { return Ok(None) }
        let disk = match read(p, &self.dir) {
            Ok((_, r)) => text(&r),
            // The Keychain item holds every key: replaced only once it could be read, or is gone.
            Err(e) if e.refused => return Err(e.text),
            Err(_) => return Ok(None),
        };
        let ours = String::from_utf8_lossy(bytes);
        Ok(credentials::merge(&self.seen_secret, &ours, &disk).map(|t| Record::File { mode: *mode, mtime: *mtime, bytes: t.into_bytes() }))
    }

    /// Another process wrote or removed a journal with `part` in its key since this one read it: the engine
    /// here works from an old copy, and writing it back would undo theirs.
    pub fn changed_elsewhere(&self, part: &str) -> bool {
        self.index.iter().any(|(k, p)| lazy(k) && k.contains(part) && self.stamps.get(p).is_some_and(|s| *s != stamp(p)))
    }

    fn remove(&mut self, key: &str) {
        self.pending.remove(key);
        if let Some(p) = self.index.remove(key) {
            self.unsynced.remove(&p);
            let _ = std::fs::remove_file(p.with_extension("bak"));
            let _ = std::fs::remove_file(p);
        }
        if key == SECRET_KEY { self.seen_secret.clear(); keychain::delete(&self.dir) }
    }
}

/// A key the engine with data folder `data` keeps under `key_ref`, read without starting it and without
/// writing anything (another app of the same user reusing a key typed there).
pub fn stored_credential(data: &Path, key_ref: &str) -> Option<String> {
    let dir = data.join("vfs");
    let (_, rec) = decode(&std::fs::read(dir.join(file_name(SECRET_KEY))).ok()?, &dir).ok()?;
    let Record::File { bytes, .. } = rec else { return None };
    credentials::refs(&String::from_utf8(bytes).ok()?).into_iter().find(|r| r.0 == key_ref).map(|r| r.1)
}
