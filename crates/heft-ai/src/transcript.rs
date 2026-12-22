//! Engine events (live turns and restored history) to chat items: the shared reducer (`dsh_app`) with
//! Heft's tool prefix, its quiet tools and its pictures.

use crate::{ChatItem, ChatState, ErrorKind, ItemKind};
use dsh_app::{Log, Style};
use dsh_qjs::Event;
use std::sync::Arc;

pub use dsh_app::{Reducer, classify, share};

static STYLE: Style = Style {
    prefix: "mcp__heft__",
    // `status` already shows in the toolbar chip.
    quiet: &["status"],
    image_tool: Some("look"),
    strip: crate::lang::strip,
};

impl Log for ChatState {
    fn items(&self) -> &Vec<Arc<ChatItem>> {
        &self.items
    }

    fn items_mut(&mut self) -> &mut Vec<Arc<ChatItem>> {
        &mut self.items
    }

    fn set_context(&mut self, share: f32) {
        self.context = share;
    }
}

pub fn reducer(turn: u64, budget: u64) -> Reducer {
    Reducer::new(&STYLE, turn, budget)
}

/// Errors of an agent's turn do not wait for an API key, whatever their words: only the engine's do.
pub fn not_about_keys<'a>(items: impl IntoIterator<Item = &'a mut Arc<ChatItem>>) {
    for it in items {
        if matches!(it.kind, ItemKind::Error { kind: ErrorKind::NoKey | ErrorKind::Network, .. })
            && let ItemKind::Error { kind, .. } = &mut Arc::make_mut(it).kind
        {
            *kind = ErrorKind::Other;
        }
    }
}

/// A restored conversation: turns split on user messages.
pub fn from_history(events: &[Event], budget: u64, look_image: &dyn Fn(&str) -> Option<Arc<Vec<u8>>>) -> ChatState {
    dsh_app::from_history(&STYLE, events, budget, look_image)
}
