//! How a chat view groups items: a person's message, an answer, a block of
//! quiet steps (thinking and tool calls between two texts), an error, a note;
//! inside a block, one line per thinking item or per tool called several
//! times in one step.

use crate::{ChatItem, ItemKind};
use std::sync::Arc;

/// One part of the transcript as shown; indices are into the items.
#[derive(Clone, Debug)]
pub enum Segment {
    User(usize),
    Text(usize),
    /// Thinking and tool calls between two texts, in order.
    Block(Vec<Arc<ChatItem>>),
    Error(usize),
    Note(usize),
}

pub fn segments(items: &[Arc<ChatItem>]) -> Vec<Segment> {
    let mut out = Vec::new();
    let mut block: Vec<Arc<ChatItem>> = Vec::new();
    for (ix, it) in items.iter().enumerate() {
        let seg = match &it.kind {
            ItemKind::Thinking { .. } | ItemKind::Tool(_) => {
                block.push(it.clone());
                continue;
            }
            ItemKind::User(_) => Segment::User(ix),
            ItemKind::Text { .. } => Segment::Text(ix),
            ItemKind::Error { .. } => Segment::Error(ix),
            ItemKind::Note(_) => Segment::Note(ix),
        };
        if !block.is_empty() {
            out.push(Segment::Block(std::mem::take(&mut block)));
        }
        out.push(seg);
    }
    if !block.is_empty() {
        out.push(Segment::Block(block));
    }
    out
}

/// One line of a block: a thinking item or calls of one tool in one step.
pub struct Line {
    /// The first item's id.
    pub key: u64,
    pub items: Vec<Arc<ChatItem>>,
}

pub fn lines(items: &[Arc<ChatItem>]) -> Vec<Line> {
    let mut out: Vec<Line> = Vec::new();
    for it in items {
        if let (ItemKind::Tool(t), Some(last)) = (&it.kind, out.last_mut()) {
            if let ItemKind::Tool(p) = &last.items[0].kind {
                if p.name == t.name && p.step == t.step {
                    last.items.push(it.clone());
                    continue;
                }
            }
        }
        out.push(Line { key: it.id, items: vec![it.clone()] });
    }
    out
}

/// How long a step took (0 when unknown).
pub fn item_ms(i: &ChatItem) -> u64 {
    match &i.kind {
        ItemKind::Tool(t) => t.ms.unwrap_or(0),
        ItemKind::Thinking { ms, .. } => ms.unwrap_or(0),
        _ => 0,
    }
}

/// At most `n` bytes of `s`, with an ellipsis when cut.
pub fn clip(s: &str, n: usize) -> String {
    if s.len() <= n {
        return s.to_string();
    }
    let mut cut = n;
    while !s.is_char_boundary(cut) {
        cut -= 1;
    }
    format!("{}…", &s[..cut])
}
