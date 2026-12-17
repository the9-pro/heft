//! Engine events (live turns and restored history) to chat items.

use crate::{ChatItem, ChatState, ErrorKind, ItemKind, Note, ToolCall};
use dsh_qjs::Event;
use std::collections::HashMap;
use std::sync::Arc;

/// Heft's own tools reach the model as `mcp__heft__<name>`.
const PREFIX: &str = "mcp__heft__";

/// Tools whose calls are not worth a line: `status` already shows in the toolbar chip.
const QUIET: &[&str] = &["status"];

pub fn short_name(name: &str) -> String {
    name.strip_prefix(PREFIX).unwrap_or(name).to_string()
}

/// Folds events into `ChatState::items`. One per turn (and one per restored history).
pub struct Reducer {
    pub turn: u64,
    step: u32,
    /// Index of the text item still receiving deltas.
    text: Option<usize>,
    /// Index of the thinking item still receiving deltas, and when it started.
    thinking: Option<(usize, u64)>,
    step_thought: bool,
    tools: HashMap<String, (usize, u64)>,
    /// User messages already shown (sent by us); their echo from the engine is skipped.
    pub echoes: Vec<String>,
    pub tool_calls: u32,
    pub last_tool: Option<String>,
    /// Tokens at which the engine compacts by itself, for `ChatState::context`.
    pub budget: u64,
}

/// `ChatState::context` for a request of `tokens` prompt tokens.
pub fn share(tokens: u64, budget: u64) -> f32 {
    (tokens as f64 / budget.max(1) as f64).min(1.) as f32
}

impl Reducer {
    pub fn new(turn: u64, budget: u64) -> Reducer {
        Reducer { turn, step: 0, text: None, thinking: None, step_thought: false, tools: HashMap::new(), echoes: Vec::new(), tool_calls: 0, last_tool: None, budget }
    }

    fn push(&self, c: &mut ChatState, id: &mut u64, kind: ItemKind) -> usize {
        *id += 1;
        c.items.push(Arc::new(ChatItem { id: *id, turn: self.turn, kind }));
        c.items.len() - 1
    }

    fn edit(c: &mut ChatState, ix: usize, f: impl FnOnce(&mut ItemKind)) {
        if let Some(it) = c.items.get_mut(ix) {
            f(&mut Arc::make_mut(it).kind);
        }
    }

    fn close_thinking(&mut self, c: &mut ChatState, at: Option<u64>) {
        if let Some((ix, t0)) = self.thinking.take() {
            Self::edit(c, ix, |k| {
                if let ItemKind::Thinking { ms, streaming, .. } = k {
                    *streaming = false;
                    *ms = at.map(|a| a.saturating_sub(t0));
                }
            });
        }
    }

    fn close_text(&mut self, c: &mut ChatState) {
        if let Some(ix) = self.text.take() {
            Self::edit(c, ix, |k| {
                if let ItemKind::Text { streaming, .. } = k {
                    *streaming = false;
                }
            });
        }
    }

    /// `at`: ms since the prompt (None for history). `look_image` finds the picture a `look` result names.
    pub fn apply(&mut self, c: &mut ChatState, id: &mut u64, ev: &Event, at: Option<u64>, look_image: &dyn Fn(&str) -> Option<Arc<Vec<u8>>>) {
        match ev {
            Event::TurnStart {} => {}
            Event::StepStart {} => {
                self.close_text(c);
                self.step += 1;
                self.step_thought = false;
            }
            Event::User { text } => {
                if let Some(i) = self.echoes.iter().position(|e| e == text) {
                    self.echoes.remove(i);
                } else {
                    self.push(c, id, ItemKind::User(crate::lang::strip(text).to_string()));
                }
            }
            Event::ReasoningDelta { text } => {
                if self.thinking.is_none() {
                    let ix = self.push(c, id, ItemKind::Thinking { text: String::new(), ms: None, streaming: true });
                    self.thinking = Some((ix, at.unwrap_or(0)));
                    self.step_thought = true;
                }
                let ix = self.thinking.unwrap().0;
                Self::edit(c, ix, |k| {
                    if let ItemKind::Thinking { text: t, .. } = k {
                        t.push_str(text);
                    }
                });
            }
            Event::TextDelta { text } => {
                self.close_thinking(c, at);
                if text.is_empty() {
                    return;
                }
                let ix = match self.text {
                    Some(ix) => ix,
                    None => {
                        let ix = self.push(c, id, ItemKind::Text { text: String::new(), streaming: true });
                        self.text = Some(ix);
                        ix
                    }
                };
                Self::edit(c, ix, |k| {
                    if let ItemKind::Text { text: t, .. } = k {
                        t.push_str(text);
                    }
                });
            }
            Event::Assistant { text, reasoning, usage, .. } => {
                self.close_thinking(c, at);
                if let Some(r) = reasoning.as_ref().filter(|r| !r.trim().is_empty() && !self.step_thought) {
                    self.push(c, id, ItemKind::Thinking { text: r.clone(), ms: None, streaming: false });
                    self.step_thought = true;
                }
                match self.text.take() {
                    Some(ix) => Self::edit(c, ix, |k| {
                        if let ItemKind::Text { text: t, streaming } = k {
                            if !text.is_empty() {
                                *t = text.clone();
                            }
                            *streaming = false;
                        }
                    }),
                    None if !text.trim().is_empty() => {
                        self.push(c, id, ItemKind::Text { text: text.clone(), streaming: false });
                    }
                    None => {}
                }
                // The prompt side of the request: `input` is only the uncached part, cache reads are the rest.
                if let Some(u) = usage {
                    c.context = share(u.total.saturating_sub(u.output), self.budget);
                }
            }
            Event::ToolCall { id: call, name, args } => {
                self.close_thinking(c, at);
                self.close_text(c);
                let short = short_name(name);
                self.tool_calls += 1;
                self.last_tool = Some(short.clone());
                if QUIET.contains(&short.as_str()) {
                    return;
                }
                let ix = self.push(
                    c,
                    id,
                    ItemKind::Tool(ToolCall { call_id: call.clone(), name: short, args: args.clone(), result: None, failed: false, ms: None, step: self.step, image: None }),
                );
                self.tools.insert(call.clone(), (ix, at.unwrap_or(0)));
            }
            Event::ToolResult { id: call, output, is_error, .. } => {
                let Some((ix, t0)) = self.tools.remove(call) else { return };
                let image = look_image(output);
                Self::edit(c, ix, |k| {
                    if let ItemKind::Tool(t) = k {
                        t.result = Some(output.clone());
                        t.failed = *is_error;
                        t.ms = at.map(|a| a.saturating_sub(t0));
                        if t.name == "look" {
                            t.image = image;
                        }
                    }
                });
            }
            Event::Compaction { phase } => {
                let find = |c: &ChatState, n: Note| c.items.iter().rposition(|i| i.turn == self.turn && matches!(i.kind, ItemKind::Note(m) if m == n));
                // "start", then "end" or "failed". A failed compaction is retried at the next step: one note for the retries.
                let (from, to) = match phase.as_str() {
                    "end" => (Note::Compacting, Note::Compacted),
                    "failed" => (Note::Compacting, Note::CompactFailed),
                    _ => (Note::CompactFailed, Note::Compacting),
                };
                match find(c, from) {
                    Some(ix) => Self::edit(c, ix, |k| *k = ItemKind::Note(to)),
                    None => {
                        self.push(c, id, ItemKind::Note(to));
                    }
                }
            }
            Event::TurnEnd { reason, error } => self.end(c, id, reason, error.as_deref(), false),
            Event::Raw { .. } => {}
        }
    }

    /// Close everything still open. `stopped`: the person pressed Stop.
    pub fn end(&mut self, c: &mut ChatState, id: &mut u64, reason: &str, error: Option<&str>, stopped: bool) {
        self.close_thinking(c, None);
        self.close_text(c);
        for (_, (ix, _)) in self.tools.drain() {
            Self::edit(c, ix, |k| {
                if let ItemKind::Tool(t) = k {
                    if t.result.is_none() {
                        t.failed = true;
                        t.result = Some(String::new());
                    }
                }
            });
        }
        let stopped = stopped || matches!(reason, "cancelled" | "canceled" | "aborted" | "interrupted");
        if stopped {
            if !matches!(c.items.last().map(|i| &i.kind), Some(ItemKind::Note(Note::Stopped))) {
                self.push(c, id, ItemKind::Note(Note::Stopped));
            }
        } else if let Some(e) = error.filter(|e| !e.is_empty()).or((reason == "error").then_some("the turn failed")) {
            self.push(c, id, ItemKind::Error { kind: classify(e), text: e.to_string() });
        }
    }
}

/// What kind of failure an engine error message describes.
pub fn classify(msg: &str) -> ErrorKind {
    let m = msg.to_ascii_lowercase();
    let any = |ws: &[&str]| ws.iter().any(|w| m.contains(w));
    if any(&["api key", "apikey", "api_key", "401", "unauthorized", "authentication", "credential", "invalid key", "no key"]) {
        ErrorKind::NoKey
    } else if any(&["fetch failed", "network", "timed out", "timeout", "dns", "connect", "tls", "http ", "429", "500", "502", "503", "504", "rate limit", "overloaded", "insufficient balance", "402"]) {
        ErrorKind::Network
    } else {
        ErrorKind::Other
    }
}

/// A restored conversation: turns split on user messages.
pub fn from_history(events: &[Event], budget: u64, look_image: &dyn Fn(&str) -> Option<Arc<Vec<u8>>>) -> ChatState {
    let mut c = ChatState::default();
    let mut id = 0;
    let mut r = Reducer::new(0, budget);
    for ev in events {
        if matches!(ev, Event::TurnStart {}) {
            r = Reducer::new(r.turn + 1, budget);
        }
        if let Event::TurnEnd { reason, error } = ev {
            // A stop in the past needs no note; failures do.
            let reason = if matches!(reason.as_str(), "cancelled" | "canceled" | "aborted" | "interrupted") { "completed" } else { reason };
            r.end(&mut c, &mut id, reason, error.as_deref(), false);
            continue;
        }
        r.apply(&mut c, &mut id, ev, None, look_image);
    }
    r.end(&mut c, &mut id, "completed", None, false);
    c
}
