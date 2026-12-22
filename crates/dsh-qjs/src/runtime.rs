//! The QuickJS thread: one Runtime/Context holding the unmodified dsh worker bundle plus the page-side client
//! (js/page.js), a single-threaded event loop (microtasks, JS timers, host messages), and the `__host` object
//! through which JS reaches Rust (codecs, crypto, fetch, persistence, images, app tools, replies).
use crate::bytecode::{self, Pack};
use crate::image_ops::Images;
use crate::net::Net;
use crate::record::Record;
use crate::store::{Op, StatusRef, Store};
use crate::{Config, Timed};
use rquickjs::{ArrayBuffer, CatchResultExt, Context, Ctx, Function, Object, Promise, Runtime, TypedArray, Value};
use serde_json::Value as Json;
use std::cell::RefCell;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::rc::Rc;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

const BASE_JS: &str = include_str!("../js/base.js");
const VENDOR_JS: &str = include_str!("../js/vendor.js");
const IDB_JS: &str = include_str!("../js/idb.js");
const WEB_JS: &str = include_str!("../js/web.js");
const PAGE_JS: &str = include_str!("../js/page.js");
/// Route `new Function(...params, body)` (the worker loader compiles every image module this way) through the cache.
const FN_CACHE_JS: &str = "(() => { const F = Function, H = __host; const W = function Function(...a) { if (a.every(x => typeof x === 'string')) return H.compileFn(a.slice(0, -1).join(','), a.length ? a[a.length - 1] : ''); return F(...a) }; W.prototype = F.prototype; globalThis.Function = W })()";

pub type Reply = Sender<Result<Json, String>>;

pub enum Msg {
    Cmd { name: String, args: Json, bytes: Option<Vec<u8>>, reply: Reply, events: Option<Sender<Timed>> },
    NetHead { id: u64, status: u16, status_text: String, headers: Vec<(String, String)>, url: String },
    NetChunk { id: u64, bytes: Vec<u8> },
    NetEnd { id: u64 },
    NetErr { id: u64, message: String },
    ToolDone { call_id: f64, result: Result<String, String> },
    /// `Store::changed_elsewhere`.
    Changed { part: String, reply: Reply },
    Shutdown,
}

struct State {
    tx: Sender<Msg>,
    net: Net,
    store: Store,
    images: Images,
    fnpack: Pack,
    replies: HashMap<u64, Reply>,
    events: HashMap<u64, Sender<Timed>>,
    ready: Option<Reply>,
    cfg: Arc<Config>,
    t_boot: Instant,
}

fn throw(ctx: &Ctx<'_>, msg: &str) -> rquickjs::Error { rquickjs::Exception::throw_type(ctx, msg) }

/// JSON made by JS. A string there may hold half of a surrogate pair (an emoji cut in two by a provider),
/// written as a `\ud83d` escape that serde refuses: such halves become U+FFFD.
fn from_js<T: serde::de::DeserializeOwned>(json: &str) -> serde_json::Result<T> {
    serde_json::from_str(json).or_else(|_| serde_json::from_str(&mend(json)))
}

fn mend(json: &str) -> String {
    let unit = |at: usize| json.get(at..at + 6).filter(|s| s.starts_with("\\u")).and_then(|s| u16::from_str_radix(&s[2..], 16).ok());
    let mut out = String::with_capacity(json.len());
    let mut at = 0;
    while let Some(i) = json[at..].find('\\').map(|i| at + i) {
        out.push_str(&json[at..i]);
        let len = match unit(i) {
            Some(0xD800..=0xDBFF) if matches!(unit(i + 6), Some(0xDC00..=0xDFFF)) => 12,
            Some(0xD800..=0xDFFF) => { out.push('\u{FFFD}'); at = i + 6; continue }
            Some(_) => 6,
            None => 2,
        };
        at = (i + len).min(json.len());
        out.push_str(&json[i..at]);
    }
    out.push_str(&json[at..]);
    out
}

fn bytes_of<'a>(b: &'a TypedArray<'_, u8>) -> &'a [u8] { unsafe { b.as_bytes() }.unwrap_or(&[]) }

fn host_object<'js>(ctx: &Ctx<'js>, st: &Rc<RefCell<State>>) -> rquickjs::Result<Object<'js>> {
    let h = Object::new(ctx.clone())?;
    let cfg = st.borrow().cfg.clone();
    let overlays: Vec<String> = (0..cfg.overlays.len()).map(|i| format!("host-file:overlay-{i}")).collect();
    h.set("overlays", serde_json::to_string(&overlays).unwrap())?;
    let tools: Vec<Json> = cfg.app.tools.iter().map(|t| serde_json::json!({ "name": t.name, "description": t.description, "inputSchema": t.schema, "readOnly": t.read_only })).collect();
    h.set("appServer", serde_json::json!({ "name": cfg.app.name, "instructions": cfg.app.instructions, "tools": tools }).to_string())?;

    // The worker's own console.log/info chatter is dropped.
    h.set("print", Function::new(ctx.clone(), |level: String, msg: String| {
        if level == "error" || level == "warn" { eprintln!("[js:{level}] {msg}") } else if msg.starts_with("[page]") { eprintln!("[js] {msg}") }
    })?)?;
    h.set("graphemes", Function::new(ctx.clone(), |s: String| {
        use unicode_segmentation::UnicodeSegmentation;
        s.graphemes(true).map(str::to_owned).collect::<Vec<_>>()
    })?)?;
    h.set("utf8Encode", Function::new(ctx.clone(), |ctx: Ctx<'js>, s: rquickjs::String<'js>| -> rquickjs::Result<ArrayBuffer<'js>> {
        ArrayBuffer::new(ctx, s.to_string().unwrap_or_default().into_bytes())
    })?)?;
    h.set("utf8Decode", Function::new(ctx.clone(), |ctx: Ctx<'js>, bytes: TypedArray<'js, u8>, fatal: bool| -> rquickjs::Result<String> {
        let b = bytes_of(&bytes);
        if fatal { std::str::from_utf8(b).map(str::to_owned).map_err(|_| throw(&ctx, "The encoded data was not valid UTF-8")) } else { Ok(String::from_utf8_lossy(b).into_owned()) }
    })?)?;
    h.set("random", Function::new(ctx.clone(), |ctx: Ctx<'js>, n: usize| -> rquickjs::Result<ArrayBuffer<'js>> {
        let mut v = vec![0u8; n];
        getrandom::fill(&mut v).expect("getrandom");
        ArrayBuffer::new(ctx, v)
    })?)?;
    h.set("digest", Function::new(ctx.clone(), |ctx: Ctx<'js>, alg: String, data: TypedArray<'js, u8>| -> rquickjs::Result<ArrayBuffer<'js>> {
        use sha2::Digest;
        let b = bytes_of(&data);
        let out = match alg.as_str() {
            "SHA-256" => sha2::Sha256::digest(b).to_vec(),
            "SHA-384" => sha2::Sha384::digest(b).to_vec(),
            "SHA-512" => sha2::Sha512::digest(b).to_vec(),
            _ => return Err(throw(&ctx, &format!("digest {alg} not supported"))),
        };
        ArrayBuffer::new(ctx, out)
    })?)?;
    h.set("inflate", Function::new(ctx.clone(), |ctx: Ctx<'js>, format: String, data: TypedArray<'js, u8>| -> rquickjs::Result<ArrayBuffer<'js>> {
        let b = bytes_of(&data);
        let mut out = Vec::with_capacity(b.len() * 4);
        let r = match format.as_str() {
            "gzip" => flate2::read::MultiGzDecoder::new(b).read_to_end(&mut out),
            "deflate" => flate2::read::ZlibDecoder::new(b).read_to_end(&mut out),
            _ => flate2::read::DeflateDecoder::new(b).read_to_end(&mut out),
        };
        r.map_err(|e| throw(&ctx, &format!("inflate: {e}")))?;
        ArrayBuffer::new(ctx, out)
    })?)?;
    h.set("deflate", Function::new(ctx.clone(), |ctx: Ctx<'js>, format: String, data: TypedArray<'js, u8>| -> rquickjs::Result<ArrayBuffer<'js>> {
        let b = bytes_of(&data);
        let lvl = flate2::Compression::fast();
        let out = match format.as_str() {
            "gzip" => { let mut e = flate2::write::GzEncoder::new(Vec::new(), lvl); e.write_all(b).and_then(|_| e.finish()) }
            "deflate" => { let mut e = flate2::write::ZlibEncoder::new(Vec::new(), lvl); e.write_all(b).and_then(|_| e.finish()) }
            _ => { let mut e = flate2::write::DeflateEncoder::new(Vec::new(), lvl); e.write_all(b).and_then(|_| e.finish()) }
        }.map_err(|e| throw(&ctx, &format!("deflate: {e}")))?;
        ArrayBuffer::new(ctx, out)
    })?)?;
    let c = cfg.clone();
    // Files compiled into the app (`fetch('host-file:<name>')`): the VFS image and the overlays.
    h.set("readFile", Function::new(ctx.clone(), move |ctx: Ctx<'js>, name: String| -> rquickjs::Result<ArrayBuffer<'js>> {
        let bytes: Option<&[u8]> = if name == "image" { Some(c.image_gz) } else { name.strip_prefix("overlay-").and_then(|i| c.overlays.get(i.parse::<usize>().ok()?)).map(|v| v.as_slice()) };
        ArrayBuffer::new(ctx.clone(), bytes.ok_or_else(|| throw(&ctx, &format!("readFile {name}: no such embedded file")))?.to_vec())
    })?)?;

    // ---- fetch
    let s = st.clone();
    h.set("fetchStart", Function::new(ctx.clone(), move |id: f64, method: String, url: String, headers: String, body: Option<ArrayBuffer<'js>>, redirect: String| -> String {
        let headers: Vec<(String, String)> = serde_json::from_str(&headers).unwrap_or_default();
        let body = body.and_then(|b| unsafe { b.as_bytes() }.map(|x| x.to_vec()));
        let mut st = s.borrow_mut();
        let tx = st.tx.clone();
        match st.net.start(id as u64, &method, &url, headers, body, &redirect, tx) { Ok(()) => String::new(), Err(e) => e }
    })?)?;
    let s = st.clone();
    h.set("fetchAbort", Function::new(ctx.clone(), move |id: f64| { s.borrow_mut().net.abort(id as u64) })?)?;

    // ---- persistence (js/idb.js)
    let s = st.clone();
    h.set("idbLoad", Function::new(ctx.clone(), move |ctx: Ctx<'js>| -> rquickjs::Result<Object<'js>> {
        let t = Instant::now();
        let recs = s.borrow_mut().store.load();
        let mut meta = Vec::with_capacity(recs.len());
        let mut blob = Vec::new();
        for (k, r) in &recs {
            match r {
                Record::Tomb => meta.push(serde_json::json!([k, 0, 0, true, 0, 0])),
                Record::File { mode, mtime, bytes } => { meta.push(serde_json::json!([k, mode, mtime, false, blob.len(), bytes.len()])); blob.extend_from_slice(bytes) }
            }
        }
        eprintln!("[store] hydrate: {} records, {:.1} KiB in {:.0} ms", recs.len(), blob.len() as f64 / 1024.0, t.elapsed().as_secs_f64() * 1e3);
        let o = Object::new(ctx.clone())?;
        o.set("meta", serde_json::to_string(&meta).unwrap())?;
        o.set("bytes", ArrayBuffer::new(ctx, blob)?)?;
        Ok(o)
    })?)?;
    let s = st.clone();
    h.set("idbCommit", Function::new(ctx.clone(), move |ops: String, blob: TypedArray<'js, u8>| -> String {
        let ops: Vec<Op> = match serde_json::from_str(&ops) { Ok(o) => o, Err(e) => return format!("bad ops: {e}") };
        s.borrow_mut().store.commit(ops, bytes_of(&blob));
        String::new()
    })?)?;

    // ---- images (sharp shim)
    let s = st.clone();
    h.set("imgDecode", Function::new(ctx.clone(), move |ctx: Ctx<'js>, bytes: TypedArray<'js, u8>| -> rquickjs::Result<String> {
        let (id, w, hh) = s.borrow_mut().images.decode(bytes_of(&bytes)).map_err(|e| throw(&ctx, &e))?;
        eprintln!("[img] decoded {w}x{hh} ({} bytes)", bytes_of(&bytes).len());
        Ok(format!("[{id},{w},{hh}]"))
    })?)?;
    let s = st.clone();
    h.set("imgFree", Function::new(ctx.clone(), move |id: u32| s.borrow_mut().images.free(id))?)?;
    let s = st.clone();
    h.set("imgRender", Function::new(ctx.clone(), move |ctx: Ctx<'js>, id: u32, w: u32, hh: u32, mime: String, q: f64| -> rquickjs::Result<Object<'js>> {
        let (bytes, t) = s.borrow().images.render(if id == 0 { None } else { Some(id) }, w, hh, &mime, q).map_err(|e| throw(&ctx, &e))?;
        eprintln!("[img] canvas {w}x{hh} -> {t} {} bytes (asked {mime} q={q})", bytes.len());
        let o = Object::new(ctx.clone())?;
        o.set("type", t)?;
        o.set("bytes", ArrayBuffer::new(ctx, bytes)?)?;
        Ok(o)
    })?)?;

    // ---- bytecode cache for `new Function`
    let s = st.clone();
    h.set("compileFn", Function::new(ctx.clone(), move |ctx: Ctx<'js>, params: String, body: String| -> rquickjs::Result<Value<'js>> {
        let src = format!("(function anonymous({params}\n) {{\n{body}\n}})");
        let mut st = s.borrow_mut();
        bytecode::eval_script(&ctx, &mut st.fnpack, &src, "anonymous")
    })?)?;

    // ---- page.js → Rust
    let s = st.clone();
    h.set("reply", Function::new(ctx.clone(), move |cid: f64, ok: bool, json: String| {
        let mut st = s.borrow_mut();
        st.events.remove(&(cid as u64));
        if let Some(r) = st.replies.remove(&(cid as u64)) {
            let _ = r.send(match from_js::<Json>(&json) {
                Ok(v) if ok => Ok(v),
                Ok(v) => Err(v.as_str().map(str::to_owned).unwrap_or_else(|| v.to_string())),
                Err(e) => Err(format!("unreadable answer: {e}")),
            });
        }
    })?)?;
    let s = st.clone();
    h.set("event", Function::new(ctx.clone(), move |cid: f64, json: String| {
        let st = s.borrow();
        if let Some(tx) = st.events.get(&(cid as u64)) {
            match from_js::<Timed>(&json) { Ok(e) => { let _ = tx.send(e); } Err(e) => eprintln!("[host] bad event {e}: {}", json.chars().take(200).collect::<String>()) }
        }
    })?)?;
    let s = st.clone();
    h.set("ready", Function::new(ctx.clone(), move |ok: bool, error: String| {
        let mut st = s.borrow_mut();
        st.fnpack.save(true);
        let info = if ok { Ok(serde_json::json!({ "boot_ms": st.t_boot.elapsed().as_secs_f64() * 1e3 })) } else { Err(error) };
        if let Some(r) = st.ready.take() { let _ = r.send(info); }
    })?)?;
    let s = st.clone();
    h.set("toolCall", Function::new(ctx.clone(), move |call_id: f64, name: String, args: String| {
        let st = s.borrow();
        let tx = st.tx.clone();
        let tool = st.cfg.app.tools.iter().find(|t| t.name == name).cloned();
        let Some(tool) = tool else { let _ = tx.send(Msg::ToolDone { call_id, result: Err(format!("unknown tool {name}")) }); return };
        // App tools run off the QuickJS thread; the loop is woken by the result message.
        std::thread::spawn(move || {
            let args: Json = from_js(&args).unwrap_or(Json::Null);
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (tool.call)(args))).unwrap_or_else(|_| Err("tool panicked".into()));
            let _ = tx.send(Msg::ToolDone { call_id, result: r });
        });
    })?)?;
    Ok(h)
}

fn call_js<'js>(ctx: &Ctx<'js>, obj: &str, method: &str, f: impl FnOnce(&Ctx<'js>, Function<'js>) -> rquickjs::Result<()>) {
    let r = (|| -> rquickjs::Result<()> {
        let o: Object = ctx.globals().get(obj)?;
        let func: Function = o.get(method)?;
        f(ctx, func)
    })().catch(ctx);
    if let Err(e) = r { eprintln!("[host] {obj}.{method} threw: {e}") }
}

pub fn run(cfg: Arc<Config>, tx: Sender<Msg>, rx: Receiver<Msg>, ready: Reply, hosts: crate::net::HostList, saved: StatusRef) {
    let t_boot = Instant::now();
    let fail = |e: String| { let _ = ready.send(Err(e)); };
    let store = match Store::open(&cfg.data_dir, saved) { Ok(s) => s, Err(e) => return fail(format!("data dir: {e}")) };
    let cache_dir = cfg.data_dir.join("cache");
    let mut scripts = Pack::open(cache_dir.join("scripts.qbc"));
    let fnpack = Pack::open(cache_dir.join("modules.qbc"));

    let st = Rc::new(RefCell::new(State {
        tx: tx.clone(), net: Net::new(hosts, cfg.allow_any_host), store, images: Images::default(), fnpack,
        replies: HashMap::new(), events: HashMap::new(), ready: Some(ready), cfg: cfg.clone(), t_boot,
    }));

    let rt = Runtime::new().unwrap();
    rt.set_max_stack_size(480 << 20);
    rt.set_gc_threshold(64 << 20);
    let ctx = Context::full(&rt).unwrap();

    let boot = ctx.with(|ctx| -> Result<(), String> {
        ctx.globals().set("__host", host_object(&ctx, &st).map_err(|e| e.to_string())?).unwrap();
        for (name, src) in [("base.js", BASE_JS), ("vendor.js", VENDOR_JS), ("idb.js", IDB_JS), ("web.js", WEB_JS)] {
            bytecode::eval_script(&ctx, &mut scripts, src, name).catch(&ctx).map_err(|e| format!("{name}: {e}"))?;
        }
        ctx.eval::<(), _>(FN_CACHE_JS).catch(&ctx).map_err(|e| e.to_string())?;
        let name = "http://localhost/worker.js";
        let key = bytecode::key(&[b"module", name.as_bytes(), cfg.worker.as_bytes()]);
        let module = match scripts.get(&key).cloned() {
            Some(b) => match unsafe { rquickjs::Module::load(ctx.clone(), &b) } { Ok(m) => m, Err(_) => { let _ = ctx.catch(); declare(&ctx, &mut scripts, key, name, cfg.worker)? } },
            None => declare(&ctx, &mut scripts, key, name, cfg.worker)?,
        };
        let (_m, p): (_, Promise) = module.eval().catch(&ctx).map_err(|e| format!("worker module: {e}"))?;
        while ctx.execute_pending_job() {}
        p.finish::<Value>().catch(&ctx).map_err(|e| format!("worker module eval: {e}"))?;
        bytecode::eval_script(&ctx, &mut scripts, PAGE_JS, "page.js").catch(&ctx).map_err(|e| format!("page.js: {e}"))?;
        Ok(())
    });
    scripts.save(true);
    if let Err(e) = boot {
        if let Some(r) = st.borrow_mut().ready.take() { let _ = r.send(Err(e)); }
        return;
    }

    // ---- event loop
    let mut next_cid: u64 = 1;
    'outer: loop {
        loop {
            match rt.execute_pending_job() {
                Ok(true) => {}
                Ok(false) => break,
                Err(e) => e.0.with(|ctx| eprintln!("[host] job threw: {:?}", ctx.catch())),
            }
        }
        let wait = ctx.with(|ctx| -> f64 {
            let Ok(timers) = ctx.globals().get::<_, Object>("__timers") else { return -1.0 };
            let Ok(next) = timers.get::<_, Function>("next") else { return -1.0 };
            next.call::<_, f64>(()).unwrap_or(-1.0)
        });
        let due = {
            let mut s = st.borrow_mut();
            s.store.tick();
            s.store.due()
        };
        // A timer far away (or NaN) would overflow Duration.
        let timer = (wait >= 0.0 || wait.is_nan()).then(|| Duration::try_from_secs_f64(wait / 1e3).unwrap_or(Duration::from_secs(86_400 * 365)));
        // Woken early for the store: `fire` below runs only the timers that are due.
        let msg = match timer.into_iter().chain(due).min() {
            Some(Duration::ZERO) => rx.try_recv().ok(),
            Some(wait) => match rx.recv_timeout(wait) { Ok(m) => Some(m), Err(RecvTimeoutError::Timeout) => None, Err(_) => break },
            None => match rx.recv() { Ok(m) => Some(m), Err(_) => break },
        };
        if let Some(m) = msg {
            // handle this message and anything else already queued, then come back for timers
            let mut m = Some(m);
            while let Some(msg) = m.take().or_else(|| rx.try_recv().ok()) {
                if matches!(msg, Msg::Shutdown) { break 'outer }
                ctx.with(|ctx| dispatch(&ctx, &st, msg, &mut next_cid));
                while matches!(rt.execute_pending_job(), Ok(true)) {}
            }
            continue;
        }
        ctx.with(|ctx| {
            let Ok(fire) = ctx.globals().get::<_, Object>("__timers").and_then(|t| t.get::<_, Function>("fire")) else { return };
            if let Err(e) = fire.call::<_, bool>(()).catch(&ctx) { eprintln!("[host] timer fire: {e}") }
        });
    }
    let mut s = st.borrow_mut();
    s.store.settle();
    eprintln!("[host] engine stopped");
    for (_, r) in s.replies.drain() { let _ = r.send(Err("engine stopped".into())); }
    s.events.clear();
    s.net.shutdown();
}

fn declare<'js>(ctx: &Ctx<'js>, pack: &mut Pack, key: bytecode::Key, name: &str, src: &str) -> Result<rquickjs::Module<'js, rquickjs::module::Declared>, String> {
    let m = rquickjs::Module::declare(ctx.clone(), name, src).catch(ctx).map_err(|e| format!("worker module: {e}"))?;
    if let Ok(b) = m.write(rquickjs::WriteOptions::default()) { pack.put(key, b) }
    Ok(m)
}

fn dispatch(ctx: &Ctx<'_>, st: &Rc<RefCell<State>>, msg: Msg, next_cid: &mut u64) {
    match msg {
        Msg::Cmd { name, args, bytes, reply, events } => {
            let cid = *next_cid;
            *next_cid += 1;
            { let mut s = st.borrow_mut(); s.replies.insert(cid, reply); if let Some(e) = events { s.events.insert(cid, e); } }
            call_js(ctx, "__api", "call", |ctx, f| {
                let b = match bytes { Some(b) => rquickjs::IntoJs::into_js(ArrayBuffer::new(ctx.clone(), b)?, ctx)?, None => Value::new_undefined(ctx.clone()) };
                f.call::<_, ()>((cid as f64, name, args.to_string(), b))
            });
        }
        Msg::NetHead { id, status, status_text, headers, url } => {
            let h = serde_json::to_string(&headers).unwrap();
            call_js(ctx, "__net", "head", |_, f| f.call::<_, ()>((id as f64, status, status_text, h, url)));
        }
        Msg::NetChunk { id, bytes } => call_js(ctx, "__net", "chunk", |ctx, f| f.call::<_, ()>((id as f64, ArrayBuffer::new(ctx.clone(), bytes)?))),
        Msg::NetEnd { id } => { st.borrow_mut().net.forget(id); call_js(ctx, "__net", "end", |_, f| f.call::<_, ()>((id as f64,))) }
        Msg::NetErr { id, message } => { st.borrow_mut().net.forget(id); call_js(ctx, "__net", "error", |_, f| f.call::<_, ()>((id as f64, message))) }
        Msg::ToolDone { call_id, result } => {
            let (ok, text) = match result { Ok(t) => (true, t), Err(e) => (false, e) };
            call_js(ctx, "__api", "toolDone", |_, f| f.call::<_, ()>((call_id, ok, text)));
        }
        Msg::Changed { part, reply } => { let _ = reply.send(Ok(Json::Bool(st.borrow().store.changed_elsewhere(&part)))); }
        Msg::Shutdown => {}
    }
}
