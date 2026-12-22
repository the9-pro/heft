//! Helpers shared by the tools: argument parsing, path lookup in the tree,
//! sizes as bytes + text, folder classification of a node.

use crate::kinds::{self, Look};
use heft_core::fmt::{Unit, format_size};
use heft_core::{NodeId, NodeKind, Tree, child_named, same_name};
use serde_json::{Map, Value, json};
use std::borrow::Cow;
use std::collections::HashSet;
use std::time::{SystemTime, UNIX_EPOCH};

pub type Res = Result<Value, String>;

pub fn s<'a>(a: &'a Value, k: &str) -> Option<&'a str> {
    a.get(k).and_then(|v| v.as_str()).map(str::trim).filter(|v| !v.is_empty())
}

/// A path argument as it came: a name may begin or end with a space.
pub fn path_arg<'a>(a: &'a Value, k: &str) -> Option<&'a str> {
    a.get(k).and_then(|v| v.as_str()).filter(|v| !v.trim().is_empty())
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

fn slashes(p: &str) -> Cow<'_, str> {
    if cfg!(windows) { p.replace('\\', "/").into() } else { p.into() }
}

fn walk_down(tree: &Tree, rest: &str) -> Option<NodeId> {
    rest.split('/').filter(|x| !x.is_empty() && *x != ".").try_fold(tree.root(), |cur, part| child_named(tree, cur, part))
}

/// Find a node by its absolute path, in either slash style on Windows, with or without a trailing separator.
/// The text is taken as it is first, then without the spaces around it.
pub fn resolve_abs(tree: &Tree, path: &str) -> Option<NodeId> {
    if path.trim().is_empty() {
        return None;
    }
    let root = tree.root_path().to_string_lossy();
    let root = slashes(&root);
    let root = root.trim_end_matches('/');
    let at = |path: &str| {
        let p = slashes(path);
        let p = p.trim_end_matches('/');
        let under = p.is_char_boundary(root.len()) && same_name(&p[..root.len()], root) && (p.len() == root.len() || p.as_bytes()[root.len()] == b'/');
        if under { walk_down(tree, &p[root.len()..]) } else { None }
    };
    at(path).or_else(|| Some(path.trim()).filter(|t| *t != path).and_then(at))
}

/// `resolve_abs`, or a path relative to the root.
pub fn resolve(tree: &Tree, path: &str) -> Option<NodeId> {
    resolve_abs(tree, path).or_else(|| {
        let p = slashes(path);
        if p.trim_start().starts_with('/') || p.contains(':') {
            return None;
        }
        walk_down(tree, &p).or_else(|| walk_down(tree, p.trim()))
    })
}

/// Allocated bytes of a set of nodes, nested ones counted once.
pub fn sum_nodes(tree: &Tree, set: &HashSet<NodeId>) -> u64 {
    set.iter().filter(|&&id| !above(tree, id).skip(1).any(|p| set.contains(&p))).map(|&id| tree.get(id).allocated).sum()
}

/// The node and the folders above it up to the scan root.
pub fn above(tree: &Tree, id: NodeId) -> impl Iterator<Item = NodeId> + '_ {
    std::iter::successors(Some(id), |&x| tree.get(x).parent)
}

pub fn path_str(tree: &Tree, id: NodeId) -> String {
    tree.path(id).to_string_lossy().into_owned()
}


pub fn is_dir(tree: &Tree, id: NodeId) -> bool {
    tree.get(id).kind == NodeKind::Dir
}

/// Names of the node and of every folder above it, nearest first, past the scan root up to the disk's top.
pub fn names_up(tree: &Tree, id: NodeId) -> impl Iterator<Item = Cow<'_, str>> {
    let inside = above(tree, id).filter(|&x| tree.get(x).parent.is_some()).map(|x| Cow::Borrowed(tree.get(x).name));
    inside.chain(tree.root_path().ancestors().map_while(|p| p.file_name()).map(|n| n.to_string_lossy()))
}

/// What a directory looks like, from the rule table.
pub fn look_of(tree: &Tree, id: NodeId) -> Option<&'static Look> {
    if tree.get(id).kind != NodeKind::Dir {
        return None;
    }
    let mut names = names_up(tree, id);
    let [name, up @ ..]: [Cow<str>; 5] = std::array::from_fn(|_| names.next().unwrap_or_default());
    let probe = |child: &str| tree.children_iter(id).any(|c| tree.get(c).name.eq_ignore_ascii_case(child));
    kinds::classify_dir(&name, up.each_ref().map(|x| &**x), &probe)
}

/// The nearest recognised folder at or above the node, past the scan root too.
pub fn nearest_look(tree: &Tree, id: NodeId) -> Option<&'static Look> {
    above(tree, id).find_map(|x| look_of(tree, x)).or_else(|| {
        let names: Vec<Cow<str>> = names_up(tree, tree.root()).collect();
        let at = |i: usize| names.get(i).map_or("", |n| &**n);
        (1..names.len()).find_map(|i| kinds::classify_dir(at(i), [at(i + 1), at(i + 2), at(i + 3), at(i + 4)], &|_| false))
    })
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
    if i.flags.shared {
        m.insert("hard_links_elsewhere".into(), json!(true));
    }
    if i.flags.boundary {
        // A junction or a mounted disk: what is behind it is not counted here.
        m.insert("link".into(), json!(true));
    }
    Value::Object(m)
}

/// Lock the current tree or explain why there is none.
pub fn with_tree<R>(inner: &crate::hub::Inner, f: impl FnOnce(&Tree, bool) -> Result<R, String>) -> Result<R, String> {
    let (tree, finished) = inner.tree().ok_or("No scan yet: ask the person to scan a folder or a drive first.")?;
    let t = tree.read();
    f(&t, finished)
}

pub const NOT_IN_SCAN: &str = "Path not found in the scan";

pub fn need_node(tree: &Tree, path: Option<&str>) -> Result<NodeId, String> {
    match path {
        None => Ok(tree.root()),
        Some(p) => resolve(tree, p).ok_or_else(|| {
            format!("{NOT_IN_SCAN}: {p}. Use a full path under {} as shown by overview or list.", tree.root_path().display())
        }),
    }
}

