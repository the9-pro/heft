//! How one record of the store looks on disk, and where the API keys go: `home/.credentials.yaml` is sealed with
//! Windows DPAPI (current user); on macOS it is kept in the login Keychain and the record on disk is empty;
//! elsewhere it is stored as is.
use std::path::Path;

pub const SECRET_KEY: &str = "home/.credentials.yaml";
const MAGIC: &[u8; 4] = b"DQV1";

#[derive(Clone)]
pub enum Record { File { mode: u32, mtime: f64, bytes: Vec<u8> }, Tomb }

/// Why a record could not be read. `refused`: its content is there, but the Keychain did not hand it over.
pub struct Unread { pub refused: bool, pub text: String }
impl From<String> for Unread { fn from(text: String) -> Self { Unread { refused: false, text } } }
impl From<&str> for Unread { fn from(text: &str) -> Self { text.to_string().into() } }

// record: MAGIC | u32 keylen | key | u8 kind (0 file, 1 tomb, 2 DPAPI-sealed file) | u32 mode | f64 mtime | bytes
pub fn encode(key: &str, rec: &Record, dir: &Path) -> Result<Vec<u8>, String> {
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

pub fn decode(b: &[u8], dir: &Path) -> Result<(String, Record), Unread> {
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
pub mod keychain {
    use super::Unread;
    use std::path::Path;
    const SERVICE: &str = "dsh-qjs credentials";
    /// errSecItemNotFound: deleted by the person, or the folder came from elsewhere.
    const NOT_FOUND: i32 = -25300;
    fn account(dir: &Path) -> String { dir.to_string_lossy().into_owned() }
    pub fn put(dir: &Path, bytes: &[u8]) -> Result<(), String> {
        security_framework::passwords::set_generic_password(SERVICE, &account(dir), bytes).map_err(|e| format!("Keychain: {e}"))
    }
    pub fn get(dir: &Path) -> Result<Vec<u8>, Unread> {
        security_framework::passwords::get_generic_password(SERVICE, &account(dir))
            .map_err(|e| Unread { refused: e.code() != NOT_FOUND, text: format!("Keychain: {e}") })
    }
    pub fn delete(dir: &Path) { let _ = security_framework::passwords::delete_generic_password(SERVICE, &account(dir)); }
}
#[cfg(not(target_os = "macos"))]
pub mod keychain {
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
