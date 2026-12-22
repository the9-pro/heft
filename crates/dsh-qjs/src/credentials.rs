//! The engine's credentials document (`version: 1`, `refs:` with one `  NAME: value` line per key).
use std::collections::BTreeMap;

/// `refs:` entries of the credentials YAML.
pub fn refs(yaml: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let mut inside = false;
    for line in yaml.lines() {
        if !line.starts_with(' ') {
            inside = line.trim_end() == "refs:";
            continue;
        }
        if inside && let Some((k, v)) = line.trim().split_once(':') {
            let v = v.trim().trim_matches(|c| c == '"' || c == '\'');
            if !v.is_empty() {
                out.push((k.trim().to_string(), v.to_string()));
            }
        }
    }
    out
}

/// The lines under `refs:` by name, and all the others. None when the document is not laid out that plainly.
fn split(yaml: &str) -> Option<(BTreeMap<&str, &str>, Vec<&str>)> {
    let (mut refs, mut rest, mut inside) = (BTreeMap::new(), Vec::new(), false);
    for line in yaml.lines() {
        if !line.starts_with(' ') {
            inside = line.starts_with("refs:");
            if inside && !matches!(line.trim_end(), "refs:" | "refs: {}") { return None }
            if !inside { rest.push(line) }
        } else if inside {
            let (name, value) = line.strip_prefix("  ")?.split_once(':')?;
            if name.starts_with([' ', '#', '-']) || value.trim().is_empty() || value.trim_start().starts_with(['|', '>']) { return None }
            refs.insert(name, line);
        } else {
            rest.push(line);
        }
    }
    Some((refs, rest))
}

/// `ours` with the changes another process made on `disk` since `seen`, the last version `ours` was made from:
/// two processes each hold the whole document in memory. None when there is nothing to add.
pub fn merge(seen: &str, ours: &str, disk: &str) -> Option<String> {
    if disk == seen || disk == ours { return None }
    let ((seen, _), (ours, mut out), (disk, _)) = (split(seen)?, split(ours)?, split(disk)?);
    let mut refs = ours.clone();
    for name in seen.keys().chain(disk.keys()) {
        // Changed there and not here.
        if disk.get(name) != seen.get(name) && ours.get(name) == seen.get(name) {
            match disk.get(name) { Some(line) => { refs.insert(name, line); } None => { refs.remove(name); } }
        }
    }
    if refs == ours { return None }
    if out.is_empty() { out.push("version: 1") }
    out.push(if refs.is_empty() { "refs: {}" } else { "refs:" });
    out.extend(refs.values());
    Some(out.join("\n") + "\n")
}
