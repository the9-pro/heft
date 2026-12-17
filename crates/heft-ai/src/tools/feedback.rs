//! Tools that write into `AiState`: flag, unflag, highlight, summary, tip,
//! status, clear. Each returns a short confirmation.

use super::common::*;
use crate::hub::Inner;
use crate::{Highlight, Suggestion, SummaryLine, Tip, kinds};
use serde_json::{Value, json};
use std::path::PathBuf;

const COLORS: [&str; 6] = ["blue", "green", "amber", "red", "purple", "gray"];
const CATEGORIES: [&str; 9] = ["cache", "build", "download", "duplicate", "installer", "log", "model", "game", "other"];

/// Turn model-supplied paths into tree paths; unknown ones come back as errors.
fn check_paths(inner: &Inner, raw: &str) -> Result<(Vec<PathBuf>, Vec<String>), String> {
    with_tree(inner, |t, _| {
        let mut ok = Vec::new();
        let mut bad = Vec::new();
        for p in raw.lines().map(str::trim).filter(|p| !p.is_empty()) {
            match resolve(t, p) {
                Some(id) => ok.push(t.path(id)),
                None => bad.push(p.to_string()),
            }
        }
        Ok((ok, bad))
    })
}

pub fn flag(inner: &Inner, a: &Value) -> Res {
    // A detect group flagged without its own words gets the group's title and consequence (UI language).
    let group = s(a, "detect").filter(|k| super::detect::KINDS.contains(k)).map(super::detect::meta);
    let title = s(a, "title").or(group.map(|g| g.0)).ok_or("title is required")?.to_string();
    let verdict = kinds::parse_verdict(s(a, "verdict").unwrap_or("")).ok_or("verdict must be safe, probably_safe, review or keep")?;
    let reason = s(a, "reason").ok_or("reason is required: say why")?.to_string();
    let category = s(a, "category").filter(|c| CATEGORIES.contains(c)).unwrap_or("other").to_string();
    let (mut paths, bad) = check_paths(inner, s(a, "paths").unwrap_or(""))?;
    if let Some(kind) = s(a, "detect") {
        let more = with_tree(inner, |t, _| Ok(super::detect::group_paths(t, kind)))?;
        if more.is_empty() {
            return Err(format!("detect kind {kind} has no items; check the name with detect({{}})"));
        }
        paths.extend(more);
    }
    if paths.is_empty() {
        return Err(if bad.is_empty() { "Give paths (one per line) or detect=<kind>.".into() } else { format!("None of the paths exist in the scan: {}", bad.join(" | ")) });
    }
    paths.sort();
    paths.dedup();
    let (bytes, contains) = with_tree(inner, |t, _| {
        sort_by_size(t, &mut paths);
        Ok((sum_allocated(t, &paths), super::detect::breakdown(t, &paths)))
    })?;
    let id = inner.next_id();
    let n = paths.len();
    let merged = inner.edit(|st| {
        let new = Suggestion {
            id,
            title: title.clone(),
            verdict,
            reason,
            consequence: s(a, "consequence").or(group.map(|g| g.2)).unwrap_or("").to_string(),
            category,
            paths,
            bytes,
            source_url: s(a, "source_url").map(str::to_string),
            dismissed: false,
        };
        if let Some(old) = st.suggestions.iter_mut().find(|x| x.title.eq_ignore_ascii_case(&title)) {
            let dismissed = old.dismissed;
            *old = Suggestion { id: old.id, dismissed, ..new };
            true
        } else {
            st.suggestions.push(new);
            false
        }
    });
    let mut v = json!({ "ok": true, "title": title, "updated": merged, "paths": n, "allocated": bytes, "allocated_text": human(bytes) });
    if contains.len() > 1 {
        v["contains"] = json!(contains);
        v["hint"] = json!("The title and reason must describe everything in 'contains'; if they do not, flag again with the same title and a fitting text, or pass chosen paths.");
    }
    if !bad.is_empty() {
        v["not_found"] = json!(bad);
        v["hint"] = json!("These paths are not in the scan: fix them (copy from tool results) and call flag again with the same title.");
    }
    Ok(v)
}

pub fn unflag(inner: &Inner, a: &Value) -> Res {
    let title = s(a, "title").ok_or("title is required")?;
    let removed = inner.edit(|st| {
        let before = st.suggestions.len();
        st.suggestions.retain(|x| !x.title.eq_ignore_ascii_case(title));
        before - st.suggestions.len()
    });
    if removed == 0 {
        return Err(format!("No flag titled {title}"));
    }
    Ok(json!({ "ok": true, "removed": removed }))
}

pub fn highlight(inner: &Inner, a: &Value) -> Res {
    let raw = s(a, "path").ok_or("path is required")?;
    let (paths, bad) = check_paths(inner, raw)?;
    let path = paths.into_iter().next().ok_or_else(|| format!("Path not in the scan: {}", bad.join(" | ")))?;
    let color = s(a, "color").filter(|c| COLORS.contains(c)).unwrap_or("blue").to_string();
    let h = Highlight { path: path.clone(), label: s(a, "label").unwrap_or("").chars().take(30).collect(), color, note: s(a, "note").unwrap_or("").to_string() };
    inner.edit(|st| {
        st.highlights.retain(|x| x.path != path);
        st.highlights.push(h);
    });
    Ok(json!({ "ok": true }))
}

pub fn summary(inner: &Inner, a: &Value) -> Res {
    let raw = s(a, "lines").ok_or("lines is required")?;
    let mut lines = Vec::new();
    let mut bad = Vec::new();
    with_tree(inner, |t, _| {
        for l in raw.lines().map(str::trim).filter(|l| !l.is_empty()).take(8) {
            let (text, p) = match l.rsplit_once('|') {
                Some((a, b)) => (a.trim(), Some(b.trim()).filter(|x| !x.is_empty())),
                None => (l, None),
            };
            let id = p.and_then(|p| resolve(t, p));
            if p.is_some() && id.is_none() {
                bad.push(p.unwrap_or("").to_string());
            }
            lines.push(SummaryLine { text: text.to_string(), path: id.map(|i| t.path(i)), bytes: id.map(|i| t.get(i).allocated).unwrap_or(0) });
        }
        Ok(())
    })?;
    let n = lines.len();
    inner.edit(|st| st.summary = lines);
    let mut v = json!({ "ok": true, "lines": n });
    if !bad.is_empty() {
        v["not_found"] = json!(bad);
    }
    Ok(v)
}

pub fn tip(inner: &Inner, a: &Value) -> Res {
    let text = s(a, "text").ok_or("text is required")?.to_string();
    let path = match s(a, "path") {
        Some(p) => Some(check_paths(inner, p)?.0.into_iter().next().ok_or_else(|| format!("Path not in the scan: {p}"))?),
        None => None,
    };
    let id = inner.next_id();
    inner.edit(|st| {
        if !st.tips.iter().any(|t| t.text == text) {
            st.tips.push(Tip { id, text, path });
        }
    });
    Ok(json!({ "ok": true }))
}

pub fn status(inner: &Inner, a: &Value) -> Res {
    inner.set_model_status(s(a, "text").unwrap_or(""));
    Ok(json!({ "ok": true }))
}

pub fn clear(inner: &Inner) -> Res {
    inner.clear();
    Ok(json!({ "ok": true }))
}
