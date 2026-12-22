//! `detect`: rule-based groups of things worth flagging, computed over the
//! whole tree in one pass. The model picks from here and explains.

use super::common::*;
use crate::Verdict::{self, *};
use crate::kinds::{self, Look};
use heft_core::{NodeId, Tree};
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};

pub const KINDS: [&str; 19] = [
    "build", "deps", "pkg_cache", "app_cache", "temp", "logs", "dumps", "old_downloads", "old_archives", "big_old", "duplicates",
    "recycle", "system_files", "models", "vm", "games", "win_update", "old_system", "backups",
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
        "old_archives" => (t("detect-old-archives-title"), Review, t("detect-old-archives-consequence")),
        "duplicates" => (t("detect-extra-copies-title"), Review, t("detect-extra-copies-consequence")),
        "recycle" => (t_os("detect-recycle-title", "detect-recycle-title-mac"), Safe, t("detect-recycle-consequence")),
        "system_files" => (t("detect-system-files-title"), Keep, t("detect-system-files-consequence")),
        "models" => (t("detect-models-title"), Review, t("detect-models-consequence")),
        "vm" => (t("detect-vm-title"), Review, t("detect-vm-consequence")),
        "games" => (t("detect-games-title"), Review, t("detect-games-consequence")),
        "win_update" => (t("detect-win-update-title"), ProbablySafe, t("detect-win-update-consequence")),
        "old_system" => (t("detect-old-system-title"), ProbablySafe, t("detect-old-system-consequence")),
        "backups" => (t("detect-backups-title"), Review, t("detect-backups-consequence")),
        _ => (t("detect-other-title"), Review, ""),
    }
}

const MB: u64 = 1 << 20;

/// Items of every group under a folder, in tree order.
#[derive(Default)]
pub struct Groups {
    pub items: HashMap<&'static str, Vec<NodeId>>,
    /// For each item of "duplicates", the copy that stays: that one is in no group a person clears by age.
    pub kept: HashMap<NodeId, NodeId>,
}

fn is(l: &Look, which: &'static Look) -> bool {
    std::ptr::eq(l, which)
}

/// A folder nothing is flagged in: .git, WinSxS, Installer...
fn closed(l: &Look) -> bool {
    l.group.is_empty() && !is(l, &kinds::DOWNLOADS) && !is(l, &kinds::BROWSER_PROFILE) && !is(l, &kinds::USER_CACHE)
}

/// Folders programs and the system fill: the same file in two of them is needed in both.
fn owned_by_programs(name: &str) -> bool {
    let is = |names: &[&str]| names.iter().any(|n| name.eq_ignore_ascii_case(n));
    name.starts_with('.')
        || is(&["windows", "program files", "program files (x86)", "programdata", "appdata"])
        || cfg!(target_os = "macos") && (is(&["library", "system", "applications"]) || name.to_ascii_lowercase().ends_with(".app"))
}

pub fn run(t: &Tree, start: NodeId, now: i64) -> Groups {
    let mut out = Groups::default();
    let g = &mut out.items;
    if nearest_look(t, start).is_some_and(closed) {
        return out;
    }
    let mut dup: HashMap<(String, u64), Vec<NodeId>> = HashMap::new();
    // Downloads folders and folders of programs are known from above the start too.
    let in_downloads = above(t, start).filter_map(|x| look_of(t, x)).any(|l| is(l, &kinds::DOWNLOADS))
        || nearest_look(t, t.root()).is_some_and(|l| is(l, &kinds::DOWNLOADS));
    let in_programs = names_up(t, start).any(|n| owned_by_programs(&n));
    let mut stack = vec![(start, in_downloads, in_programs)];
    while let Some((id, mut dl, mut owned)) = stack.pop() {
        let i = t.get(id);
        if is_dir(t, id) {
            if let Some(l) = look_of(t, id) {
                if is(l, &kinds::TEMP) {
                    // The folder itself must stay, and a program may still need what is newer than a day.
                    let old = |c: &NodeId| t.get(*c).allocated >= MB && days_ago(t.get(*c).mtime, now).is_some_and(|d| d >= 1);
                    g.entry("temp").or_default().extend(t.children_iter(id).filter(old));
                    continue;
                }
                if is(l, &kinds::USER_CACHE) {
                    for c in t.children_iter(id) {
                        if look_of(t, c).is_some() {
                            stack.push((c, dl, true));
                        } else if t.get(c).allocated >= MB {
                            g.entry("app_cache").or_default().push(c);
                        }
                    }
                    continue;
                }
                if id != start {
                    if !l.group.is_empty() {
                        // Crumbs only make the list long.
                        if i.allocated >= MB {
                            g.entry(group_name(l.group)).or_default().push(id);
                        }
                        continue;
                    }
                    if closed(l) {
                        continue;
                    }
                }
                dl |= is(l, &kinds::DOWNLOADS);
            }
            owned |= id != start && owned_by_programs(i.name);
            stack.extend(t.children_iter(id).map(|c| (c, dl, owned)));
            continue;
        }
        if let Some((_, v, _)) = kinds::special_file(i.name) {
            g.entry(if v == Keep { "system_files" } else { "dumps" }).or_default().push(id);
            continue;
        }
        let ext = kinds::ext_of(i.name);
        let cat = kinds::category(&ext);
        let age = days_ago(i.mtime, now).unwrap_or(0);
        let old_download = dl && age > 30;
        let kind = match cat {
            "log" if i.allocated >= MB => Some("logs"),
            "dump" => Some("dumps"),
            "installer" if old_download => Some("old_downloads"),
            "disk_image" if old_download && matches!(ext.as_str(), "iso" | "img" | "dmg") => Some("old_downloads"),
            // Backups, photos, work: nothing says these can be downloaded again.
            "disk_image" | "archive" if old_download => Some("old_archives"),
            "model" if i.allocated >= 500 * MB || ext != "bin" && i.allocated >= 100 * MB => Some("models"),
            _ => None,
        };
        if let Some(k) = kind {
            g.entry(k).or_default().push(id);
        } else if i.allocated >= 500 * MB && age > 365 {
            g.entry("big_old").or_default().push(id);
        }
        if i.allocated >= 50 * MB && !owned && !matches!(cat, "binary" | "game_data" | "database") {
            dup.entry((i.name.to_lowercase(), i.size)).or_default().push(id);
        }
    }
    let mut extra: Vec<NodeId> = Vec::new();
    for copies in dup.into_values().filter(|v| v.len() > 1) {
        let keep = super::copies::keeper(t, &copies);
        for id in copies.into_iter().filter(|&id| id != keep) {
            extra.push(id);
            out.kept.insert(id, keep);
        }
    }
    if !extra.is_empty() {
        extra.sort();
        // Two ticked cards together must not take every copy either.
        let stays: HashSet<NodeId> = out.kept.values().copied().collect();
        for k in ["big_old", "old_downloads", "old_archives"] {
            if let Some(v) = g.get_mut(k) {
                v.retain(|id| !stays.contains(id));
            }
        }
        g.insert("duplicates", extra);
    }
    g.retain(|_, v| !v.is_empty());
    out
}

fn group_name(g: &'static str) -> &'static str {
    KINDS.iter().copied().find(|k| *k == g).unwrap_or("app_cache")
}

/// What a set of flagged items consists of, biggest first: "Rust build output (target) 21.0 GB".
pub fn breakdown(t: &Tree, ids: &[NodeId]) -> Vec<String> {
    let mut by: HashMap<String, u64> = HashMap::new();
    for &id in ids {
        let l = looks_like(t, id);
        *by.entry(if l.is_empty() { "other".into() } else { l }).or_default() += t.get(id).allocated;
    }
    let mut v: Vec<(String, u64)> = by.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    v.into_iter().take(6).map(|(l, b)| format!("{l} {}", human(b))).collect()
}

pub fn detect_tool(inner: &crate::hub::Inner, a: &Value) -> Res {
    with_tree(inner, |t, finished| {
        let now = now_secs();
        let only = s(a, "kind");
        if let Some(k) = only && !KINDS.contains(&k) {
            return Err(format!("Unknown kind {k}. Kinds: {}", KINDS.join(", ")));
        }
        let start = need_node(t, path_arg(a, "path"))?;
        let groups = run(t, start, now);
        let mut out: Vec<(u64, Value)> = Vec::new();
        for (kind, mut ids) in groups.items {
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
                if let Some(&k) = groups.kept.get(&id) {
                    r["copy_that_stays"] = json!(path_str(t, k));
                }
                r
            }).collect();
            let mut v = json!({
                "kind": kind, "title": title, "verdict": kinds::verdict_str(verdict), "consequence": consequence,
                "allocated": total, "allocated_text": human(total), "count": ids.len(), "examples": ex,
            });
            if kind == "duplicates" {
                v["note"] = json!("Only the extra copies are listed; one copy of each stays. They match by name and size, contents were not compared.");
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
        if !finished && !t.is_complete(start) {
            env.insert("note".into(), json!("scan not finished; groups may grow"));
        }
        Ok(Value::Object(env))
    })
}
