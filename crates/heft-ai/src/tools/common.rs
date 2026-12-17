//! Helpers shared by the tools: argument parsing, path lookup in the tree,
//! sizes as bytes + text, folder classification of a node.

use crate::kinds::{self, Look};
use heft_core::fmt::{Unit, format_size};
use heft_core::{NodeId, NodeKind, Tree};
use serde_json::{Map, Value, json};
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

pub type Res = Result<Value, String>;

pub fn s<'a>(a: &'a Value, k: &str) -> Option<&'a str> {
    a.get(k).and_then(|v| v.as_str()).map(str::trim).filter(|v| !v.is_empty())
}

pub fn n(a: &Value, k: &str) -> Option<f64> {
    match a.get(k)? {
        Value::Number(x) => x.as_f64(),
        Value::String(x) => x.trim().parse().ok(),
        _ => None,
    }
}

pub fn limit(a: &Value, default: usize, max: usize) -> usize {
    n(a, "limit").map(|x| x.max(1.0) as usize).unwrap_or(default).min(max)
}

pub fn human(bytes: u64) -> String {
    format_size(bytes, Unit::Auto)
}

/// Both forms of a size, as the tool rule says.
pub fn size_pair(m: &mut Map<String, Value>, key: &str, bytes: u64) {
    m.insert(key.to_string(), json!(bytes));
    m.insert(format!("{key}_text"), json!(human(bytes)));
}

pub fn now_secs() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs() as i64).unwrap_or(0)
}

/// Days since `mtime`, `None` when unknown.
pub fn days_ago(mtime: i64, now: i64) -> Option<i64> {
    (mtime > 0).then(|| ((now - mtime) / 86400).max(0))
}

pub fn share(part: u64, whole: u64) -> String {
    if whole == 0 { "0%".into() } else { format!("{:.1}%", part as f64 * 100.0 / whole as f64) }
}

fn names_eq(a: &str, b: &str) -> bool {
    if cfg!(any(windows, target_os = "macos")) { a.eq_ignore_ascii_case(b) || a.to_lowercase() == b.to_lowercase() } else { a == b }
}

/// Find a node by an absolute path (or a path relative to the root). Accepts
/// either slash style and a trailing separator.
pub fn resolve(tree: &Tree, path: &str) -> Option<NodeId> {
    let root = tree.root_path().to_string_lossy().replace('\\', "/");
    let root = root.trim_end_matches('/');
    let p = path.trim().replace('\\', "/");
    let p = p.trim_end_matches('/');
    let under_root = p.len() >= root.len()
        && p.is_char_boundary(root.len())
        && names_eq(&p[..root.len()], root)
        && (p.len() == root.len() || p.as_bytes()[root.len()] == b'/');
    let rest = if under_root {
        &p[root.len()..]
    } else if !p.starts_with('/') && !p.contains(':') {
        p
    } else {
        return None;
    };
    let mut cur = tree.root();
    for part in rest.split('/').filter(|x| !x.is_empty() && *x != ".") {
        cur = tree.children_iter(cur).find(|&c| names_eq(tree.get(c).name, part))?;
    }
    Some(cur)
}

/// Allocated bytes of a set of paths, nested ones counted once.
/// Biggest first: the order the person reads the list in.
pub fn sort_by_size(tree: &Tree, paths: &mut [PathBuf]) {
    paths.sort_by_cached_key(|p| std::cmp::Reverse(resolve(tree, &p.to_string_lossy()).map_or(0, |id| tree.get(id).allocated)));
}

pub fn sum_allocated(tree: &Tree, paths: &[PathBuf]) -> u64 {
    let mut ids: Vec<NodeId> = paths.iter().filter_map(|p| resolve(tree, &p.to_string_lossy())).collect();
    ids.sort();
    ids.dedup();
    let set: std::collections::HashSet<NodeId> = ids.iter().copied().collect();
    ids.iter()
        .filter(|&&id| {
            let mut p = tree.get(id).parent;
            while let Some(x) = p {
                if set.contains(&x) {
                    return false;
                }
                p = tree.get(x).parent;
            }
            true
        })
        .map(|&id| tree.get(id).allocated)
        .sum()
}

pub fn path_str(tree: &Tree, id: NodeId) -> String {
    tree.path(id).to_string_lossy().into_owned()
}


pub fn is_dir(tree: &Tree, id: NodeId) -> bool {
    tree.get(id).kind == NodeKind::Dir
}

/// What a directory looks like, from the rule table.
pub fn look_of(tree: &Tree, id: NodeId) -> Option<&'static Look> {
    let info = tree.get(id);
    if info.kind != NodeKind::Dir {
        return None;
    }
    let parent = info.parent.map(|p| tree.get(p));
    let pname = parent.map(|p| p.name).unwrap_or("");
    let gname = parent.and_then(|p| p.parent).map(|g| tree.get(g).name).unwrap_or("");
    let probe = |child: &str| tree.children_iter(id).any(|c| tree.get(c).name.eq_ignore_ascii_case(child));
    kinds::classify_dir(info.name, pname, gname, &probe)
}

/// "looks like" text for a node: folder kind, special file or file category.
pub fn looks_like(tree: &Tree, id: NodeId) -> String {
    let info = tree.get(id);
    if info.kind == NodeKind::Dir {
        return look_of(tree, id).map(|l| l.label.to_string()).unwrap_or_default();
    }
    if let Some((label, _, _)) = kinds::special_file(info.name) {
        return label.to_string();
    }
    kinds::category(&kinds::ext_of(info.name)).to_string()
}

/// Depth-first walk of the subtree under `start` (start included). `f`
/// returns false to skip the children of a node.
pub fn walk(tree: &Tree, start: NodeId, mut f: impl FnMut(NodeId, u32) -> bool) {
    let mut stack = vec![(start, 0u32)];
    while let Some((id, d)) = stack.pop() {
        if f(id, d) && tree.get(id).kind == NodeKind::Dir {
            stack.extend(tree.children_iter(id).map(|c| (c, d + 1)));
        }
    }
}

/// Standard envelope of a listing.
pub fn envelope(total: usize, rows: Vec<Value>, hint: &str) -> Map<String, Value> {
    let mut m = Map::new();
    m.insert("total".into(), json!(total));
    m.insert("shown".into(), json!(rows.len()));
    m.insert("truncated".into(), json!(rows.len() < total));
    m.insert("hint".into(), json!(hint));
    m.insert("rows".into(), Value::Array(rows));
    m
}

/// `offset` and `limit` of a paged listing.
pub fn page(a: &Value, default: usize, max: usize) -> (usize, usize) {
    (n(a, "offset").map_or(0, |x| x.max(0.0) as usize), limit(a, default, max))
}

/// One page of `items` as rows, in the standard envelope plus `offset` and `next_offset` while more remain.
pub fn paged<T>(items: &[T], (offset, lim): (usize, usize), row: impl Fn(&T) -> Value, hint: &str) -> Map<String, Value> {
    let rows: Vec<Value> = items.iter().skip(offset).take(lim).map(row).collect();
    let end = offset + rows.len();
    let mut m = envelope(items.len(), rows, hint);
    m.insert("truncated".into(), json!(end < items.len()));
    m.insert("offset".into(), json!(offset));
    if end < items.len() {
        m.insert("next_offset".into(), json!(end));
    }
    m
}

/// Row for one node: path, kind, sizes, files, modified, looks like.
pub fn node_row(tree: &Tree, id: NodeId, parent_alloc: Option<u64>, now: i64) -> Value {
    let i = tree.get(id);
    let mut m = Map::new();
    m.insert("path".into(), json!(path_str(tree, id)));
    m.insert("kind".into(), json!(if i.kind == NodeKind::Dir { "dir" } else { "file" }));
    size_pair(&mut m, "size", i.size);
    size_pair(&mut m, "allocated", i.allocated);
    if i.kind == NodeKind::Dir {
        m.insert("files".into(), json!(i.files));
    }
    if let Some(p) = parent_alloc {
        m.insert("share".into(), json!(share(i.allocated, p)));
    }
    if let Some(d) = days_ago(i.mtime, now) {
        m.insert("modified_days_ago".into(), json!(d));
    }
    let l = looks_like(tree, id);
    if !l.is_empty() && l != "other" {
        m.insert("looks_like".into(), json!(l));
    }
    if i.flags.error {
        m.insert("unreadable".into(), json!(true));
    }
    Value::Object(m)
}

/// Lock the current tree or explain why there is none.
pub fn with_tree<R>(inner: &crate::hub::Inner, f: impl FnOnce(&Tree, bool) -> Result<R, String>) -> Result<R, String> {
    let (tree, finished) = inner.tree().ok_or("No scan yet: ask the person to scan a folder or a drive first.")?;
    let t = tree.read();
    f(&t, finished)
}

pub fn need_node(tree: &Tree, path: Option<&str>) -> Result<NodeId, String> {
    match path {
        None => Ok(tree.root()),
        Some(p) => resolve(tree, p).ok_or_else(|| {
            format!("Path not found in the scan: {p}. Use a full path under {} as shown by overview or list.", tree.root_path().display())
        }),
    }
}

