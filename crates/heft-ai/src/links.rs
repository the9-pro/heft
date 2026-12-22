//! Links the model wrote. It reads folder names and web pages, so a link may be somebody else's idea:
//! only web pages are opened, never files, network shares or other programs' addresses.

/// The host of an http(s) address; None for anything else, or when the address hides where it leads.
pub fn web_host(url: &str) -> Option<&str> {
    if url.contains(|c: char| c.is_control() || c.is_whitespace() || matches!(c, '\\' | '"')) {
        return None;
    }
    let (scheme, rest) = url.split_once("://")?;
    if !scheme.eq_ignore_ascii_case("https") && !scheme.eq_ignore_ascii_case("http") {
        return None;
    }
    let authority = rest.split(['/', '?', '#']).next()?;
    // "https://bank.example@evil.example/" leads to evil.example.
    let host = authority.rsplit('@').next()?;
    let host = match host.strip_prefix('[') {
        Some(v6) => v6.split(']').next()?,
        None => host.split(':').next()?,
    };
    (!host.is_empty()).then_some(host)
}
