//! `top`: the biggest folders (down to a depth) or files (anywhere) under a path.

use super::common::*;
use heft_core::NodeId;
use serde_json::{Value, json};
use std::cmp::Reverse;
use std::collections::BinaryHeap;

pub fn top(inner: &crate::hub::Inner, a: &Value) -> Res {
    with_tree(inner, |t, finished| {
        let start = need_node(t, path_arg(a, "path"))?;
        if !is_dir(t, start) {
            return Ok(node_row(t, start, None, now_secs()));
        }
        let (offset, lim) = page(a, 20, 40);
        let files = s(a, "kind") == Some("file");
        let depth = n(a, "depth").map_or(3, |d| d.clamp(1.0, 10.0) as u32);
        let now = now_secs();
        let whole = t.get(start).allocated;
        let mut hits: Vec<NodeId> = Vec::new();
        let mut total = 0usize;
        if files {
            // Only the page needs ordering: a heap of offset + limit over every file.
            let keep = offset + lim;
            let mut heap: BinaryHeap<Reverse<(u64, NodeId)>> = BinaryHeap::new();
            walk(t, start, |id, _| {
                if !is_dir(t, id) {
                    total += 1;
                    heap.push(Reverse((t.get(id).allocated, id)));
                    if heap.len() > keep {
                        heap.pop();
                    }
                }
                true
            });
            let mut v: Vec<(u64, NodeId)> = heap.into_iter().map(|Reverse(x)| x).collect();
            // The heap's own order, ties included: every page is a new call.
            v.sort_by(|a, b| b.cmp(a));
            hits = v.into_iter().map(|x| x.1).collect();
        } else {
            walk(t, start, |id, d| {
                if d > 0 && is_dir(t, id) {
                    hits.push(id);
                }
                d < depth
            });
            hits.sort_by_key(|&id| Reverse(t.get(id).allocated));
            total = hits.len();
        }
        let rows: Vec<Value> = hits.iter().skip(offset).take(lim).map(|&id| {
            let mut r = node_row(t, id, Some(whole), now);
            if !files {
                r["depth"] = json!(depth_of(t, id, start));
            }
            r
        }).collect();
        let end = offset + rows.len();
        let hint = if files {
            "Biggest files anywhere under path. Next page: offset=next_offset."
        } else {
            "Folders at every depth up to depth, nested ones included (a parent counts its children). describe(path) explains one."
        };
        let mut env = envelope(total, rows, hint);
        env.insert("truncated".into(), json!(end < total));
        env.insert("offset".into(), json!(offset));
        if end < total {
            env.insert("next_offset".into(), json!(end));
        }
        size_pair(&mut env, "path_allocated", whole);
        if !finished && !t.is_complete(start) {
            env.insert("note".into(), json!("scan not finished; sizes will grow"));
        }
        Ok(Value::Object(env))
    })
}

fn depth_of(t: &heft_core::Tree, mut id: NodeId, start: NodeId) -> u32 {
    let mut d = 0;
    while id != start {
        match t.get(id).parent {
            Some(p) => id = p,
            None => break,
        }
        d += 1;
    }
    d
}
