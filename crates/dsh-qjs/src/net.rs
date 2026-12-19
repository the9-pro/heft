//! Real `fetch` for the QuickJS heap: reqwest (rustls/ring) on a small tokio runtime. The JS side
//! (js/web.js) calls `start`; head, body chunks, end and errors come back as [`Msg`]s on the engine
//! loop's channel, so the QuickJS thread never blocks on the network. Only allow-listed hosts are
//! reachable; everything else is refused before a socket is opened and logged as blocked.
use crate::runtime::Msg;
use std::collections::HashMap;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::Instant;

pub struct Net {
    rt: tokio::runtime::Runtime,
    follow: reqwest::Client,
    manual: reqwest::Client,
    tasks: HashMap<u64, tokio::task::AbortHandle>,
    allow: HostList,
    allow_any: bool,
}

/// Hosts `fetch` may reach, shared with the [`crate::Engine`] handle so the app can add to it while running.
pub type HostList = Arc<Mutex<Vec<String>>>;

impl Net {
    pub fn new(allow: HostList, allow_any: bool) -> Net {
        let _ = rustls::crypto::ring::default_provider().install_default();
        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().thread_name("dsh-net").build().expect("tokio");
        let build = |policy| reqwest::Client::builder().redirect(policy).no_proxy().build().expect("reqwest client");
        Net {
            follow: build(reqwest::redirect::Policy::limited(10)),
            manual: build(reqwest::redirect::Policy::none()),
            rt,
            tasks: HashMap::new(),
            allow,
            allow_any,
        }
    }

    fn allowed(&self, url: &reqwest::Url) -> bool {
        let host = url.host_str().unwrap_or("");
        if self.allow_any {
            return matches!(url.scheme(), "https" | "http");
        }
        // Plain http only to this machine (a local model server).
        let local = matches!(host, "localhost" | "127.0.0.1" | "[::1]");
        (url.scheme() == "https" || url.scheme() == "http" && local) && self.allow.lock().unwrap_or_else(|e| e.into_inner()).iter().any(|a| a == host)
    }

    /// Start a request. Returns Err(reason) synchronously when policy refuses it.
    pub fn start(&mut self, id: u64, method: &str, url: &str, headers: Vec<(String, String)>, body: Option<Vec<u8>>, redirect: &str, tx: Sender<Msg>) -> Result<(), String> {
        let parsed = reqwest::Url::parse(url).map_err(|e| format!("bad url: {e}"))?;
        if !self.allowed(&parsed) {
            eprintln!("[net] BLOCKED {method} {}://{}{}", parsed.scheme(), parsed.host_str().unwrap_or(""), parsed.path());
            return Err(format!("host {} is not in the allow list of this app", parsed.host_str().unwrap_or("?")));
        }
        let m = reqwest::Method::from_bytes(method.as_bytes()).map_err(|e| e.to_string())?;
        let client = if redirect == "follow" { self.follow.clone() } else { self.manual.clone() };
        let mut rb = client.request(m, parsed.clone());
        for (k, v) in &headers { rb = rb.header(k, v) }
        let up = body.as_ref().map_or(0, |b| b.len());
        if let Some(b) = body { rb = rb.body(b) }
        let label = format!("{method} {}{}", parsed.host_str().unwrap_or(""), parsed.path());
        let manual_error = redirect == "error";
        let t0 = Instant::now();
        let handle = self.rt.spawn(async move {
            // A connect-phase failure (reset during TCP/TLS setup: nothing was sent) is retried here, as browsers do;
            // anything later goes to JS as a fetch rejection for the harness's own retry policy.
            let mut attempt = 0;
            let res = loop {
                let this = rb.try_clone();
                match rb.send().await {
                    Ok(r) => break Ok(r),
                    Err(e) if e.is_connect() && attempt < 2 && this.is_some() => {
                        attempt += 1;
                        eprintln!("[net] {label} connect failed ({e}); retry {attempt}");
                        tokio::time::sleep(std::time::Duration::from_millis(200 * attempt)).await;
                        rb = this.unwrap();
                    }
                    Err(e) => break Err(e),
                }
            };
            let res = match res {
                Ok(r) => r,
                Err(e) => {
                    let mut chain = e.to_string();
                    let mut src = std::error::Error::source(&e);
                    while let Some(s) = src { chain.push_str(&format!(": {s}")); src = s.source(); }
                    eprintln!("[net] {label} failed after {:.0} ms: {chain}", t0.elapsed().as_secs_f64() * 1e3);
                    let _ = tx.send(Msg::NetErr { id, message: chain });
                    return;
                }
            };
            let status = res.status();
            if manual_error && status.is_redirection() {
                let _ = tx.send(Msg::NetErr { id, message: format!("redirect ({status}) with redirect: 'error'") });
                return;
            }
            let hdrs: Vec<(String, String)> = res.headers().iter().map(|(k, v)| (k.as_str().to_string(), String::from_utf8_lossy(v.as_bytes()).into_owned())).collect();
            let first_byte = t0.elapsed();
            let _ = tx.send(Msg::NetHead { id, status: status.as_u16(), status_text: status.canonical_reason().unwrap_or("").to_string(), headers: hdrs, url: res.url().to_string() });
            let mut res = res;
            let (mut down, mut chunks) = (0usize, 0u32);
            loop {
                match res.chunk().await {
                    Ok(Some(bytes)) => {
                        down += bytes.len();
                        chunks += 1;
                        if tx.send(Msg::NetChunk { id, bytes: bytes.to_vec() }).is_err() { return }
                    }
                    Ok(None) => break,
                    Err(e) => {
                        eprintln!("[net] {label} body error after {:.0} ms: {e}", t0.elapsed().as_secs_f64() * 1e3);
                        let _ = tx.send(Msg::NetErr { id, message: e.to_string() });
                        return;
                    }
                }
            }
            eprintln!("[net] {label} -> {} | {up} B up, {down} B down in {chunks} chunks | first byte {:.0} ms, total {:.0} ms", status.as_u16(),
                first_byte.as_secs_f64() * 1e3, t0.elapsed().as_secs_f64() * 1e3);
            let _ = tx.send(Msg::NetEnd { id });
        });
        self.tasks.insert(id, handle.abort_handle());
        Ok(())
    }

    pub fn abort(&mut self, id: u64) {
        if let Some(h) = self.tasks.remove(&id) {
            if !h.is_finished() { eprintln!("[net] request {id} aborted by JS"); h.abort() }
        }
    }

    pub fn forget(&mut self, id: u64) { self.tasks.remove(&id); }

    pub fn shutdown(&mut self) {
        for (_, h) in self.tasks.drain() { h.abort() }
    }
}
