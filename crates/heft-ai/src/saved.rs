//! Findings kept with the scan's snapshot, so a closed window does not lose
//! the analysis. The conversation itself is the engine's (see `prefs`).

use crate::hub::Inner;
use crate::{AiState, Highlight, Suggestion, SummaryLine, Tip};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Saved {
    summary: Vec<SummaryLine>,
    suggestions: Vec<Suggestion>,
    highlights: Vec<Highlight>,
    tips: Vec<Tip>,
}

pub fn export(st: &AiState) -> serde_json::Value {
    let s = Saved { summary: st.summary.clone(), suggestions: st.suggestions.clone(), highlights: st.highlights.clone(), tips: st.tips.clone() };
    serde_json::to_value(s).unwrap_or_default()
}

pub fn restore(inner: &Inner, v: &serde_json::Value) -> bool {
    let Ok(s) = serde_json::from_value::<Saved>(v.clone()) else { return false };
    // New findings must not reuse the ids of restored ones.
    let top = s.suggestions.iter().map(|x| x.id).chain(s.tips.iter().map(|x| x.id)).max().unwrap_or(0);
    inner.bump_ids(top + 1);
    inner.edit(|st| {
        st.summary = s.summary;
        st.suggestions = s.suggestions;
        st.highlights = s.highlights;
        st.tips = s.tips;
    });
    true
}
