//! VFS overlays: a ustar tar.gz built in memory from (path, contents) pairs, for [`crate::Config::overlays`]
//! (an app's presets, skills, AGENTS.md). Plain ustar without PAX headers: the engine reads nothing else.

use flate2::Compression;
use flate2::write::GzEncoder;
use std::io::Write;

fn octal(field: &mut [u8], v: u64) {
    let s = format!("{:0width$o}\0", v, width = field.len() - 1);
    field.copy_from_slice(s.as_bytes());
}

fn header(name: &str, size: u64, mtime: u64) -> [u8; 512] {
    let mut h = [0u8; 512];
    h[..name.len()].copy_from_slice(name.as_bytes());
    octal(&mut h[100..108], 0o644);
    octal(&mut h[108..116], 0);
    octal(&mut h[116..124], 0);
    octal(&mut h[124..136], size);
    octal(&mut h[136..148], mtime);
    h[156] = b'0';
    h[257..263].copy_from_slice(b"ustar\0");
    h[263..265].copy_from_slice(b"00");
    h[148..156].fill(b' ');
    let sum: u32 = h.iter().map(|&b| b as u32).sum();
    let ck = format!("{sum:06o}\0 ");
    h[148..156].copy_from_slice(ck.as_bytes());
    h
}

/// The files as one overlay. Paths are VFS paths under `home/` or `workspace/`, shorter than 100 bytes.
pub fn overlay<'a>(files: impl IntoIterator<Item = (&'a str, &'a str)>) -> Vec<u8> {
    let mtime = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
    let mut tar = Vec::new();
    for (name, body) in files {
        debug_assert!(name.len() < 100);
        tar.extend_from_slice(&header(name, body.len() as u64, mtime));
        tar.extend_from_slice(body.as_bytes());
        tar.resize(tar.len().div_ceil(512) * 512, 0);
    }
    tar.resize(tar.len() + 1024, 0);
    let mut gz = GzEncoder::new(Vec::new(), Compression::default());
    gz.write_all(&tar).expect("in-memory gzip");
    gz.finish().expect("in-memory gzip")
}
