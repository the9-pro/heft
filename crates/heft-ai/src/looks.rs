//! Treemap pictures `look` made: numbered by time, kept in memory for this run and on disk so restored
//! conversations show them again. A tool result names its picture as `look-<n>`.

use crate::prefs;
use parking_lot::Mutex;
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

static LOOKS: Mutex<Vec<(u64, Arc<Vec<u8>>)>> = Mutex::new(Vec::new());

/// Keep the picture; returns its number (`look-<n>`).
pub fn store(png: Vec<u8>) -> u64 {
    static N: AtomicU64 = AtomicU64::new(0);
    let base = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0);
    let n = base * 10 + N.fetch_add(1, Ordering::Relaxed) % 10;
    let dir = prefs::looks_dir();
    let _ = std::fs::create_dir_all(&dir);
    let _ = std::fs::write(dir.join(format!("look-{n}.png")), &png);
    let mut looks = LOOKS.lock();
    looks.push((n, Arc::new(png)));
    let excess = looks.len().saturating_sub(12);
    looks.drain(..excess);
    n
}

/// The picture a tool result names, if any.
pub fn image(result: &str) -> Option<Arc<Vec<u8>>> {
    let at = result.find("look-")? + 5;
    let n: u64 = result[at..].chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().ok()?;
    if let Some((_, png)) = LOOKS.lock().iter().find(|(i, _)| *i == n) {
        return Some(png.clone());
    }
    std::fs::read(prefs::looks_dir().join(format!("look-{n}.png"))).ok().map(Arc::new)
}
