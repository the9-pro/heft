//! Chat items: what a transcript is made of.

use std::sync::Arc;

/// One entry of the transcript. Items are only ever replaced as a whole
/// (`Arc` swapped), so a view tells a changed item by pointer.
#[derive(Clone, Debug)]
pub struct ChatItem {
    /// Stable within one conversation as loaded.
    pub id: u64,
    /// The turn it belongs to (a user message starts a turn).
    pub turn: u64,
    pub kind: ItemKind,
}

#[derive(Clone, Debug)]
pub enum ItemKind {
    /// What the person sent.
    User(String),
    /// Assistant text, markdown. `streaming` while deltas still arrive.
    Text { text: String, streaming: bool },
    /// The model's reasoning before it answered or acted. `ms` once it ended (None in restored history).
    Thinking { text: String, ms: Option<u64>, streaming: bool },
    Tool(ToolCall),
    Error { kind: ErrorKind, text: String },
    Note(Note),
}

#[derive(Clone, Debug)]
pub struct ToolCall {
    pub call_id: String,
    /// The app's own tools without their `mcp__<app>__` prefix; engine tools as they are ("read_image").
    pub name: String,
    pub args: serde_json::Value,
    /// None while it runs.
    pub result: Option<String>,
    pub failed: bool,
    /// Duration (None in restored history and while running).
    pub ms: Option<u64>,
    /// Model step within the turn: calls of one step ran together.
    pub step: u32,
    /// A picture the call produced (`Style::image_tool`).
    pub image: Option<Arc<Vec<u8>>>,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum ErrorKind {
    /// No key, or the provider rejected it.
    NoKey,
    /// The network or the provider failed: try again.
    Network,
    /// Anything else.
    Other,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Note {
    /// The person pressed Stop.
    Stopped,
    /// The engine is shortening the conversation (context almost full).
    Compacting,
    Compacted,
    /// Compaction failed; the turn goes on with the full conversation (the engine retries at the next step).
    CompactFailed,
}
