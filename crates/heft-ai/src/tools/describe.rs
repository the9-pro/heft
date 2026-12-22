//! `describe`: a portrait of one folder.

use super::common::*;
use super::overview::{mix, mix_json};
use crate::kinds;
use heft_core::{NodeId, SortKey};
use serde_json::{Map, Value, json};
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

pub fn describe(inner: &crate::hub::Inner, a: &Value) -> Res {
    with_tree(inner, |t, _| {
        let id = need_node(t, path_arg(a, "path"))?;
        let now = now_secs();
        let mut m = match node_row(t, id, None, now) {
            Value::Object(m) => m,
            _ => Map::new(),
        };
        if !is_dir(t, id) {
            return Ok(Value::Object(m));
        }
        let i = t.get(id);
        m.insert("folders".into(), json!(i.dirs));
        if let Some(l) = look_of(t, id) {
            m.insert("verdict_default".into(), json!(kinds::verdict_str(l.verdict)));
            m.insert("removal_cost".into(), json!(l.cost));
        }
        let kids = t.sorted_children(id, SortKey::Allocated, true);
        let biggest: Vec<Value> = kids.iter().take(10).map(|&c| node_row(t, c, Some(i.allocated), now)).collect();
        m.insert("children_total".into(), json!(kids.len()));
        m.insert("biggest_children".into(), Value::Array(biggest));
        let mx = mix(t, id, now);
        let (cats, ages) = mix_json(&mx, i.allocated, 8);
        m.insert("by_type".into(), cats);
        m.insert("by_age".into(), ages);
        if mx.unreadable > 0 {
            m.insert("unreadable_folders".into(), json!(mx.unreadable));
        }
        // Largest files and recognised folders inside, in one pass.
        let mut heap: BinaryHeap<Reverse<(u64, NodeId)>> = BinaryHeap::new();
        let mut inside: HashMap<&'static str, (u64, u64)> = HashMap::new();
        walk(t, id, |n, d| {
            let ni = t.get(n);
            if is_dir(t, n) {
                if d > 0 && let Some(l) = look_of(t, n).filter(|l| !std::ptr::eq(*l, &kinds::USER_CACHE)) {
                    let e = inside.entry(l.label).or_default();
                    e.0 += ni.allocated;
                    e.1 += 1;
                    return false;
                }
                return true;
            }
            heap.push(Reverse((ni.allocated, n)));
            if heap.len() > 8 {
                heap.pop();
            }
            true
        });
        let mut files: Vec<(u64, NodeId)> = heap.into_iter().map(|Reverse(x)| x).collect();
        files.sort_by(|a, b| b.cmp(a));
        let mut inside: Vec<_> = inside.into_iter().collect();
        inside.sort_by(|a, b| b.1.0.cmp(&a.1.0).then_with(|| a.0.cmp(b.0)));
        let inside: Vec<Value> = inside.iter().take(8)
            .map(|(l, (b, c))| json!({ "looks_like": l, "count": c, "allocated": b, "allocated_text": human(*b), "share": share(*b, i.allocated) }))
            .collect();
        if !inside.is_empty() {
            m.insert("recognised_inside".into(), Value::Array(inside));
        }
        m.insert("largest_files".into(), Value::Array(files.iter().map(|&(_, f)| node_row(t, f, Some(i.allocated), now)).collect()));
        m.insert("hint".into(), json!("Unknown name? installed_apps(filter) or web_search the folder NAME. To act: flag(...)."));
        Ok(Value::Object(m))
    })
}
