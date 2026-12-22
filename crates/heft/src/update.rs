//! The update contract of docs/UPDATES.md: where the manifest is, what it
//! holds, and every check before a byte of it is installed. Everything here
//! blocks (network, disk): call it from a background task.
//!
//! The only requests are the manifest, its signature and the asset itself,
//! with the User-Agent `Heft/<version>` and nothing else about the machine.

use minisign_verify::{PublicKey, Signature};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

const RELEASES: &str = "https://github.com/the9-pro/heft/releases/";
pub const RELEASES_PAGE: &str = "https://github.com/the9-pro/heft/releases/latest";
const KEY_FILE: &str = include_str!("../../../tools/update-key.pub");
/// The manifest schema this client knows; a larger one is only offered as a link.
pub const SCHEMA: u32 = 1;

#[derive(Deserialize, Clone, Debug)]
pub struct Manifest {
    pub schema: u32,
    pub version: String,
    #[serde(default)]
    pub pub_date: String,
    #[serde(default)]
    pub release_url: String,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub platforms: HashMap<String, Asset>,
}

#[derive(Deserialize, Clone, Debug)]
pub struct Asset {
    pub url: String,
    pub name: String,
    pub format: String,
    pub size: u64,
    pub sha256: String,
    pub signature: String,
}

impl Manifest {
    /// The asset this build can install itself, if the release has one.
    pub fn asset(&self) -> Option<&Asset> {
        let a = self.platforms.get(&platform_key())?;
        let format = if cfg!(windows) { "exe" } else { "app-zip" };
        (self.schema == SCHEMA && a.format == format).then_some(a)
    }

    /// The release page, only ever on the project's GitHub.
    pub fn page(&self) -> &str {
        if self.release_url.starts_with(RELEASES) { &self.release_url } else { RELEASES_PAGE }
    }
}

/// `windows-x86_64`, `macos-aarch64`, `macos-x86_64`.
pub fn platform_key() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}

/// Where updates come from and the key they must be signed with.
struct Source {
    /// The manifest and its signature are `<latest>latest.json[.minisig]`.
    latest: String,
    /// Every asset URL must start with this.
    assets: String,
    key: String,
}

fn source() -> Source {
    // A debug build can be pointed at a test server on this machine, with its
    // own key. Release builds have no such code: the address and the key are
    // the constants below, whatever the environment says.
    #[cfg(debug_assertions)]
    if let Ok(base) = std::env::var("HEFT_UPDATE_URL") {
        if base.starts_with("http://127.0.0.1:") {
            let base = if base.ends_with('/') { base } else { format!("{base}/") };
            let key = std::env::var("HEFT_UPDATE_PUBKEY").unwrap_or_else(|_| key_line(KEY_FILE).to_string());
            return Source { latest: base.clone(), assets: base, key };
        }
    }
    Source { latest: format!("{RELEASES}latest/download/"), assets: format!("{RELEASES}download/"), key: key_line(KEY_FILE).to_string() }
}

/// The base64 line of a minisign public key file.
fn key_line(file: &str) -> &str {
    file.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with("untrusted comment:")).unwrap_or("")
}

fn agent(src: &Source, total: Option<Duration>) -> ureq::Agent {
    use ureq::tls::{RootCerts, TlsConfig};
    // A proxy from the environment wins over the system's; a test server on this machine needs none.
    let proxy = ureq::Proxy::try_from_env();
    let system = || crate::proxy::system().and_then(|p| ureq::Proxy::new(&p).ok());
    let proxy = if src.latest.starts_with(RELEASES) { proxy.or_else(system) } else { proxy };
    ureq::Agent::config_builder()
        .user_agent(format!("Heft/{}", crate::version::VERSION))
        .timeout_global(total)
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        // A connection that went silent (sleep, VPN) ends the download; a slow one goes on.
        .timeout_per_read(Some(Duration::from_secs(30)))
        .proxy(proxy)
        // What the system trusts, as browsers do; what is downloaded is checked by its signature anyway.
        .tls_config(TlsConfig::builder().root_certs(RootCerts::PlatformVerifier).build())
        .http_status_as_error(false)
        .build()
        .into()
}

/// The signature of `bytes` made by `key`; returns its trusted comment.
pub fn verify(key: &str, bytes: &[u8], sig: &str) -> Result<String, String> {
    let pk = PublicKey::from_base64(key).map_err(|e| crate::i18n::tf("upd-err-key", &[("error", crate::i18n::Arg::Str(&e.to_string()))]))?;
    let sig = Signature::decode(sig).map_err(|e| crate::i18n::tf("upd-err-signature", &[("error", crate::i18n::Arg::Str(&e.to_string()))]))?;
    pk.verify(bytes, &sig, false).map_err(|e| crate::i18n::tf("upd-err-verify", &[("error", crate::i18n::Arg::Str(&e.to_string()))]))?;
    Ok(sig.trusted_comment().to_string())
}

/// True when `remote` is a later version than `current` by semver precedence.
/// Anything unparsable is never newer.
pub fn is_newer(remote: &str, current: &str) -> bool {
    match (semver::Version::parse(remote), semver::Version::parse(current)) {
        (Ok(r), Ok(c)) => r > c,
        _ => false,
    }
}

fn get(agent: &ureq::Agent, url: &str, limit: u64) -> Result<Option<Vec<u8>>, String> {
    let mut resp = agent.get(url).call().map_err(|e| e.to_string())?;
    match resp.status().as_u16() {
        200 => resp.body_mut().with_config().limit(limit).read_to_vec().map(Some).map_err(|e| e.to_string()),
        404 => Ok(None),
        s => Err(format!("HTTP {s}")),
    }
}

/// The latest release when it is newer than this build and correctly signed;
/// `Ok(None)` when there is nothing newer or no release yet.
pub fn check() -> Result<Option<Manifest>, String> {
    let src = source();
    let agent = agent(&src, Some(Duration::from_secs(30)));
    let Some(json) = get(&agent, &format!("{}latest.json", src.latest), 1 << 20)? else { return Ok(None) };
    let Some(sig) = get(&agent, &format!("{}latest.json.minisig", src.latest), 1 << 12)? else { return Ok(None) };
    let sig = String::from_utf8(sig).map_err(|_| crate::i18n::t("upd-err-signature-text").to_string())?;
    let comment = verify(&src.key, &json, &sig)?;
    let m: Manifest = serde_json::from_slice(&json).map_err(|e| crate::i18n::tf("upd-err-manifest", &[("error", crate::i18n::Arg::Str(&e.to_string()))]))?;
    if comment != format!("file:latest.json version:{}", m.version) {
        return Err(crate::i18n::t("upd-err-manifest-other").into());
    }
    Ok(is_newer(&m.version, crate::version::SEMVER).then_some(m))
}

/// Download `a` of release `version` to `dest`, counting bytes in `done`.
/// The file stays only if its size, SHA-256 and signature (with the trusted
/// comment naming this file and version) all match; else it is deleted.
pub fn download(a: &Asset, version: &str, dest: &Path, done: &AtomicU64) -> Result<(), String> {
    let r = download_inner(a, version, dest, done);
    if r.is_err() {
        let _ = std::fs::remove_file(dest);
    }
    r
}

fn download_inner(a: &Asset, version: &str, dest: &Path, done: &AtomicU64) -> Result<(), String> {
    let src = source();
    if !a.url.starts_with(&src.assets) {
        return Err(crate::i18n::tf("upd-err-address", &[("url", crate::i18n::Arg::Str(&a.url))]));
    }
    let pk = PublicKey::from_base64(&src.key).map_err(|e| crate::i18n::tf("upd-err-key", &[("error", crate::i18n::Arg::Str(&e.to_string()))]))?;
    let sig = Signature::decode(&a.signature).map_err(|e| crate::i18n::tf("upd-err-signature", &[("error", crate::i18n::Arg::Str(&e.to_string()))]))?;
    if sig.trusted_comment() != format!("file:{} version:{version}", a.name) {
        return Err(crate::i18n::t("upd-err-file-other").into());
    }
    let mut stream = pk.verify_stream(&sig).map_err(|e| crate::i18n::tf("upd-err-signature", &[("error", crate::i18n::Arg::Str(&e.to_string()))]))?;
    let mut resp = agent(&src, None).get(&a.url).call().map_err(|e| e.to_string())?;
    if resp.status().as_u16() != 200 {
        return Err(format!("HTTP {}", resp.status().as_u16()));
    }
    let mut body = resp.body_mut().with_config().limit(a.size + 1).reader();
    let mut out = std::fs::File::create(dest).map_err(|e| format!("{}: {e}", dest.display()))?;
    let mut sha = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    let mut total = 0u64;
    loop {
        let n = body.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        total += n as u64;
        if total > a.size {
            return Err(crate::i18n::t("upd-err-too-large").into());
        }
        sha.update(&buf[..n]);
        stream.update(&buf[..n]);
        out.write_all(&buf[..n]).map_err(|e| e.to_string())?;
        done.store(total, Ordering::Relaxed);
    }
    out.sync_all().map_err(|e| e.to_string())?;
    drop(out);
    if total != a.size {
        return Err(crate::i18n::tf("upd-err-size", &[("got", total.into()), ("want", a.size.into())]));
    }
    let hex: String = sha.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if !hex.eq_ignore_ascii_case(a.sha256.trim()) {
        return Err(crate::i18n::t("upd-err-checksum").into());
    }
    stream.finalize().map_err(|e| crate::i18n::tf("upd-err-verify", &[("error", crate::i18n::Arg::Str(&e.to_string()))]))
}

#[cfg(test)]
mod tests {
    use super::*;

    // A throwaway test key (its secret is gone) and its signature over b"heft update test\n".
    const KEY: &str = "RWQHoetQpkmLx4sfXTSJk0RS2Q+BvvGEhmpYqfp0UxKlUoqlVYllVQIw";
    const SIG: &str = include_str!("update_test.minisig");

    #[test]
    fn signature() {
        let data = b"heft update test\n";
        assert_eq!(verify(KEY, data, SIG).unwrap(), "file:test.bin version:9.9.9");
        assert!(verify(KEY, b"heft update test!", SIG).is_err(), "changed bytes");
        let mut bad = SIG.to_string();
        let tc = bad.find("version:9.9.9").unwrap();
        bad.replace_range(tc..tc + 13, "version:9.9.8");
        assert!(verify(KEY, data, &bad).is_err(), "changed trusted comment");
        assert!(PublicKey::from_base64(key_line(KEY_FILE)).is_ok(), "the built-in release key");
        assert!(verify(key_line(KEY_FILE), data, SIG).is_err(), "another key");
    }

    #[test]
    fn versions() {
        assert!(is_newer("0.2.0", "0.1.0"));
        assert!(is_newer("0.10.0", "0.9.9"));
        assert!(is_newer("0.1.0", "0.1.0-dev"));
        assert!(is_newer("1.0.0", "1.0.0-beta.2"));
        assert!(!is_newer("0.1.0", "0.1.0"));
        assert!(!is_newer("0.0.9", "0.1.0"));
        assert!(!is_newer("0.1.0-beta.1", "0.1.0"));
        assert!(!is_newer("v0.2.0", "0.1.0"));
        assert!(!is_newer("", "0.1.0"));
    }
}
