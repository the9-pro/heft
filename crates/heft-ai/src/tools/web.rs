//! `web_search` (local RustXNG metasearch, falling back to Bing HTML results) and `web_read`.

use super::common::*;
use serde_json::{Value, json};
use std::time::Duration;

const UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0 Safari/537.36";

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(10))).http_status_as_error(false).build().into()
}

/// Refuse queries that would leak local paths or the machine's identity.
fn private_reason(q: &str) -> Option<String> {
    if q.contains(":\\") || q.contains(":/") && !q.contains("://") || q.contains('\\') || q.starts_with('/') || q.contains("/Users/") || q.contains("/home/") {
        return Some("The query looks like a local path. Search for the product or folder NAME only, e.g. \"what is Package Cache folder\".".into());
    }
    let common = ["user", "users", "admin", "administrator", "owner", "pc", "desktop", "home"];
    for var in ["USERNAME", "USER", "COMPUTERNAME", "HOSTNAME"] {
        if let Ok(v) = std::env::var(var) {
            let v = v.to_lowercase();
            if v.len() >= 3 && !common.contains(&v.as_str()) && q.to_lowercase().contains(&v) {
                return Some("The query contains this computer's user or machine name. Remove it and search for names of products or folders only.".into());
            }
        }
    }
    None
}


fn entities(s: &str) -> String {
    let s = s.replace("&quot;", "\"").replace("&lt;", "<").replace("&gt;", ">").replace("&nbsp;", " ");
    // Numeric entities: &#183; &#x27;
    let mut out = String::with_capacity(s.len());
    let mut rest = s.as_str();
    while let Some(i) = rest.find("&#") {
        out.push_str(&rest[..i]);
        let tail = &rest[i + 2..];
        let end = tail.find(';').filter(|&e| e <= 8);
        let ch = end.and_then(|e| {
            let n = &tail[..e];
            let v = match n.strip_prefix(['x', 'X']) { Some(h) => u32::from_str_radix(h, 16).ok(), None => n.parse().ok() };
            v.and_then(char::from_u32)
        });
        match (ch, end) {
            (Some(c), Some(e)) => {
                out.push(c);
                rest = &tail[e + 1..];
            }
            _ => {
                out.push_str("&#");
                rest = tail;
            }
        }
    }
    out.push_str(rest);
    out.replace("&amp;", "&")
}

/// Tags whose whole content is noise for the model.
const SKIP: [&str; 9] = ["script", "style", "noscript", "svg", "head", "nav", "header", "footer", "aside"];
const BREAK: [&str; 11] = ["p", "br", "div", "li", "h1", "h2", "h3", "h4", "tr", "section", "article"];

/// Drop tags (and noise elements with their content), collapse whitespace.
pub fn strip_html(html: &str) -> String {
    let lower = html.to_ascii_lowercase();
    // Prefer the main content when the page marks it.
    let start = ["<main", "<article"].iter().find_map(|t| lower.find(t)).unwrap_or(0);
    let mut out = String::with_capacity(html.len() / 4);
    let mut i = start;
    while i < html.len() {
        if html.as_bytes()[i] != b'<' {
            let next = html[i..].find('<').map(|x| i + x).unwrap_or(html.len());
            out.push_str(&html[i..next]);
            i = next;
            continue;
        }
        let rest = &lower[i..];
        let close = rest.find('>').map(|e| e + 1).unwrap_or(rest.len());
        let name: String = rest[1..close.max(1)].trim_start_matches('/').chars().take_while(|c| c.is_ascii_alphanumeric()).collect();
        let opening = !rest[1..].starts_with('/');
        let end = if opening && SKIP.contains(&name.as_str()) {
            rest.find(&format!("</{name}>")).map(|e| e + name.len() + 3).unwrap_or(close)
        } else {
            close
        };
        out.push(if BREAK.contains(&name.as_str()) { '\n' } else { ' ' });
        i += end;
    }
    let text = entities(&out);
    let mut res = String::new();
    for line in text.lines() {
        let l = line.split_whitespace().collect::<Vec<_>>().join(" ");
        if !l.is_empty() {
            res.push_str(&l);
            res.push('\n');
        }
    }
    res
}

fn between<'a>(s: &'a str, start: &str, end: &str) -> Option<(&'a str, usize)> {
    let a = s.find(start)? + start.len();
    let b = s[a..].find(end)? + a;
    Some((&s[a..b], b))
}

fn fetch_text(req: ureq::RequestBuilder<ureq::typestate::WithoutBody>) -> Result<String, String> {
    let mut resp = req.header("User-Agent", UA).header("Accept-Language", "en-US,en;q=0.8").call().map_err(|e| format!("search failed: {e}"))?;
    resp.body_mut().with_config().limit(3 << 20).lossy_utf8(true).read_to_string().map_err(|e| format!("search failed: {e}"))
}

/// Bing HTML results: `<li class="b_algo">` blocks; the real URL is base64 in `u=a1...`.
fn bing(q: &str) -> Result<Vec<Value>, String> {
    let html = fetch_text(agent().get("https://www.bing.com/search").query("q", q).query("setlang", "en").query("cc", "us"))?;
    let mut rows = Vec::new();
    for block in html.split("<li class=\"b_algo\"").skip(1) {
        let Some((h2, _)) = between(block, "<h2", "</h2>") else { continue };
        let Some((href, _)) = between(h2, "href=\"", "\"") else { continue };
        let href = entities(href);
        let url = match href.split(['?', '&']).find_map(|kv| kv.strip_prefix("u=a1")) {
            Some(b64) => base64::Engine::decode(&base64::engine::general_purpose::URL_SAFE_NO_PAD, b64.trim_end_matches('='))
                .ok().and_then(|b| String::from_utf8(b).ok()).unwrap_or(href.clone()),
            None => href.clone(),
        };
        let title = strip_html(h2.split_once('>').map(|x| x.1).unwrap_or(h2));
        let snippet = between(block, "<p", "</p>").map(|(x, _)| strip_html(x.split_once('>').map(|y| y.1).unwrap_or(x))).unwrap_or_default();
        rows.push(json!({ "title": title.trim(), "url": url, "snippet": snippet.trim().chars().take(300).collect::<String>() }));
        if rows.len() >= 8 {
            break;
        }
    }
    Ok(rows)
}


pub fn search(a: &Value) -> Res {
    let q = s(a, "query").ok_or("query is required")?;
    if let Some(r) = private_reason(q) {
        return Err(r);
    }
    // The local metasearch is far more reliable than scraping one engine; Bing is the fallback.
    let rows = match super::rustxng::search(q) {
        Some(rows) if !rows.is_empty() => rows,
        _ => bing(q)?,
    };
    if rows.is_empty() {
        return Err("No results (or the search engines refused). Try other words, names only, or continue without web search.".into());
    }
    let n = rows.len();
    Ok(Value::Object(envelope(n, rows, "If titles do not match the question, ignore the results. Otherwise read the best page with web_read(url) and cite it as source_url in flag.")))
}

/// A redirect target against the page it came from.
fn join_url(base: &str, to: &str) -> String {
    if to.starts_with("http://") || to.starts_with("https://") {
        return to.to_string();
    }
    let scheme_end = base.find("://").map_or(0, |i| i + 3);
    let host_end = base[scheme_end..].find('/').map_or(base.len(), |i| scheme_end + i);
    if let Some(rest) = to.strip_prefix("//") {
        return format!("{}{rest}", &base[..scheme_end]);
    }
    if to.starts_with('/') {
        return format!("{}{to}", &base[..host_end]);
    }
    let dir_end = base.rfind('/').filter(|i| *i >= host_end).map_or(base.len(), |i| i + 1);
    let prefix = if dir_end == base.len() && base.len() == host_end { format!("{base}/") } else { base[..dir_end].to_string() };
    format!("{prefix}{to}")
}

/// The URL's host resolves only to public addresses.
fn public_host(url: &str) -> Result<(), String> {
    use std::net::{IpAddr, ToSocketAddrs};
    let rest = url.split_once("://").map_or(url, |r| r.1);
    let authority = rest.split(['/', '?', '#']).next().unwrap_or("");
    let hostport = authority.rsplit_once('@').map_or(authority, |r| r.1);
    let (host, port) = match hostport.strip_prefix('[') {
        Some(v6) => {
            let (h, p) = v6.split_once(']').unwrap_or((v6, ""));
            (h.to_string(), p.trim_start_matches(':').parse().unwrap_or(80))
        }
        None => match hostport.rsplit_once(':') {
            Some((h, p)) if p.chars().all(|c| c.is_ascii_digit()) && !p.is_empty() => (h.to_string(), p.parse().unwrap_or(80)),
            _ => (hostport.to_string(), 80u16),
        },
    };
    let addrs: Vec<IpAddr> = (host.as_str(), port).to_socket_addrs().map_err(|e| format!("fetch failed: {e}"))?.map(|a| a.ip()).collect();
    let private = |ip: &IpAddr| match ip {
        IpAddr::V4(v) => {
            let o = v.octets();
            v.is_loopback() || v.is_private() || v.is_link_local() || v.is_unspecified() || v.is_broadcast() || (o[0] == 100 && (64..128).contains(&o[1])) || o[0] == 0
        }
        IpAddr::V6(v) => {
            let s = v.segments();
            v.is_loopback() || v.is_unspecified() || (s[0] & 0xfe00) == 0xfc00 || (s[0] & 0xffc0) == 0xfe80
                || v.to_ipv4_mapped().is_some_and(|m| m.is_loopback() || m.is_private() || m.is_link_local() || m.is_unspecified())
        }
    };
    if addrs.is_empty() || addrs.iter().any(private) {
        return Err("Only public web pages: this address is on this computer or the local network.".into());
    }
    Ok(())
}

pub fn read(a: &Value) -> Res {
    let url = s(a, "url").ok_or("url is required")?;
    if !(url.starts_with("http://") || url.starts_with("https://")) {
        return Err("Only http(s) URLs.".into());
    }
    // Redirects followed by hand: every hop must be a public address (no loopback, LAN or link-local:
    // a page or a file name must not steer the model into the computer's own services).
    let no_redirects: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(Duration::from_secs(10))).http_status_as_error(false).max_redirects(0).build().into();
    let mut url = url.to_string();
    let mut hops = 0;
    let mut resp = loop {
        public_host(&url)?;
        let r = no_redirects.get(&url).header("User-Agent", UA).call().map_err(|e| format!("fetch failed: {e}"))?;
        let to = r.headers().get("location").and_then(|v| v.to_str().ok()).map(str::to_string);
        match to.filter(|_| r.status().is_redirection()) {
            Some(to) if hops < 5 => {
                hops += 1;
                url = join_url(&url, &to);
            }
            Some(_) => return Err("fetch failed: too many redirects".into()),
            None => break r,
        }
    };
    let url = url.as_str();
    let status = resp.status().as_u16();
    let ctype = resp.headers().get("content-type").and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    if !(ctype.is_empty() || ctype.contains("text") || ctype.contains("html") || ctype.contains("json") || ctype.contains("xml")) {
        return Err(format!("Not a text page ({ctype})."));
    }
    let body = resp.body_mut().with_config().limit(4 << 20).lossy_utf8(true).read_to_string().map_err(|e| format!("fetch failed: {e}"))?;
    let title = between(&body, "<title>", "</title>").map(|x| entities(x.0.trim())).unwrap_or_default();
    let text = if ctype.contains("html") || body.trim_start().starts_with('<') { strip_html(&body) } else { body };
    let total = text.chars().count();
    let cut: String = text.chars().take(4000).collect();
    Ok(json!({ "url": url, "status": status, "title": title, "text": cut, "total_chars": total, "truncated": total > 4000,
        "hint": "Only the start of the page. Cite the url in flag(source_url)." }))
}
