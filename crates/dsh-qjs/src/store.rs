//! Host-side backing for the engine's VFS mirror (its IndexedDB persistence layer). The worker writes
//! `home/**` and `workspace/**` through IndexedDB database `the9pro-engine-vfs`, store `files`; js/idb.js
//! gives it an IndexedDB shaped exactly as big as that code uses, and every committed transaction
//! lands here as one batch. One file per key under `<data>/vfs/`, written tmp+rename.
//! `home/.credentials.yaml` (the API keys) is sealed with Windows DPAPI (current user) on disk; on macOS it is
//! kept in the login Keychain and the record on disk is empty; elsewhere it is stored as is.
use sha2::Digest;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const SECRET_KEY: &str = "home/.credentials.yaml";
const MAGIC: &[u8; 4] = b"DQV1";

#[derive(Clone)]
pub enum Record { File { mode: u32, mtime: f64, bytes: Vec<u8> }, Tomb }

pub struct Store { dir: PathBuf, index: BTreeMap<String, PathBuf>, loaded: bool }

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

impl Store {
    pub fn open(data: &Path) -> std::io::Result<Store> {
        let dir = data.join("vfs");
        std::fs::create_dir_all(&dir)?;
        Ok(Store { dir, index: BTreeMap::new(), loaded: false })
    }

    /// All records (key order). Builds the key index on first call.
    pub fn load(&mut self) -> Vec<(String, Record)> {
        let mut out = Vec::new();
        self.index.clear();
        for e in std::fs::read_dir(&self.dir).into_iter().flatten().flatten() {
            let p = e.path();
            if p.extension().and_then(|x| x.to_str()) != Some("rec") { continue }
            match std::fs::read(&p).map_err(|e| e.to_string()).and_then(|b| decode(&b, &self.dir)) {
                Ok((key, rec)) => { self.index.insert(key.clone(), p); out.push((key, rec)) }
                Err(err) => eprintln!("[store] skipping unreadable record {}: {err}", p.display()),
            }
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        self.loaded = true;
        out
    }

    pub fn commit(&mut self, ops: Vec<Op>, blob: &[u8]) -> Result<usize, String> {
        if !self.loaded { self.load(); }
        let n = ops.len();
        for op in ops {
            match op {
                Op::Put { key, mode, mtime, off, len } => {
                    let bytes = blob.get(off..off + len).ok_or("put: bytes out of range")?.to_vec();
                    self.write(&key, &Record::File { mode, mtime, bytes })?
                }
                Op::Tomb { key } => self.write(&key, &Record::Tomb)?,
                Op::Del { key } => self.remove(&key),
                Op::DelRange { lo, hi } => {
                    // IDBKeyRange compares UTF-16 code units (the engine uses `${tree}/￿` as the upper bound).
                    let u16 = |s: &str| s.encode_utf16().collect::<Vec<u16>>();
                    let (lo, hi) = (u16(&lo), u16(&hi));
                    let keys: Vec<String> = self.index.keys().filter(|k| { let k = u16(k); k >= lo && k <= hi }).cloned().collect();
                    for k in keys { self.remove(&k) }
                }
            }
        }
        Ok(n)
    }

    fn write(&mut self, key: &str, rec: &Record) -> Result<(), String> {
        let p = self.dir.join(file_name(key));
        let tmp = p.with_extension("tmp");
        std::fs::write(&tmp, encode(key, rec, &self.dir)?).map_err(|e| format!("write {key}: {e}"))?;
        std::fs::rename(&tmp, &p).map_err(|e| format!("rename {key}: {e}"))?;
        self.index.insert(key.to_string(), p);
        Ok(())
    }

    fn remove(&mut self, key: &str) {
        if let Some(p) = self.index.remove(key) { let _ = std::fs::remove_file(p); }
        if key == SECRET_KEY { keychain::delete(&self.dir) }
    }
}

/// A key the engine with data folder `data` keeps under `key_ref`, read without starting it and without
/// writing anything (another app of the same user reusing a key typed there).
pub fn stored_credential(data: &Path, key_ref: &str) -> Option<String> {
    let dir = data.join("vfs");
    let (_, rec) = decode(&std::fs::read(dir.join(file_name(SECRET_KEY))).ok()?, &dir).ok()?;
    let Record::File { bytes, .. } = rec else { return None };
    credential_refs(&String::from_utf8(bytes).ok()?).into_iter().find(|r| r.0 == key_ref).map(|r| r.1)
}

/// `refs:` entries of the credentials YAML (`  NAME: value`).
fn credential_refs(yaml: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut inside = false;
    for line in yaml.lines() {
        if !line.starts_with(' ') {
            inside = line.trim_end() == "refs:";
            continue;
        }
        if inside && let Some((k, v)) = line.trim().split_once(':') {
            let v = v.trim().trim_matches(|c| c == '"' || c == '\'');
            if !v.is_empty() {
                out.push((k.trim().to_string(), v.to_string()));
            }
        }
    }
    out
}

// record: MAGIC | u32 keylen | key | u8 kind (0 file, 1 tomb, 2 DPAPI-sealed file) | u32 mode | f64 mtime | bytes
fn encode(key: &str, rec: &Record, dir: &Path) -> Result<Vec<u8>, String> {
    let mut v = Vec::new();
    v.extend_from_slice(MAGIC);
    v.extend_from_slice(&(key.len() as u32).to_le_bytes());
    v.extend_from_slice(key.as_bytes());
    match rec {
        Record::Tomb => { v.push(1); v.extend_from_slice(&0u32.to_le_bytes()); v.extend_from_slice(&0f64.to_le_bytes()) }
        Record::File { mode, mtime, bytes } => {
            let secret = key == SECRET_KEY;
            v.push(match () { _ if secret && cfg!(windows) => 2, _ if secret && cfg!(target_os = "macos") => 3, _ => 0 });
            v.extend_from_slice(&mode.to_le_bytes());
            v.extend_from_slice(&mtime.to_le_bytes());
            if secret && cfg!(windows) {
                v.extend_from_slice(&dpapi::protect(bytes)?)
            } else if secret && cfg!(target_os = "macos") {
                // The bytes live in the login Keychain; the record only says so.
                keychain::put(dir, bytes)?
            } else {
                v.extend_from_slice(bytes)
            }
        }
    }
    Ok(v)
}

fn decode(b: &[u8], dir: &Path) -> Result<(String, Record), String> {
    if b.len() < 8 || &b[..4] != MAGIC { return Err("bad magic".into()) }
    let kl = u32::from_le_bytes(b[4..8].try_into().unwrap()) as usize;
    let key = String::from_utf8(b.get(8..8 + kl).ok_or("short")?.to_vec()).map_err(|e| e.to_string())?;
    let r = &b[8 + kl..];
    if r.len() < 13 { return Err("short header".into()) }
    let mode = u32::from_le_bytes(r[1..5].try_into().unwrap());
    let mtime = f64::from_le_bytes(r[5..13].try_into().unwrap());
    let bytes = &r[13..];
    Ok((key, match r[0] {
        1 => Record::Tomb,
        2 => Record::File { mode, mtime, bytes: dpapi::unprotect(bytes)? },
        3 => Record::File { mode, mtime, bytes: keychain::get(dir)? },
        _ => Record::File { mode, mtime, bytes: bytes.to_vec() },
    }))
}

#[cfg(windows)]
mod dpapi {
    #[repr(C)]
    struct Blob { len: u32, data: *mut u8 }
    #[link(name = "crypt32")]
    unsafe extern "system" {
        fn CryptProtectData(input: *const Blob, desc: *const u16, entropy: *const Blob, reserved: *mut u8, prompt: *const u8, flags: u32, out: *mut Blob) -> i32;
        fn CryptUnprotectData(input: *const Blob, desc: *mut *mut u16, entropy: *const Blob, reserved: *mut u8, prompt: *const u8, flags: u32, out: *mut Blob) -> i32;
    }
    #[link(name = "kernel32")]
    unsafe extern "system" { fn LocalFree(p: *mut u8) -> *mut u8; }
    const UI_FORBIDDEN: u32 = 1;
    const ENTROPY: &[u8] = b"dsh-qjs credentials v1";

    fn run(f: impl FnOnce(*const Blob, *const Blob, *mut Blob) -> i32, data: &[u8]) -> Result<Vec<u8>, String> {
        let input = Blob { len: data.len() as u32, data: data.as_ptr() as *mut u8 };
        let entropy = Blob { len: ENTROPY.len() as u32, data: ENTROPY.as_ptr() as *mut u8 };
        let mut out = Blob { len: 0, data: std::ptr::null_mut() };
        if f(&input, &entropy, &mut out) == 0 { return Err(format!("DPAPI failed: {}", std::io::Error::last_os_error())) }
        let v = unsafe { std::slice::from_raw_parts(out.data, out.len as usize) }.to_vec();
        unsafe { LocalFree(out.data) };
        Ok(v)
    }
    pub fn protect(data: &[u8]) -> Result<Vec<u8>, String> {
        run(|i, e, o| unsafe { CryptProtectData(i, std::ptr::null(), e, std::ptr::null_mut(), std::ptr::null(), UI_FORBIDDEN, o) }, data)
    }
    pub fn unprotect(data: &[u8]) -> Result<Vec<u8>, String> {
        run(|i, e, o| unsafe { CryptUnprotectData(i, std::ptr::null_mut(), e, std::ptr::null_mut(), std::ptr::null(), UI_FORBIDDEN, o) }, data)
    }
}
/// macOS: the credentials record is a generic password in the login Keychain (account = the store folder).
#[cfg(target_os = "macos")]
mod keychain {
    use std::path::Path;
    const SERVICE: &str = "dsh-qjs credentials";
    fn account(dir: &Path) -> String { dir.to_string_lossy().into_owned() }
    pub fn put(dir: &Path, bytes: &[u8]) -> Result<(), String> {
        security_framework::passwords::set_generic_password(SERVICE, &account(dir), bytes).map_err(|e| format!("Keychain: {e}"))
    }
    pub fn get(dir: &Path) -> Result<Vec<u8>, String> {
        security_framework::passwords::get_generic_password(SERVICE, &account(dir)).map_err(|e| format!("Keychain: {e}"))
    }
    pub fn delete(dir: &Path) { let _ = security_framework::passwords::delete_generic_password(SERVICE, &account(dir)); }
}
#[cfg(not(target_os = "macos"))]
mod keychain {
    use std::path::Path;
    pub fn put(_: &Path, _: &[u8]) -> Result<(), String> { Err("no Keychain on this platform".into()) }
    pub fn get(_: &Path) -> Result<Vec<u8>, String> { Err("no Keychain on this platform".into()) }
    pub fn delete(_: &Path) {}
}
#[cfg(not(windows))]
mod dpapi {
    pub fn protect(d: &[u8]) -> Result<Vec<u8>, String> { Ok(d.to_vec()) }
    pub fn unprotect(d: &[u8]) -> Result<Vec<u8>, String> { Ok(d.to_vec()) }
}
