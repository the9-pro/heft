//! Questions that cannot go out yet, or must not go out twice.

use crate::engine::Driver;
use crate::{ANALYZE_PROMPT, ErrorKind, ItemKind};

impl Driver {
    /// The standard analysis already runs or is on its way: a second click must not pay for another.
    pub fn analysing(&self, text: &str) -> bool {
        if text != ANALYZE_PROMPT {
            return false;
        }
        let runs = self.turn.is_some() || self.looking.holds();
        let first = if runs { self.last_prompt.clone() } else { self.parked() };
        // The queue counts only behind something: after Stop it goes nowhere by itself.
        first.is_some_and(|p| p == text || self.inner.chat.read().queue.iter().any(|q| q.text == text))
    }

    /// The question answered with "a key is needed" (or refused with the key it had).
    pub fn waiting_question(&self) -> Option<String> {
        let waits = matches!(self.inner.chat.read().items.last().map(|i| &i.kind), Some(ItemKind::Error { kind: ErrorKind::NoKey, .. }));
        self.last_prompt.clone().filter(|_| waits)
    }

    /// The question whose agent could not run.
    pub fn unsent_question(&self) -> Option<String> {
        let last = self.inner.chat.read().items.last().map(|i| i.id);
        self.last_prompt.clone().filter(|_| self.unsent.is_some() && self.unsent == last)
    }

    /// Send the question that waits for a key now, in place of the card that asked for the key.
    pub fn resend_waiting(&mut self) {
        if let Some(p) = self.waiting_question().filter(|_| self.turn.is_none()) {
            self.inner.chat_edit(|c| {
                c.items.pop();
            });
            self.start_turn(p);
        }
    }
}
