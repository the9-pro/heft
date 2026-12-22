//! Findings kept with the scan's snapshot, so a closed window does not lose
//! the analysis. The conversation itself is the engine's (see `prefs`).

use crate::hub::Inner;
use crate::{AiState, Highlight, Suggestion, SummaryLine, Tip, Verdict};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use std::sync::Arc;

/// Raised when findings of older versions need a clean-up on restore.
const VERSION: u32 = 1;

#[derive(Serialize, Deserialize)]
struct Saved {
    #[serde(default)]
    version: u32,
    summary: Vec<SummaryLine>,
    suggestions: Vec<Suggestion>,
    highlights: Vec<Highlight>,
    tips: Vec<Tip>,
}

pub fn export(st: &AiState) -> serde_json::Value {
    let s = Saved { version: VERSION, summary: st.summary.clone(), suggestions: st.suggestions.clone(), highlights: st.highlights.clone(), tips: st.tips.clone() };
    serde_json::to_value(s).unwrap_or_default()
}

pub fn restore(inner: &Arc<Inner>, v: &serde_json::Value) -> bool {
    let Ok(mut s) = serde_json::from_value::<Saved>(v.clone()) else { return false };
    if s.version == 0 {
        drop_unsafe(&mut s.suggestions);
    }
    for x in &mut s.suggestions {
        x.source_url = x.source_url.take().filter(|u| crate::links::web_host(u).is_some());
    }
    // New findings must not reuse the ids of restored ones.
    let top = s.suggestions.iter().map(|x| x.id).chain(s.tips.iter().map(|x| x.id)).max().unwrap_or(0);
    inner.bump_ids(top + 1);
    inner.edit(|st| {
        st.summary = s.summary;
        st.suggestions = s.suggestions;
        st.highlights = s.highlights;
        st.tips = s.tips;
    });
    // Cards that lost folders have no sum yet, and those sharing folders are added up twice until then.
    inner.resum();
    true
}

/// Versions up to 0.1.5 put every copy of a file into the duplicates finding, and whole folders with a
/// name like "temp" into the safe ones, a person's own too: the next analysis finds the right part of them.
fn drop_unsafe(list: &mut Vec<Suggestion>) {
    let by_name_only = |p: &PathBuf| {
        let name = p.file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
        matches!(name.as_str(), "temp" | "tmp" | ".tmp" | ".gradle" | ".cache")
    };
    list.retain_mut(|s| {
        if s.verdict < Verdict::Review && s.paths.iter().any(by_name_only) {
            s.paths.retain(|p| !by_name_only(p));
            // The sum is not known without them; `restore` counts it anew.
            s.bytes = 0;
        }
        s.category != "duplicate" && !s.paths.is_empty()
    });
}
