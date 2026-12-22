//! Tools that write into `AiState`: flag, unflag, highlight, summary, tip,
//! status, clear. Each returns a short confirmation.

use super::common::*;
use super::{copies, detect};
use crate::hub::Inner;
use crate::{Highlight, Suggestion, SummaryLine, Tip, Verdict, kinds};
use heft_core::{NodeId, Tree};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::path::PathBuf;

const COLORS: [&str; 6] = ["blue", "green", "amber", "red", "purple", "gray"];
const CATEGORIES: [&str; 9] = ["cache", "build", "download", "duplicate", "installer", "log", "model", "game", "other"];

/// Model-supplied full paths, one per line, as nodes; the lines that are not in the scan come back too.
/// No relative paths here: half of a name with a line break in it must not hit another folder.
fn nodes(t: &Tree, raw: &str) -> (Vec<NodeId>, Vec<String>) {
    let mut ok = Vec::new();
    let mut bad = Vec::new();
    for p in raw.split('\n').map(|l| l.strip_suffix('\r').unwrap_or(l)).filter(|l| !l.trim().is_empty()) {
        match resolve_abs(t, p) {
            Some(id) => ok.push(id),
            None => bad.push(p.trim().to_string()),
        }
    }
    (ok, bad)
}

fn one_path(inner: &Inner, raw: &str) -> Result<PathBuf, String> {
    with_tree(inner, |t, _| nodes(t, raw).0.first().map(|&id| t.path(id)).ok_or_else(|| format!("Path not in the scan (give the full path): {}", raw.trim())))
}

/// The mildest verdict Heft's own rules allow for removing this item.
fn floor(t: &Tree, id: NodeId) -> Verdict {
    if let Some((_, v, _)) = kinds::special_file(t.get(id).name) {
        return v;
    }
    match nearest_look(t, id) {
        // A cache of the browser is recognised by itself; the rest of a profile needs a look.
        Some(l) if std::ptr::eq(l, &kinds::BROWSER_PROFILE) && look_of(t, id).is_none() => Verdict::Review,
        Some(l) => l.verdict,
        None if personal_or_system(t, id) => Verdict::Review,
        None => Verdict::Safe,
    }
}

/// Home folders, the documents and media in them, and the top folders of the system.
fn personal_or_system(t: &Tree, id: NodeId) -> bool {
    const TOP: [&str; 10] = ["users", "home", "windows", "program files", "program files (x86)", "programdata", "system", "library", "applications", "volumes"];
    const PERSONAL: [&str; 7] = ["documents", "desktop", "pictures", "photos", "videos", "movies", "music"];
    const CLOUD: [&str; 4] = ["onedrive", "dropbox", "google drive", "icloud"];
    let names: Vec<String> = names_up(t, id).map(|n| n.to_lowercase()).collect();
    match names.len() {
        0 => return true,
        1 if TOP.contains(&names[0].as_str()) => return true,
        _ => {}
    }
    // From the item up: ..., Documents, <user>, Users.
    names.iter().enumerate().any(|(h, n)| match h {
        0 => false,
        _ if !kinds::is_homes(n) => false,
        1 => true,
        _ => PERSONAL.contains(&names[h - 2].as_str()) || CLOUD.iter().any(|c| names[h - 2].starts_with(c)),
    })
}

struct Flagged {
    paths: Vec<PathBuf>,
    sizes: Vec<(PathBuf, u64)>,
    bytes: u64,
    verdict: Verdict,
    contains: Vec<String>,
    /// Never to be removed, so not in the flag.
    protected: Vec<String>,
    /// Copies left out so that one of each stays (the first few).
    kept: Vec<String>,
    kept_count: usize,
    /// Flagged as copies, but no other copy would stay (the first few).
    last: Vec<String>,
    bad: Vec<String>,
}

pub fn flag(inner: &Inner, a: &Value) -> Res {
    let kind = s(a, "detect");
    if let Some(k) = kind && !detect::KINDS.contains(&k) {
        return Err(format!("Unknown detect kind {k}. Kinds: {}", detect::KINDS.join(", ")));
    }
    // A detect group flagged without its own words gets the group's title and consequence (UI language).
    let group = kind.map(detect::meta);
    let title = s(a, "title").or(group.map(|g| g.0)).ok_or("title is required")?.to_string();
    let asked = kinds::parse_verdict(s(a, "verdict").unwrap_or("")).ok_or("verdict must be safe, probably_safe, review or keep")?;
    let reason = s(a, "reason").ok_or("reason is required: say why")?.to_string();
    let extras = kind == Some("duplicates");
    let category = if extras { "duplicate" } else { s(a, "category").filter(|c| CATEGORIES.contains(c)).unwrap_or("other") }.to_string();
    let f = with_tree(inner, |t, _| {
        let (mut ids, bad) = nodes(t, path_arg(a, "paths").unwrap_or(""));
        let mut verdict = group.map_or(asked, |g| g.1.max(asked));
        let mut protected = Vec::new();
        if verdict != Verdict::Keep {
            protected = ids.extract_if(.., |id| floor(t, *id) == Verdict::Keep).collect();
            verdict = ids.iter().map(|&id| floor(t, id)).max().map_or(verdict, |v| v.max(verdict));
            if ids.is_empty() && kind.is_none() && !protected.is_empty() {
                (ids, verdict) = (std::mem::take(&mut protected), Verdict::Keep);
            }
        }
        if category == "duplicate" {
            // Names and sizes were compared, nothing more.
            verdict = verdict.max(Verdict::Review);
        }
        // The system's temp folder itself stays: what is old in it goes instead.
        let temp: Vec<NodeId> = ids.extract_if(.., |id| look_of(t, *id).is_some_and(|l| std::ptr::eq(l, &kinds::TEMP))).collect();
        for &x in &temp {
            ids.extend(detect::run(t, x, now_secs()).items.remove("temp").unwrap_or_default());
        }
        if ids.is_empty() && kind.is_none() && !temp.is_empty() {
            return Err("Everything in this temp folder is small or newer than a day: programs may still need it, nothing to flag.".into());
        }
        let mut kept = Vec::new();
        if let Some(k) = kind {
            let mut groups = detect::run(t, t.root(), now_secs());
            let more = groups.items.remove(k).ok_or_else(|| format!("detect kind {k} has no items; check the name with detect({{}})"))?;
            if extras {
                kept.extend(more.iter().filter_map(|id| groups.kept.get(id)).copied());
            }
            ids.extend(more);
        }
        if ids.is_empty() {
            return Err(if bad.is_empty() { "Give paths (one per line) or detect=<kind>.".into() } else { format!("None of the paths exist in the scan (full paths only): {}", bad.join(" | ")) });
        }
        ids.sort();
        ids.dedup();
        let mut last = Vec::new();
        if verdict != Verdict::Keep && (kind.is_none() || category == "duplicate" || verdict == Verdict::Review) {
            let spared = copies::spare_one_copy(t, &mut ids, category == "duplicate");
            last = spared.last;
            kept.extend(spared.kept);
            kept.sort();
            kept.dedup();
        }
        ids.sort_by_key(|&id| std::cmp::Reverse(t.get(id).allocated));
        let list = |v: &[NodeId]| v.iter().take(8).map(|&id| path_str(t, id)).collect::<Vec<_>>();
        Ok(Flagged {
            bytes: sum_nodes(t, &ids.iter().copied().collect()),
            contains: detect::breakdown(t, &ids),
            sizes: ids.iter().map(|&id| (t.path(id), t.get(id).allocated)).collect(),
            paths: ids.iter().map(|&id| t.path(id)).collect(),
            verdict,
            protected: list(&protected),
            kept_count: kept.len(),
            kept: list(&kept),
            last: list(&last),
            bad,
        })
    })?;
    // The model's own words may promise more than a comparison of names and sizes can.
    let consequence = match category.as_str() {
        "duplicate" if f.verdict == Verdict::Keep => s(a, "consequence"),
        "duplicate" if !f.last.is_empty() => Some(heft_i18n::t("detect-last-copies-consequence")),
        "duplicate" => Some(detect::meta("duplicates").2),
        _ => s(a, "consequence").or(group.map(|g| g.2)),
    };
    let detect = kind.map(str::to_string);
    let Flagged { paths, sizes, bytes, verdict, contains, .. } = f;
    let id = inner.next_id();
    let n = paths.len();
    // Only a web page can be a source: the card opens it with one click.
    let source = s(a, "source_url");
    let source_url = source.filter(|u| crate::links::web_host(u).is_some()).map(str::to_string);
    let no_source = source.is_some() && source_url.is_none();
    let (merged, hidden) = inner.model_edit(|st| {
        std::sync::Arc::make_mut(&mut st.sizes).extend(sizes);
        // The same thing under another title (another language, a new chat): one card, not two.
        let set: HashSet<&PathBuf> = paths.iter().collect();
        let twins: HashSet<u64> = st
            .suggestions
            .iter()
            .filter(|x| detect.is_some() && x.detect == detect || x.paths.len() == set.len() && x.paths.iter().all(|p| set.contains(p)))
            .map(|x| x.id)
            .collect();
        let new = Suggestion {
            id,
            title: title.clone(),
            verdict,
            reason,
            consequence: consequence.unwrap_or("").to_string(),
            category,
            paths,
            bytes,
            source_url,
            dismissed: false,
            detect,
        };
        let same = st.suggestions.iter().position(|x| x.title.eq_ignore_ascii_case(&title)).or_else(|| st.suggestions.iter().position(|x| twins.contains(&x.id)));
        let Some(i) = same else {
            st.suggestions.push(new);
            return (false, false);
        };
        let id = st.suggestions[i].id;
        // Hidden only if the person hid every one of the cards this replaces.
        let dismissed = st.suggestions.iter().all(|x| x.dismissed || x.id != id && !twins.contains(&x.id));
        st.suggestions[i] = Suggestion { id, dismissed, ..new };
        st.suggestions.retain(|x| x.id == id || !twins.contains(&x.id));
        (true, dismissed)
    })?;
    let mut v = json!({ "ok": true, "title": title, "updated": merged, "verdict": kinds::verdict_str(verdict), "paths": n, "allocated": bytes, "allocated_text": human(bytes) });
    let mut hints: Vec<&str> = Vec::new();
    if verdict != asked {
        hints.push("Heft's own rules are stricter about these items: the verdict was raised, say it that way to the person.");
    }
    if !f.protected.is_empty() {
        v["left_out_never_remove"] = json!(f.protected);
        hints.push("Items in 'left_out_never_remove' must not be removed and are not in the flag.");
    }
    if f.kept_count > 0 {
        v["copies_that_stay"] = json!(f.kept);
        v["copies_that_stay_count"] = json!(f.kept_count);
        hints.push("One copy of each stays and is not in the flag. The match is by name and size, contents were not compared: say both to the person.");
    }
    if !f.last.is_empty() {
        v["no_other_copy"] = json!(f.last);
        hints.push("Heft sees no other copy, by name and size, of the items in 'no_other_copy' outside this flag: removing them may take the last one. Check where the other copy is, leave these out, or say it plainly to the person.");
    }
    if contains.len() > 1 {
        v["contains"] = json!(contains);
        hints.push("The title and reason must describe everything in 'contains'; if they do not, flag again with the same title and a fitting text, or pass chosen paths.");
    }
    if no_source {
        v["source_url"] = json!("not kept: only http(s) pages");
    }
    if hidden {
        v["hidden_by_person"] = json!("The person hid this group: its card is not shown. Do not say it is flagged; they can show it again under the cards.");
    }
    if !f.bad.is_empty() {
        v["not_found"] = json!(f.bad);
        hints.push("Paths in 'not_found' are not in the scan: fix them (full paths, copied from tool results) and call flag again with the same title.");
    }
    if !hints.is_empty() {
        v["hint"] = json!(hints.join(" "));
    }
    Ok(v)
}

pub fn unflag(inner: &Inner, a: &Value) -> Res {
    let title = s(a, "title").ok_or("title is required")?;
    let removed = inner.model_edit(|st| {
        let before = st.suggestions.len();
        st.suggestions.retain(|x| !x.title.eq_ignore_ascii_case(title));
        before - st.suggestions.len()
    })?;
    if removed == 0 {
        return Err(format!("No flag titled {title}"));
    }
    Ok(json!({ "ok": true, "removed": removed }))
}

pub fn highlight(inner: &Inner, a: &Value) -> Res {
    let path = one_path(inner, path_arg(a, "path").ok_or("path is required")?)?;
    let color = s(a, "color").filter(|c| COLORS.contains(c)).unwrap_or("blue").to_string();
    let h = Highlight { path: path.clone(), label: s(a, "label").unwrap_or("").chars().take(30).collect(), color, note: s(a, "note").unwrap_or("").to_string() };
    inner.model_edit(|st| {
        st.highlights.retain(|x| x.path != path);
        st.highlights.push(h);
    })?;
    Ok(json!({ "ok": true }))
}

pub fn summary(inner: &Inner, a: &Value) -> Res {
    let raw = s(a, "lines").ok_or("lines is required")?;
    let mut lines = Vec::new();
    let mut bad = Vec::new();
    with_tree(inner, |t, _| {
        for l in raw.lines().map(str::trim).filter(|l| !l.is_empty()).take(8) {
            // A name may hold a '|' itself: the first one that leaves a known path splits the line.
            let known = l.match_indices('|').find_map(|(i, _)| resolve_abs(t, &l[i + 1..]).map(|id| (l[..i].trim(), id)));
            let (text, p) = match (known, l.rsplit_once('|')) {
                (Some((text, _)), _) => (text, None),
                (None, Some((a, b))) => (a.trim(), Some(b.trim()).filter(|x| !x.is_empty())),
                (None, None) => (l, None),
            };
            let id = known.map(|k| k.1);
            if p.is_some() && id.is_none() {
                bad.push(p.unwrap_or("").to_string());
            }
            lines.push(SummaryLine { text: text.to_string(), path: id.map(|i| t.path(i)), bytes: id.map(|i| t.get(i).allocated).unwrap_or(0) });
        }
        Ok(())
    })?;
    let n = lines.len();
    inner.model_edit(|st| st.summary = lines)?;
    let mut v = json!({ "ok": true, "lines": n });
    if !bad.is_empty() {
        v["not_found"] = json!(bad);
    }
    Ok(v)
}

pub fn tip(inner: &Inner, a: &Value) -> Res {
    let text = s(a, "text").ok_or("text is required")?.to_string();
    let path = path_arg(a, "path").map(|p| one_path(inner, p)).transpose()?;
    let id = inner.next_id();
    inner.model_edit(|st| {
        if !st.tips.iter().any(|t| t.text == text) {
            st.tips.push(Tip { id, text, path });
        }
    })?;
    Ok(json!({ "ok": true }))
}

pub fn status(inner: &Inner, a: &Value) -> Res {
    inner.set_model_status(s(a, "text").unwrap_or(""));
    Ok(json!({ "ok": true }))
}

pub fn clear(inner: &Inner) -> Res {
    inner.model_edit(crate::AiState::clear)?;
    Ok(json!({ "ok": true }))
}
