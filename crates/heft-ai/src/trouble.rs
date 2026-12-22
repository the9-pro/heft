//! What went wrong with an answer, from the error's text and from what ran the turn: a key, money, a limit
//! and a sign-in each need something else from the person. The text stays the provider's or the agent's own.

use crate::{ApiProvider, ErrorKind};

/// The text of a question that had no key to go out with.
pub const KEY_MISSING: &str = "no API key";

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum Trouble {
    KeyMissing,
    /// The provider refused the key.
    KeyRefused,
    /// No money on the provider's account.
    Balance,
    /// A rate or subscription limit, or the service is overloaded.
    Limit,
    Network,
    /// The agent has to be signed in to again.
    SignIn,
    Other,
}

/// `agent`: the turn ran through Claude Code or Codex.
pub fn trouble(kind: ErrorKind, text: &str, agent: bool) -> Trouble {
    if !agent && text == KEY_MISSING {
        return Trouble::KeyMissing;
    }
    let m = text.to_ascii_lowercase();
    let any = |ws: &[&str]| ws.iter().any(|w| m.contains(w));
    let code = |cs: &[&str]| m.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| cs.contains(&w));
    if !agent && (code(&["402"]) || any(&["insufficient balance", "insufficient_quota", "insufficient credit", "current quota", "credit balance", "billing"])) {
        return Trouble::Balance;
    }
    if code(&["429", "529"]) || any(&["rate limit", "rate_limit", "usage limit", "hit your limit", "limit reached", "overloaded"]) {
        return Trouble::Limit;
    }
    if agent {
        let signed_out = code(&["401"]) || any(&["authenticat", "unauthorized", "not logged in", "log in again", "sign in again", "/login"]);
        return if signed_out { Trouble::SignIn } else { Trouble::Other };
    }
    match kind {
        ErrorKind::NoKey => Trouble::KeyRefused,
        ErrorKind::Network => Trouble::Network,
        ErrorKind::Other => Trouble::Other,
    }
}

/// The provider's name as the interface shows it.
pub fn provider_name(p: ApiProvider) -> &'static str {
    if p == ApiProvider::Custom { heft_i18n::t("settings-provider-custom") } else { p.info().label }
}
