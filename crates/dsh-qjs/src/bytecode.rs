//! QuickJS bytecode cache: the worker bundle (an ES module) and the ~600 image modules the worker's
//! loader compiles with `new Function(...params, body)`. Entries are keyed by SHA-256 of the source
//! (plus a format tag), so a changed bundle or image simply misses. One pack file per kind in
//! `<cache dir>`, rewritten when new entries were compiled.
use rquickjs::{Ctx, Value, qjs};
use sha2::Digest;
use std::collections::HashMap;
use std::ffi::CString;
use std::path::PathBuf;

const TAG: &[u8] = concat!("dsh-qjs bytecode v1 rquickjs 0.14.0 ", env!("CARGO_PKG_VERSION")).as_bytes();

pub type Key = [u8; 32];

pub fn key(parts: &[&[u8]]) -> Key {
    let mut h = sha2::Sha256::new();
    h.update(TAG);
    for p in parts { h.update((p.len() as u64).to_le_bytes()); h.update(p) }
    h.finalize().into()
}

#[derive(Default)]
pub struct Pack { path: Option<PathBuf>, entries: HashMap<Key, Vec<u8>>, used: std::collections::HashSet<Key>, dirty: bool }

impl Pack {
    pub fn open(path: PathBuf) -> Pack {
        let mut p = Pack { path: Some(path), ..Default::default() };
        if let Some(b) = p.path.as_ref().and_then(|f| std::fs::read(f).ok()) {
            let mut at = 0;
            while at + 36 <= b.len() {
                let k: Key = b[at..at + 32].try_into().unwrap();
                let n = u32::from_le_bytes(b[at + 32..at + 36].try_into().unwrap()) as usize;
                at += 36;
                if at + n > b.len() { break }
                p.entries.insert(k, b[at..at + n].to_vec());
                at += n;
            }
        }
        p
    }
    /// False once closed at READY: later compiles are not kept.
    pub fn enabled(&self) -> bool { self.path.is_some() }
    pub fn get(&mut self, k: &Key) -> Option<&Vec<u8>> { if self.entries.contains_key(k) { self.used.insert(*k); } self.entries.get(k) }
    pub fn put(&mut self, k: Key, v: Vec<u8>) { self.entries.insert(k, v); self.used.insert(k); self.dirty = true }
    /// Write the entries used in this run (a changed bundle's stale entries drop out). With `close`, also free the
    /// in-memory copy and stop caching: called at READY, so the pack holds exactly the boot set.
    pub fn save(&mut self, close: bool) {
        let Some(path) = self.path.clone() else { return };
        let stale = self.entries.len() - self.used.len();
        if close { self.path = None }
        if self.dirty || stale > 0 {
            let mut out = Vec::new();
            for (k, v) in &self.entries { if self.used.contains(k) { out.extend_from_slice(k); out.extend_from_slice(&(v.len() as u32).to_le_bytes()); out.extend_from_slice(v) } }
            if let Some(d) = path.parent() { let _ = std::fs::create_dir_all(d); }
            let tmp = path.with_extension("tmp");
            if std::fs::write(&tmp, &out).and_then(|_| std::fs::rename(&tmp, &path)).is_ok() {
                eprintln!("[cache] wrote {} ({} entries, {:.1} MiB, {stale} stale dropped)", path.display(), self.used.len(), out.len() as f64 / 1048576.0);
            }
            self.dirty = false;
        }
        if close { self.entries = HashMap::new(); self.used.clear() }
    }
}

fn is_exception(v: qjs::JSValue) -> bool { unsafe { qjs::JS_VALUE_GET_TAG(v) == qjs::JS_TAG_EXCEPTION } }

/// Compile `src` as a global (sloppy) script without running it; returns bytecode bytes.
pub fn compile_script(ctx: &Ctx<'_>, src: &str, filename: &str) -> rquickjs::Result<Vec<u8>> {
    let raw = ctx.as_raw().as_ptr();
    let mut code = src.as_bytes().to_vec();
    let len = code.len();
    code.push(0);
    let name = CString::new(filename).unwrap();
    unsafe {
        let f = qjs::JS_Eval(raw, code.as_ptr().cast(), len as _, name.as_ptr(), (qjs::JS_EVAL_TYPE_GLOBAL | qjs::JS_EVAL_FLAG_COMPILE_ONLY) as i32);
        if is_exception(f) { return Err(rquickjs::Error::Exception) }
        let out = write_and_free(raw, f);
        out.ok_or(rquickjs::Error::Unknown)
    }
}

unsafe fn write_and_free(raw: *mut qjs::JSContext, f: qjs::JSValue) -> Option<Vec<u8>> {
    unsafe {
        let mut size: qjs::size_t = 0;
        let p = qjs::JS_WriteObject(raw, &mut size, f, qjs::JS_WRITE_OBJ_BYTECODE as i32);
        qjs::JS_FreeValue(raw, f);
        if p.is_null() { return None }
        let v = std::slice::from_raw_parts(p, size as usize).to_vec();
        qjs::js_free(raw, p.cast());
        Some(v)
    }
}

/// Run script bytecode; returns the script's completion value. Ok(None): bytecode unreadable (stale format).
pub fn run_bytecode<'js>(ctx: &Ctx<'js>, bytes: &[u8]) -> rquickjs::Result<Option<Value<'js>>> {
    let raw = ctx.as_raw().as_ptr();
    unsafe {
        let f = qjs::JS_ReadObject(raw, bytes.as_ptr(), bytes.len() as _, qjs::JS_READ_OBJ_BYTECODE as i32);
        if is_exception(f) { let _ = ctx.catch(); return Ok(None) }
        let v = qjs::JS_EvalFunction(raw, f);
        if is_exception(v) { return Err(rquickjs::Error::Exception) }
        Ok(Some(Value::from_raw(ctx.clone(), v)))
    }
}

/// Cached script evaluation (compile on miss).
pub fn eval_script<'js>(ctx: &Ctx<'js>, pack: &mut Pack, src: &str, filename: &str) -> rquickjs::Result<Value<'js>> {
    let k = key(&[b"script", filename.as_bytes(), src.as_bytes()]);
    if let Some(b) = pack.get(&k).cloned() {
        if let Some(v) = run_bytecode(ctx, &b)? { return Ok(v) }
    }
    let b = compile_script(ctx, src, filename)?;
    let v = run_bytecode(ctx, &b)?.ok_or(rquickjs::Error::Unknown)?;
    if pack.enabled() { pack.put(k, b) }
    Ok(v)
}
