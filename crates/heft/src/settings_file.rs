//! Writing settings.txt (`key=value` lines, `recent=` repeated, newest first).
//! Several Heft windows share the file, each with its own copy in memory, so
//! a save changes only what this window changed and keeps the rest,
//! keys of a newer version included.

use std::io::ErrorKind;
use std::path::Path;
use std::sync::Mutex;

const RECENT: &str = "recent";
const MAX_RECENT: usize = 6;

/// The settings as this process loaded or last wrote them.
static BASE: Mutex<String> = Mutex::new(String::new());

pub fn loaded(text: String) {
    *BASE.lock().unwrap_or_else(|e| e.into_inner()) = text;
}

/// A write cut off by a crash of an older version can have split a letter: the rest still counts.
pub fn read(path: &Path) -> std::io::Result<String> {
    std::fs::read(path).map(|b| String::from_utf8_lossy(&b).into_owned())
}

/// Put what differs between `mine` and the last save into the file.
pub fn write(path: &Path, mine: String) {
    let mut base = BASE.lock().unwrap_or_else(|e| e.into_inner());
    let text = match read(path) {
        Ok(disk) => merge(&base, &mine, &disk),
        Err(e) if e.kind() == ErrorKind::NotFound => mine.clone(),
        // Locked or unreadable for now: leave it, the next save has these changes too.
        Err(_) => return,
    };
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    // Aside, then renamed over: a crash or a window reading it now never meets half a file.
    let tmp = path.with_extension(format!("{}.tmp", std::process::id()));
    let done = std::fs::write(&tmp, text).and_then(|()| {
        std::fs::rename(&tmp, path).or_else(|_| {
            // An antivirus may hold the file for a moment.
            std::thread::sleep(std::time::Duration::from_millis(200));
            std::fs::rename(&tmp, path)
        })
    });
    match done {
        Ok(()) => *base = mine,
        Err(_) => _ = std::fs::remove_file(&tmp),
    }
}

fn merge(base: &str, mine: &str, disk: &str) -> String {
    let single = |text: &str| -> Vec<(String, String)> {
        let pairs = text.lines().filter_map(|l| l.split_once('=')).filter(|(k, _)| *k != RECENT);
        pairs.map(|(k, v)| (k.to_string(), v.to_string())).collect()
    };
    let recent = |text: &str| -> Vec<String> {
        text.lines().filter_map(|l| l.split_once('=')).filter(|(k, _)| *k == RECENT).map(|(_, v)| v.to_string()).collect()
    };
    let base_values = single(base);
    let mut out = single(disk);
    for (k, v) in single(mine) {
        if base_values.iter().any(|(bk, bv)| *bk == k && *bv == v) {
            continue;
        }
        match out.iter_mut().find(|(ok, _)| *ok == k) {
            Some(o) => o.1 = v,
            None => out.push((k, v)),
        }
    }
    // Folders opened in this window since the last save go first.
    let before = recent(base);
    let mut list: Vec<String> = recent(mine).into_iter().take_while(|r| before.first() != Some(r)).collect();
    for r in recent(disk) {
        if !list.contains(&r) {
            list.push(r);
        }
    }
    list.truncate(MAX_RECENT);
    let mut text = String::new();
    for (k, v) in out.iter().map(|(k, v)| (k.as_str(), v)).chain(list.iter().map(|r| (RECENT, r))) {
        text.push_str(&format!("{k}={v}\n"));
    }
    text
}
