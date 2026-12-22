//! Real `fetch` for the QuickJS heap: reqwest (rustls/ring) on a small tokio runtime. The JS side
//! (js/web.js) calls `start`; head, body chunks, end and errors come back as [`Msg`]s on the engine
//! loop's channel, so the QuickJS thread never blocks on the network. Only allow-listed hosts are
//! reachable; everything else is refused before a socket is opened and logged as blocked.
use crate::runtime::Msg;
use std::collections::HashMap;
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub struct Net {
    rt: tokio::runtime::Runtime,
    clients: Arc<Clients>,
    tasks: HashMap<u64, tokio::task::AbortHandle>,
    allow: HostList,
    allow_any: bool,
}

/// Hosts `fetch` may reach, shared with the [`crate::Engine`] handle so the app can add to it while running.
pub type HostList = Arc<Mutex<Vec<String>>>;

/// This computer or the local network: the only hosts plain http may go to, and never through a proxy.
fn is_local(host: &str) -> bool {
    match host.trim_start_matches('[').trim_end_matches(']').parse::<std::net::IpAddr>() {
        Ok(std::net::IpAddr::V4(a)) => a.is_loopback() || a.is_private() || a.is_link_local() || matches!(a.octets(), [100, 64..=127, ..]),
        Ok(std::net::IpAddr::V6(a)) => a.is_loopback() || a.is_unique_local() || a.is_unicast_link_local(),
        Err(_) => !host.is_empty() && (!host.contains('.') || [".localhost", ".local", ".lan", ".home.arpa"].iter().any(|s| host.ends_with(s))),
    }
}

/// An address the engine can be pointed at: https, or plain http to this computer or the local network.
pub fn endpoint_ok(url: &str) -> bool {
    reqwest::Url::parse(url).is_ok_and(|u| match u.scheme() { "https" => u.host_str().is_some(), "http" => u.host_str().is_some_and(is_local), _ => false })
}

/// Which client a request goes through: redirects followed or not, past the proxy or not.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct Kind { follow: bool, direct: bool }

/// Clients by kind, made when first needed. The proxy is the one of the environment, else of the system.
#[derive(Default)]
struct Clients(Mutex<HashMap<Kind, reqwest::Client>>);

impl Clients {
    fn get(&self, k: Kind, fresh: bool) -> reqwest::Result<reqwest::Client> {
        let mut map = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(c) = map.get(&k).filter(|_| !fresh) { return Ok(c.clone()) }
        let _ = rustls::crypto::ring::default_provider().install_default();
        let b = reqwest::Client::builder().redirect(if k.follow { reqwest::redirect::Policy::limited(10) } else { reqwest::redirect::Policy::none() });
        let c = if k.direct { b.no_proxy() } else { b }.build()?;
        map.insert(k, c.clone());
        Ok(c)
    }

    fn request(&self, m: reqwest::Method, url: reqwest::Url, follow: bool) -> reqwest::Result<reqwest::RequestBuilder> {
        Ok(self.get(Kind { follow, direct: is_local(url.host_str().unwrap_or("")) }, false)?.request(m, url))
    }

    /// A connect-phase failure (reset during TCP/TLS setup: nothing was sent) is retried here, as browsers do:
    /// first with the proxy settings read again (a VPN was switched on or off), then past the proxy.
    /// Anything later goes to the caller.
    async fn send(&self, mut req: reqwest::Request, follow: bool, label: &str) -> reqwest::Result<reqwest::Response> {
        let mut k = Kind { follow, direct: is_local(req.url().host_str().unwrap_or("")) };
        let mut attempt = 0;
        loop {
            let again = req.try_clone();
            match (self.get(k, attempt == 1)?.execute(req).await, again) {
                (Err(e), Some(r)) if e.is_connect() && attempt < 2 => {
                    attempt += 1;
                    eprintln!("[net] {label} connect failed ({e}); retry {attempt}");
                    tokio::time::sleep(Duration::from_millis(200 * attempt)).await;
                    k.direct |= attempt == 2;
                    req = r;
                }
                (r, _) => return r,
            }
        }
    }
}

fn chain(e: &reqwest::Error) -> String {
    let mut out = e.to_string();
    let mut src = std::error::Error::source(e);
    while let Some(s) = src { out.push_str(&format!(": {s}")); src = s.source(); }
    out
}

/// One GET by the app itself, on the same path to the network as the engine's requests: status and body
/// (at most `limit` bytes). Blocks.
pub fn http_get(url: &str, headers: &[(&str, &str)], timeout: Duration, limit: usize) -> Result<(u16, Vec<u8>), String> {
    let clients = Clients::default();
    let mut rb = clients.request(reqwest::Method::GET, reqwest::Url::parse(url).map_err(|e| e.to_string())?, true).map_err(|e| chain(&e))?;
    for (k, v) in headers { rb = rb.header(*k, *v) }
    let req = rb.build().map_err(|e| chain(&e))?;
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().map_err(|e| e.to_string())?;
    let get = async {
        let label = format!("GET {}{}", req.url().host_str().unwrap_or(""), req.url().path());
        let mut res = clients.send(req, true, &label).await.map_err(|e| chain(&e))?;
        let (status, mut body) = (res.status().as_u16(), Vec::new());
        while let Some(c) = res.chunk().await.map_err(|e| chain(&e))? {
            if body.len() + c.len() > limit { return Err("the answer is too long".to_string()) }
            body.extend_from_slice(&c);
        }
        Ok((status, body))
    };
    rt.block_on(async { tokio::time::timeout(timeout, get).await.unwrap_or_else(|_| Err("timed out".into())) })
}

impl Net {
    pub fn new(allow: HostList, allow_any: bool) -> Net {
        let rt = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().thread_name("dsh-net").build().expect("tokio");
        Net {
            clients: Arc::default(),
            rt,
            tasks: HashMap::new(),
            allow,
            allow_any,
        }
    }

    /// Why this address may not be reached.
    fn refused(&self, url: &reqwest::Url) -> Option<String> {
        let host = url.host_str().unwrap_or("?");
        if self.allow_any {
            return (!matches!(url.scheme(), "https" | "http")).then(|| format!("{} addresses are not supported", url.scheme()));
        }
        if !self.allow.lock().unwrap_or_else(|e| e.into_inner()).iter().any(|a| a == host) {
            return Some(format!("host {host} is not in the allow list of this app"));
        }
        (!endpoint_ok(url.as_str())).then(|| format!("{}:// to {host} is refused: only https, or http in the local network", url.scheme()))
    }

    /// Start a request. Returns Err(reason) synchronously when policy refuses it.
    pub fn start(&mut self, id: u64, method: &str, url: &str, headers: Vec<(String, String)>, body: Option<Vec<u8>>, redirect: &str, tx: Sender<Msg>) -> Result<(), String> {
        let parsed = reqwest::Url::parse(url).map_err(|e| format!("bad url: {e}"))?;
        if let Some(why) = self.refused(&parsed) {
            eprintln!("[net] BLOCKED {method} {}://{}{}", parsed.scheme(), parsed.host_str().unwrap_or(""), parsed.path());
            return Err(why);
        }
        let m = reqwest::Method::from_bytes(method.as_bytes()).map_err(|e| e.to_string())?;
        let (clients, follow) = (self.clients.clone(), redirect == "follow");
        let mut rb = clients.request(m, parsed.clone(), follow).map_err(|e| chain(&e))?;
        for (k, v) in &headers { rb = rb.header(k, v) }
        let up = body.as_ref().map_or(0, |b| b.len());
        if let Some(b) = body { rb = rb.body(b) }
        let req = rb.build().map_err(|e| chain(&e))?;
        let label = format!("{method} {}{}", parsed.host_str().unwrap_or(""), parsed.path());
        let manual_error = redirect == "error";
        let t0 = Instant::now();
        let handle = self.rt.spawn(async move {
            // A failure goes to JS as a fetch rejection for the harness's own retry policy.
            let res = match clients.send(req, follow, &label).await {
                Ok(r) => r,
                Err(e) => {
                    let chain = chain(&e);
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
