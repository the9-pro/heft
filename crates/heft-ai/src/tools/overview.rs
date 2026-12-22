//! `overview` and `list`.

use super::common::*;
use crate::kinds;
use heft_core::{NodeId, NodeKind, SortKey, Tree};
use serde_json::{Map, Value, json};
use std::collections::HashMap;

/// Per-category and per-age totals of the files under `start`.
pub struct Mix {
    pub cats: Vec<(&'static str, u64, u64)>,
    pub ages: [(u64, u64); 5],
    pub unreadable: u64,
}

pub const AGE_NAMES: [&str; 5] = ["this_month", "this_year", "1_3_years", "older", "unknown"];

pub fn mix(tree: &Tree, start: NodeId, now: i64) -> Mix {
    let mut cats: HashMap<&'static str, (u64, u64)> = HashMap::new();
    let mut ages = [(0u64, 0u64); 5];
    let mut unreadable = 0;
    walk(tree, start, |id, _| {
        let i = tree.get(id);
        match i.kind {
            NodeKind::Dir => {
                if i.flags.error {
                    unreadable += 1;
                }
            }
            _ => {
                let c = cats.entry(kinds::category(&kinds::ext_of(i.name))).or_default();
                c.0 += i.allocated;
                c.1 += 1;
                let b = match days_ago(i.mtime, now) {
                    None => 4,
                    Some(d) if d <= 31 => 0,
                    Some(d) if d <= 365 => 1,
                    Some(d) if d <= 3 * 365 => 2,
                    Some(_) => 3,
                };
                ages[b].0 += i.allocated;
                ages[b].1 += 1;
            }
        }
        true
    });
    let mut cats: Vec<_> = cats.into_iter().map(|(k, (b, f))| (k, b, f)).collect();
    cats.sort_by(|a, b| b.1.cmp(&a.1));
    Mix { cats, ages, unreadable }
}

pub fn mix_json(m: &Mix, whole: u64, max_cats: usize) -> (Value, Value) {
    let cats: Vec<Value> = m.cats.iter().take(max_cats).map(|(c, b, f)| json!({ "category": c, "allocated": b, "allocated_text": human(*b), "files": f, "share": share(*b, whole) })).collect();
    let ages: Vec<Value> = AGE_NAMES.iter().zip(m.ages.iter()).filter(|(_, (_, f))| *f > 0)
        .map(|(n, (b, f))| json!({ "age": n, "allocated": b, "allocated_text": human(*b), "files": f, "share": share(*b, whole) })).collect();
    (Value::Array(cats), Value::Array(ages))
}

/// Totals, biggest folders two levels down, file types and ages of the scan root or of `path` under it.
pub fn overview(inner: &crate::hub::Inner, a: &Value) -> Res {
    with_tree(inner, |t, finished| {
        let root = need_node(t, path_arg(a, "path"))?;
        if !is_dir(t, root) {
            return Ok(node_row(t, root, None, now_secs()));
        }
        // One folder can be listed to the end while the scan of the disk still runs. The whole is not
        // done with its listing: sizes of linked files still move.
        let finished = finished || root != t.root() && t.is_complete(root);
        let ri = t.get(root);
        let now = now_secs();
        let mut m = Map::new();
        m.insert("root".into(), json!(t.root_path().to_string_lossy()));
        if root != t.root() {
            m.insert("path".into(), json!(path_str(t, root)));
        }
        m.insert("scan_finished".into(), json!(finished));
        // Without this a new conversation flags the same things again under other titles.
        let flags: Vec<Value> = inner.state.read().suggestions.iter().filter(|x| !x.dismissed).take(25).map(|x| json!({ "title": x.title, "allocated_text": human(x.bytes) })).collect();
        if root == t.root() && !flags.is_empty() {
            m.insert("already_flagged".into(), json!(flags));
            m.insert("already_flagged_hint".into(), json!("Your flags from earlier. To update one, flag with exactly its title; unflag the ones that no longer apply."));
        }
        if let Some((total, free)) = heft_core::platform::disk_space(t.root_path()) {
            size_pair(&mut m, "volume_total", total);
            size_pair(&mut m, "volume_free", free);
        }
        size_pair(&mut m, "scanned_size", ri.size);
        size_pair(&mut m, "scanned_allocated", ri.allocated);
        m.insert("files".into(), json!(ri.files));
        m.insert("folders".into(), json!(ri.dirs));
        let mut top: Vec<(NodeId, u32)> = Vec::new();
        for c in t.children_iter(root) {
            if t.get(c).kind == NodeKind::Dir {
                top.push((c, 1));
                top.extend(t.children_iter(c).filter(|&g| t.get(g).kind == NodeKind::Dir).map(|g| (g, 2)));
            }
        }
        top.sort_by(|a, b| t.get(b.0).allocated.cmp(&t.get(a.0).allocated));
        let rows: Vec<Value> = top.iter().take(12).map(|&(id, d)| {
            let mut r = node_row(t, id, Some(ri.allocated), now);
            r["depth"] = json!(d);
            r
        }).collect();
        m.insert("top_folders".into(), Value::Array(rows));
        let mx = mix(t, root, now);
        let (cats, ages) = mix_json(&mx, ri.allocated, 10);
        m.insert("by_type".into(), cats);
        m.insert("by_age".into(), ages);
        m.insert("unreadable_folders".into(), json!(mx.unreadable));
        m.insert("hint".into(), json!(if finished { "Next: detect({}) for ready groups, describe(path) for big unknown folders." } else { "Scan still running: numbers will grow." }));
        Ok(Value::Object(m))
    })
}

pub fn list(inner: &crate::hub::Inner, a: &Value) -> Res {
    with_tree(inner, |t, _| {
        let id = need_node(t, path_arg(a, "path"))?;
        if !is_dir(t, id) {
            return Ok(node_row(t, id, None, now_secs()));
        }
        let key = match s(a, "sort").unwrap_or("allocated") {
            "size" => SortKey::Size,
            "files" => SortKey::Files,
            "modified" => SortKey::Modified,
            "name" => SortKey::Name,
            _ => SortKey::Allocated,
        };
        let mut kids = t.sorted_children(id, key, key != SortKey::Name);
        match s(a, "kind") {
            Some("dir") => kids.retain(|&c| is_dir(t, c)),
            Some("file") => kids.retain(|&c| !is_dir(t, c)),
            _ => {}
        }
        let pa = t.get(id).allocated;
        let now = now_secs();
        let mut env = paged(&kids, page(a, 30, 40), |&c| node_row(t, c, Some(pa), now), "Use describe(path) on a big child, or kind=file / sort=modified to narrow.");
        env.insert("folder".into(), node_row(t, id, None, now));
        Ok(Value::Object(env))
    })
}
