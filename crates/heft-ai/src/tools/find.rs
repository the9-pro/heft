//! `find`: filtered search over the tree, as rows or groups.

use super::common::*;
use crate::kinds;
use heft_core::{NodeId, Tree};
use serde_json::{Value, json};
use std::collections::HashMap;

/// "500MB", "2 GB", "1.5g", "1000" (bytes).
pub fn parse_size(v: &Value) -> Option<u64> {
    if let Some(x) = v.as_f64() {
        return Some(x as u64);
    }
    let t = v.as_str()?.trim().to_ascii_lowercase().replace(' ', "");
    let split = t.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(t.len());
    let num: f64 = t[..split].parse().ok()?;
    let mul = match t[split..].trim_end_matches('b').trim_end_matches('i') {
        "" => 1.0,
        "k" => 1024.0,
        "m" => 1024.0 * 1024.0,
        "g" => 1024.0 * 1024.0 * 1024.0,
        "t" => 1024f64.powi(4),
        _ => return None,
    };
    Some((num * mul) as u64)
}

/// `*` any run, `?` one byte, the rest ASCII case-insensitive. Iterative with
/// backtracking to the last `*`: linear-ish time and no recursion, whatever
/// pattern the model sends.
pub fn glob_match(pat: &[u8], s: &[u8]) -> bool {
    let (mut p, mut i) = (0, 0);
    let mut star: Option<(usize, usize)> = None;
    while i < s.len() {
        match pat.get(p) {
            Some(b'*') => {
                star = Some((p, i));
                p += 1;
            }
            Some(&c) if c == b'?' || c.eq_ignore_ascii_case(&s[i]) => {
                p += 1;
                i += 1;
            }
            _ => match star {
                Some((sp, si)) => {
                    p = sp + 1;
                    i = si + 1;
                    star = Some((sp, si + 1));
                }
                None => return false,
            },
        }
    }
    pat[p.min(pat.len())..].iter().all(|&c| c == b'*')
}

struct Filter {
    name: Option<String>,
    glob: bool,
    ext: Option<String>,
    category: Option<String>,
    min_size: u64,
    older: Option<i64>,
    newer: Option<i64>,
    dirs: bool,
}

impl Filter {
    fn matches(&self, t: &Tree, id: NodeId, now: i64) -> bool {
        let i = t.get(id);
        if is_dir(t, id) != self.dirs || i.allocated < self.min_size && i.size < self.min_size {
            return false;
        }
        if let Some(n) = &self.name {
            let ok = if self.glob { glob_match(n.as_bytes(), i.name.as_bytes()) } else { i.name.to_lowercase().contains(n) };
            if !ok {
                return false;
            }
        }
        let ext = kinds::ext_of(i.name);
        if self.ext.as_ref().is_some_and(|e| *e != ext) || self.category.as_ref().is_some_and(|c| c != kinds::category(&ext)) {
            return false;
        }
        let age = days_ago(i.mtime, now);
        if self.older.is_some_and(|o| age.is_none_or(|d| d < o)) || self.newer.is_some_and(|nw| age.is_none_or(|d| d > nw)) {
            return false;
        }
        true
    }
}

pub fn find(inner: &crate::hub::Inner, a: &Value) -> Res {
    with_tree(inner, |t, _| {
        let start = need_node(t, s(a, "under"))?;
        let name = s(a, "name").map(|x| x.to_lowercase());
        let f = Filter {
            glob: name.as_ref().is_some_and(|x| x.contains('*') || x.contains('?')),
            name,
            ext: s(a, "ext").map(|x| x.trim_start_matches('.').to_ascii_lowercase()),
            category: s(a, "category").map(str::to_string),
            min_size: a.get("min_size").and_then(parse_size).unwrap_or(0),
            older: n(a, "older_than_days").map(|x| x as i64),
            newer: n(a, "newer_than_days").map(|x| x as i64),
            dirs: s(a, "kind") == Some("dir"),
        };
        if f.dirs && (f.ext.is_some() || f.category.is_some()) {
            return Err("ext and category apply to files; drop kind=dir".into());
        }
        let now = now_secs();
        let mut hits: Vec<NodeId> = Vec::new();
        walk(t, start, |id, d| {
            if d > 0 && f.matches(t, id, now) {
                hits.push(id);
                // A matching folder is counted whole; do not list its insides too.
                return !f.dirs;
            }
            true
        });
        let pg = page(a, 30, 40);
        let sort = s(a, "sort").unwrap_or("allocated");
        let group = s(a, "group_by").unwrap_or("none");
        if group != "none" {
            let mut groups: HashMap<String, (u64, u64)> = HashMap::new();
            for &id in &hits {
                let i = t.get(id);
                let key = match group {
                    "ext" => kinds::ext_of(i.name),
                    "category" => kinds::category(&kinds::ext_of(i.name)).to_string(),
                    "top_folder" => {
                        let mut cur = id;
                        while let Some(p) = t.get(cur).parent.filter(|&p| p != start) {
                            cur = p;
                        }
                        path_str(t, cur)
                    }
                    _ => i.parent.map(|p| path_str(t, p)).unwrap_or_default(),
                };
                let g = groups.entry(key).or_default();
                g.0 += i.allocated;
                g.1 += 1;
            }
            let mut gs: Vec<_> = groups.into_iter().collect();
            match sort {
                "count" => gs.sort_by(|a, b| b.1.1.cmp(&a.1.1)),
                "name" => gs.sort_by(|a, b| a.0.cmp(&b.0)),
                _ => gs.sort_by(|a, b| b.1.0.cmp(&a.1.0)),
            }
            let total_bytes: u64 = gs.iter().map(|g| g.1.0).sum();
            let mut env = paged(&gs, pg, |(k, (b, c))| json!({ group: k, "count": c, "allocated": b, "allocated_text": human(*b) }),
                "Groups. Use find with under=<folder> or list(path) to see items of one group.");
            env.insert("matches".into(), json!(hits.len()));
            size_pair(&mut env, "matches_allocated", total_bytes);
            return Ok(Value::Object(env));
        }
        let total_bytes: u64 = hits.iter().map(|&id| t.get(id).allocated).sum();
        match sort {
            "size" => hits.sort_by_key(|&id| std::cmp::Reverse(t.get(id).size)),
            "modified" => hits.sort_by_key(|&id| t.get(id).mtime),
            "name" => hits.sort_by(|&x, &y| heft_core::cmp_names(t.get(x).name, t.get(y).name)),
            _ => hits.sort_by_key(|&id| std::cmp::Reverse(t.get(id).allocated)),
        }
        let mut env = paged(&hits, pg, |&id| node_row(t, id, None, now), "Too many? add min_size, under, ext, or group_by=folder.");
        size_pair(&mut env, "matches_allocated", total_bytes);
        Ok(Value::Object(env))
    })
}
