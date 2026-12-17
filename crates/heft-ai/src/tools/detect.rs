//! `detect`: rule-based groups of things worth flagging, computed over the
//! whole tree in one pass. The model picks from here and explains.

use super::common::*;
use crate::Verdict::{self, *};
use crate::kinds;
use heft_core::{NodeId, Tree};
use serde_json::{Value, json};
use std::collections::HashMap;
use std::path::PathBuf;

pub const KINDS: [&str; 17] = [
    "build", "deps", "pkg_cache", "app_cache", "temp", "logs", "dumps", "old_downloads", "big_old", "duplicates",
    "recycle", "system_files", "models", "vm", "games", "old_system", "backups",
];

/// Title, default verdict and consequence of each group, title and consequence in the UI language
/// (the model reuses them in its flags; the catalog keys are detect-<kind>-title / -consequence).
pub fn meta(kind: &str) -> (&'static str, Verdict, &'static str) {
    use heft_i18n::{t, t_os};
    match kind {
        "build" => (t("detect-build-title"), Safe, t("detect-build-consequence")),
        "deps" => (t("detect-deps-title"), ProbablySafe, t("detect-deps-consequence")),
        "pkg_cache" => (t("detect-pkg-cache-title"), Safe, t("detect-pkg-cache-consequence")),
        "app_cache" => (t("detect-app-cache-title"), ProbablySafe, t("detect-app-cache-consequence")),
        "temp" => (t("detect-temp-title"), Safe, t("detect-temp-consequence")),
        "logs" => (t("detect-logs-title"), ProbablySafe, t("detect-logs-consequence")),
        "dumps" => (t("detect-dumps-title"), Safe, t("detect-dumps-consequence")),
        "old_downloads" => (t("detect-old-downloads-title"), ProbablySafe, t("detect-old-downloads-consequence")),
        "big_old" => (t("detect-big-old-title"), Review, t("detect-big-old-consequence")),
        "duplicates" => (t("detect-duplicates-title"), Review, t("detect-duplicates-consequence")),
        "recycle" => (t_os("detect-recycle-title", "detect-recycle-title-mac"), Safe, t("detect-recycle-consequence")),
        "system_files" => (t("detect-system-files-title"), Keep, t("detect-system-files-consequence")),
        "models" => (t("detect-models-title"), Review, t("detect-models-consequence")),
        "vm" => (t("detect-vm-title"), Review, t("detect-vm-consequence")),
        "games" => (t("detect-games-title"), Review, t("detect-games-consequence")),
        "old_system" => (t("detect-old-system-title"), ProbablySafe, t("detect-old-system-consequence")),
        "backups" => (t("detect-backups-title"), Review, t("detect-backups-consequence")),
        _ => (t("detect-other-title"), Review, ""),
    }
}

const MB: u64 = 1 << 20;

/// Items of every group under `start`, in tree order.
pub fn run(t: &Tree, start: NodeId, now: i64) -> HashMap<&'static str, Vec<NodeId>> {
    let mut g: HashMap<&'static str, Vec<NodeId>> = HashMap::new();
    let mut dup: HashMap<(String, u64), Vec<NodeId>> = HashMap::new();
    let mut stack = vec![(start, false)];
    while let Some((id, in_dl)) = stack.pop() {
        let i = t.get(id);
        if is_dir(t, id) {
            let mut dl = in_dl;
            if id != start && let Some(l) = look_of(t, id) {
                if !l.group.is_empty() {
                    // Crumbs only make the list long.
                    if i.allocated >= MB {
                        g.entry(group_name(l.group)).or_default().push(id);
                    }
                    continue;
                }
                match l.label {
                    "Downloads folder" => dl = true,
                    "browser profile" => {}
                    _ => continue, // .git, WinSxS, Installer: never flag inside them
                }
            }
            stack.extend(t.children_iter(id).map(|c| (c, dl)));
            continue;
        }
        if let Some((_, v, _)) = kinds::special_file(i.name) {
            g.entry(if v == Keep { "system_files" } else { "dumps" }).or_default().push(id);
            continue;
        }
        let ext = kinds::ext_of(i.name);
        let cat = kinds::category(&ext);
        let age = days_ago(i.mtime, now).unwrap_or(0);
        let kind = match cat {
            "log" if i.allocated >= MB => Some("logs"),
            "dump" => Some("dumps"),
            "installer" | "disk_image" | "archive" if in_dl && age > 30 => Some("old_downloads"),
            "model" if i.allocated >= 500 * MB || ext != "bin" && i.allocated >= 100 * MB => Some("models"),
            _ => None,
        };
        if let Some(k) = kind {
            g.entry(k).or_default().push(id);
        } else if i.allocated >= 500 * MB && age > 365 {
            g.entry("big_old").or_default().push(id);
        }
        if i.allocated >= 50 * MB {
            dup.entry((i.name.to_lowercase(), i.size)).or_default().push(id);
        }
    }
    let mut dups: Vec<NodeId> = dup.into_values().filter(|v| v.len() > 1).flatten().collect();
    dups.sort();
    if !dups.is_empty() {
        g.insert("duplicates", dups);
    }
    g
}

fn group_name(g: &'static str) -> &'static str {
    KINDS.iter().copied().find(|k| *k == g).unwrap_or("app_cache")
}

pub fn group_paths(t: &Tree, kind: &str) -> Vec<PathBuf> {
    run(t, t.root(), now_secs()).remove(kind).unwrap_or_default().into_iter().map(|id| t.path(id)).collect()
}

/// What a set of flagged paths consists of, biggest first: "Rust build output (target) 21.0 GB".
pub fn breakdown(t: &Tree, paths: &[PathBuf]) -> Vec<String> {
    let mut by: HashMap<String, u64> = HashMap::new();
    for id in paths.iter().filter_map(|p| resolve(t, &p.to_string_lossy())) {
        let l = looks_like(t, id);
        *by.entry(if l.is_empty() { "other".into() } else { l }).or_default() += t.get(id).allocated;
    }
    let mut v: Vec<(String, u64)> = by.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    v.into_iter().take(6).map(|(l, b)| format!("{l} {}", human(b))).collect()
}

/// Bytes a duplicates group would free: all copies but one per (name, size).
fn dup_reclaim(t: &Tree, ids: &[NodeId]) -> u64 {
    let mut seen = std::collections::HashSet::new();
    ids.iter().filter(|&&id| !seen.insert((t.get(id).name.to_lowercase(), t.get(id).size))).map(|&id| t.get(id).allocated).sum()
}

pub fn detect_tool(inner: &crate::hub::Inner, a: &Value) -> Res {
    with_tree(inner, |t, finished| {
        let now = now_secs();
        let only = s(a, "kind");
        if let Some(k) = only && !KINDS.contains(&k) {
            return Err(format!("Unknown kind {k}. Kinds: {}", KINDS.join(", ")));
        }
        let start = need_node(t, s(a, "path"))?;
        let groups = run(t, start, now);
        let mut out: Vec<(u64, Value)> = Vec::new();
        for (kind, mut ids) in groups {
            if only.is_some_and(|k| k != kind) {
                continue;
            }
            ids.sort_by_key(|&id| std::cmp::Reverse(t.get(id).allocated));
            let total: u64 = ids.iter().map(|&id| t.get(id).allocated).sum();
            if only.is_none() && total < 50 * MB && kind != "system_files" {
                continue;
            }
            let (title, verdict, consequence) = meta(kind);
            let n_ex = if only.is_some() { 25 } else { 3 };
            let ex: Vec<Value> = ids.iter().take(n_ex).map(|&id| {
                let mut r = json!({ "path": path_str(t, id), "allocated_text": human(t.get(id).allocated) });
                let l = looks_like(t, id);
                if only.is_some() && !l.is_empty() {
                    r["looks_like"] = json!(l);
                }
                r
            }).collect();
            let mut v = json!({
                "kind": kind, "title": title, "verdict": kinds::verdict_str(verdict), "consequence": consequence,
                "allocated": total, "allocated_text": human(total), "count": ids.len(), "examples": ex,
            });
            if kind == "duplicates" {
                let r = dup_reclaim(t, &ids);
                v["reclaimable"] = json!(r);
                v["reclaimable_text"] = json!(human(r));
            }
            out.push((total, v));
        }
        out.sort_by(|a, b| b.0.cmp(&a.0));
        let total = out.len();
        let mut env = envelope(total, out.into_iter().map(|x| x.1).collect(), if only.is_some() {
            "Flag the whole group with flag(detect=<kind>), or pass chosen paths."
        } else {
            "detect(kind) shows more examples. Flag with flag(..., detect=<kind>). Big groups first. Titles and consequences are already in the interface language: reuse them."
        });
        if !finished {
            env.insert("note".into(), json!("scan not finished; groups may grow"));
        }
        Ok(Value::Object(env))
    })
}
