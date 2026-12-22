//! What `web_read` may open: addresses that came from outside (search results, pages, the person), and
//! only on public machines.

use crate::{ItemKind, ToolCall};
use crate::hub::Inner;
use parking_lot::Mutex;
use std::collections::HashSet;
use std::net::{IpAddr, Ipv4Addr, ToSocketAddrs};
use std::sync::LazyLock;
use std::time::Duration;
use ureq::config::Config;
use ureq::http::Uri;
use ureq::unversioned::resolver::{DefaultResolver, ResolvedSocketAddrs, Resolver};
use ureq::unversioned::transport::{DefaultConnector, NextTimeout};

/// Addresses seen in search results and in links of pages read, in `canon` form.
static SEEN: LazyLock<Mutex<HashSet<String>>> = LazyLock::new(Default::default);
const MAX_SEEN: usize = 20_000;

/// Reference sites open at any address: nobody but their owner sees what is asked there.
const REFERENCE: [&str; 3] = ["microsoft.com", "apple.com", "wikipedia.org"];

const NOT_PUBLIC: &str = "only public web pages: this address is on this computer or the local network";

/// An address for comparing: no scheme, "www.", fragment or slash at the end, host in small letters.
fn canon(url: &str) -> String {
    let rest = url.split_once("://").map_or(url, |r| r.1);
    let rest = rest.split('#').next().unwrap_or("").trim_end_matches('/');
    let (host, path) = rest.split_at(rest.find(['/', '?']).unwrap_or(rest.len()));
    let host = host.to_ascii_lowercase();
    format!("{}{path}", host.strip_prefix("www.").unwrap_or(&host))
}

pub fn remember<'a>(urls: impl Iterator<Item = &'a str>) {
    let mut seen = SEEN.lock();
    if seen.len() > MAX_SEEN {
        seen.clear();
    }
    seen.extend(urls.map(canon));
}

/// Did `url` come from a search, a page or the person? An agent's own web search is only seen in the conversation.
pub fn known(inner: &Inner, url: &str) -> bool {
    let url = canon(url);
    if SEEN.lock().contains(&url) {
        return true;
    }
    // An agent's search repeats its query in the result: an address put there did not come from outside.
    let asked = |t: &ToolCall| t.name == "web_search" && t.args["query"].as_str().is_some_and(|q| q.to_lowercase().contains(&url.to_lowercase()));
    let chat = inner.chat.read().clone();
    chat.items.iter().any(|i| match &i.kind {
        ItemKind::User(text) => mentions(text, &url),
        ItemKind::Tool(t) if !t.failed && matches!(t.name.as_str(), "web_search" | "web_read") => t.result.as_deref().is_some_and(|r| mentions(r, &url)) && !asked(t),
        _ => false,
    })
}

fn mentions(text: &str, url: &str) -> bool {
    let ends = |c: char| c.is_whitespace() || matches!(c, '"' | '\'' | '<' | '>' | '[' | ']' | '{' | '}' | '`' | '|' | '\\');
    text.split(ends).filter(|w| w.contains('.')).any(|w| {
        let w = w.trim_start_matches('(').trim_end_matches(['.', ',', ';', ':', '!', '?']);
        canon(w) == url || canon(w.trim_end_matches(')')) == url
    })
}

/// Host and port of an http(s) address.
fn host_port(url: &str) -> (String, u16) {
    let uri: Option<Uri> = url.parse().ok();
    let host = uri.as_ref().and_then(|u| u.host()).unwrap_or("").trim_matches(['[', ']']).to_ascii_lowercase();
    let port = uri.as_ref().and_then(|u| u.port_u16()).unwrap_or(if url.starts_with("https") { 443 } else { 80 });
    (host, port)
}

pub fn reference_site(url: &str) -> bool {
    let (host, _) = host_port(url);
    REFERENCE.iter().any(|r| host.strip_suffix(r).is_some_and(|h| h.is_empty() || h.ends_with('.')))
}

fn is_public(ip: IpAddr) -> bool {
    let v4 = match ip {
        IpAddr::V4(v) => Some(v),
        IpAddr::V6(v) => {
            let s = v.segments();
            // fc00::/7, then fe80::/10 and the old fec0::/10.
            if (s[0] & 0xfe00) == 0xfc00 || (s[0] & 0xff80) == 0xfe80 {
                return false;
            }
            // An IPv4 address in IPv6 clothes, 64:ff9b::/96 (NAT64) included.
            let nat64 = s[..6] == [0x64, 0xff9b, 0, 0, 0, 0];
            v.to_ipv4().or(nat64.then(|| Ipv4Addr::from((s[6] as u32) << 16 | s[7] as u32)))
        }
    };
    v4.is_none_or(|v| {
        let o = v.octets();
        !(v.is_loopback() || v.is_private() || v.is_link_local() || v.is_broadcast() || (o[0] == 100 && (64..128).contains(&o[1])) || o[0] == 0)
    })
}

/// Looks a name up once and connects to exactly the addresses it checked. The person's proxy may be on
/// this computer or the local network; as the page itself its address is refused in `check_behind_proxy`.
#[derive(Debug, Default)]
struct PublicOnly(DefaultResolver);

impl Resolver for PublicOnly {
    fn resolve(&self, uri: &Uri, config: &Config, timeout: NextTimeout) -> Result<ResolvedSocketAddrs, ureq::Error> {
        let addrs = self.0.resolve(uri, config, timeout)?;
        let proxy = config.proxy().is_some_and(|p| p.uri() == uri);
        if proxy || addrs.iter().all(|a| is_public(a.ip())) { Ok(addrs) } else { Err(ureq::Error::Io(std::io::Error::other(NOT_PUBLIC))) }
    }
}

/// An HTTP client that reaches public addresses only and does not follow redirects.
pub fn public_agent(timeout: Duration) -> ureq::Agent {
    let config = ureq::Agent::config_builder().timeout_global(Some(timeout)).http_status_as_error(false).max_redirects(0).build();
    ureq::Agent::with_parts(config, DefaultConnector::default(), PublicOnly::default())
}

/// A proxy resolves names itself, past `PublicOnly`: then the address is checked beforehand.
pub fn check_behind_proxy(agent: &ureq::Agent, url: &str) -> Result<(), String> {
    if agent.config().proxy().is_none() {
        return Ok(());
    }
    let (host, port) = host_port(url);
    let mut addrs = (host.as_str(), port).to_socket_addrs().map_err(|e| format!("fetch failed: {e}"))?;
    if addrs.all(|a| is_public(a.ip())) { Ok(()) } else { Err(format!("fetch failed: {NOT_PUBLIC}")) }
}
