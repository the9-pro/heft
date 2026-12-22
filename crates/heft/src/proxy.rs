//! The proxy set in the system settings (Windows: Internet options, macOS: Network),
//! for the update check. A setup script (PAC) is not run.

/// `http://host:port` for https addresses, when the system has one.
pub fn system() -> Option<String> {
    let p = read()?;
    Some(if p.contains("://") { p } else { format!("http://{p}") })
}

#[cfg(windows)]
fn read() -> Option<String> {
    use windows_sys::Win32::Foundation::GlobalFree;
    use windows_sys::Win32::Networking::WinHttp::{WINHTTP_CURRENT_USER_IE_PROXY_CONFIG, WinHttpGetIEProxyConfigForCurrentUser};
    let mut c = WINHTTP_CURRENT_USER_IE_PROXY_CONFIG::default();
    if unsafe { WinHttpGetIEProxyConfigForCurrentUser(&mut c) } == 0 {
        return None;
    }
    let proxy = (!c.lpszProxy.is_null()).then(|| unsafe {
        let len = (0..).take_while(|i| *c.lpszProxy.add(*i) != 0).count();
        String::from_utf16_lossy(std::slice::from_raw_parts(c.lpszProxy, len))
    });
    for s in [c.lpszAutoConfigUrl, c.lpszProxy, c.lpszProxyBypass] {
        if !s.is_null() {
            unsafe { GlobalFree(s.cast()) };
        }
    }
    // "host:port" for everything, or "http=host:port;https=host:port;socks=host:port".
    let proxy = proxy?;
    let mut parts = proxy.split([';', ' ']).map(str::trim).filter(|p| !p.is_empty());
    parts.find_map(|p| match p.split_once('=') {
        Some((scheme, address)) => scheme.eq_ignore_ascii_case("https").then(|| address.to_string()),
        None => Some(p.to_string()),
    })
}

#[cfg(target_os = "macos")]
fn read() -> Option<String> {
    let out = std::process::Command::new("/usr/sbin/scutil").arg("--proxy").output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout);
    // Lines like "  HTTPSPort : 8080".
    let get = |key: &str| text.lines().filter_map(|l| l.split_once(" : ")).find(|(k, _)| k.trim() == key).map(|(_, v)| v.trim());
    if get("HTTPSEnable") != Some("1") {
        return None;
    }
    Some(format!("{}:{}", get("HTTPSProxy")?, get("HTTPSPort").unwrap_or("443")))
}

#[cfg(not(any(windows, target_os = "macos")))]
fn read() -> Option<String> {
    None
}
