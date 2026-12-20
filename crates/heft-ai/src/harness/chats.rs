//! Conversations held through an agent (kept by dsh-agents in `<data>\harness\chats`) as Heft's chat list
//! shows them.

use crate::ChatEntry;

fn title(e: &dsh_agents::chats::Entry) -> Option<String> {
    if let Some(t) = &e.title {
        return Some(t.clone());
    }
    // The first message, shortened.
    let first = crate::lang::strip(e.first.as_deref()?);
    let first = if first == crate::ANALYZE_PROMPT { heft_i18n::t("ai-analyze").to_string() } else { first.split_whitespace().collect::<Vec<_>>().join(" ") };
    Some(if first.chars().count() > 60 { first.chars().take(59).collect::<String>() + "…" } else { first })
}

/// Our conversations, any order.
pub fn list() -> Vec<ChatEntry> {
    dsh_agents::chats::list(super::app()).into_iter().map(|e| ChatEntry { title: title(&e), id: e.id, updated: e.updated, via: e.via }).collect()
}
