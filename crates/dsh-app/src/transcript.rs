//! Engine events (live turns and restored history) to chat items.

use crate::{ChatItem, ErrorKind, ItemKind, Note, ToolCall};
use dsh_qjs::Event;
use std::collections::HashMap;
use std::sync::Arc;

/// Where a transcript lives: the app's chat state.
pub trait Log {
    fn items(&self) -> &Vec<Arc<ChatItem>>;
    fn items_mut(&mut self) -> &mut Vec<Arc<ChatItem>>;
    /// How full the conversation is, 0..1 (`share`).
    fn set_context(&mut self, share: f32);
}

/// What differs between apps.
pub struct Style {
    /// The app's tools reach the model as `<prefix><name>` (`mcp__<app>__`); items keep the bare name.
    pub prefix: &'static str,
    /// Tools whose calls are not worth an item.
    pub quiet: &'static [&'static str],
    /// The tool whose result names a picture (found by the `image` argument of `apply`).
    pub image_tool: Option<&'static str>,
    /// A message the app sent, as the person wrote it (the app may add notes for the model).
    pub strip: fn(&str) -> &str,
}

impl Style {
    pub fn short_name(&self, name: &str) -> String {
        name.strip_prefix(self.prefix).unwrap_or(name).to_string()
    }
}

/// Folds events into a `Log`. One per turn (and one per restored history).
pub struct Reducer {
    style: &'static Style,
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
    /// Tokens at which the engine compacts by itself, for the context share.
    pub budget: u64,
}

/// The context share for a request of `tokens` prompt tokens.
pub fn share(tokens: u64, budget: u64) -> f32 {
    (tokens as f64 / budget.max(1) as f64).min(1.) as f32
}

impl Reducer {
    pub fn new(style: &'static Style, turn: u64, budget: u64) -> Reducer {
        Reducer { style, turn, step: 0, text: None, thinking: None, step_thought: false, tools: HashMap::new(), echoes: Vec::new(), tool_calls: 0, last_tool: None, budget }
    }

    fn push(&self, c: &mut impl Log, id: &mut u64, kind: ItemKind) -> usize {
        *id += 1;
        let items = c.items_mut();
        items.push(Arc::new(ChatItem { id: *id, turn: self.turn, kind }));
        items.len() - 1
    }

    fn edit(c: &mut impl Log, ix: usize, f: impl FnOnce(&mut ItemKind)) {
        if let Some(it) = c.items_mut().get_mut(ix) {
            f(&mut Arc::make_mut(it).kind);
        }
    }

    fn close_thinking(&mut self, c: &mut impl Log, at: Option<u64>) {
        if let Some((ix, t0)) = self.thinking.take() {
            Self::edit(c, ix, |k| {
                if let ItemKind::Thinking { ms, streaming, .. } = k {
                    *streaming = false;
                    *ms = at.map(|a| a.saturating_sub(t0));
                }
            });
        }
    }

    fn close_text(&mut self, c: &mut impl Log) {
        if let Some(ix) = self.text.take() {
            Self::edit(c, ix, |k| {
                if let ItemKind::Text { streaming, .. } = k {
                    *streaming = false;
                }
            });
        }
    }

    /// `at`: ms since the prompt (None for history). `image` finds the picture a result of `Style::image_tool` names.
    pub fn apply(&mut self, c: &mut impl Log, id: &mut u64, ev: &Event, at: Option<u64>, image: &dyn Fn(&str) -> Option<Arc<Vec<u8>>>) {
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
                    self.push(c, id, ItemKind::User((self.style.strip)(text).to_string()));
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
                    c.set_context(share(u.total.saturating_sub(u.output), self.budget));
                }
            }
            Event::ToolCall { id: call, name, args } => {
                self.close_thinking(c, at);
                self.close_text(c);
                let short = self.style.short_name(name);
                self.tool_calls += 1;
                self.last_tool = Some(short.clone());
                if self.style.quiet.contains(&short.as_str()) {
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
                let picture = image(output);
                let image_tool = self.style.image_tool;
                Self::edit(c, ix, |k| {
                    if let ItemKind::Tool(t) = k {
                        t.result = Some(output.clone());
                        t.failed = *is_error;
                        t.ms = at.map(|a| a.saturating_sub(t0));
                        if Some(t.name.as_str()) == image_tool {
                            t.image = picture;
                        }
                    }
                });
            }
            Event::Compaction { phase } => {
                let turn = self.turn;
                // "start", then "end" or "failed". A failed compaction is retried at the next step: one note for the retries.
                let (from, to) = match phase.as_str() {
                    "end" => (Note::Compacting, Note::Compacted),
                    "failed" => (Note::Compacting, Note::CompactFailed),
                    _ => (Note::CompactFailed, Note::Compacting),
                };
                match c.items().iter().rposition(|i| i.turn == turn && matches!(i.kind, ItemKind::Note(m) if m == from)) {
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
    pub fn end(&mut self, c: &mut impl Log, id: &mut u64, reason: &str, error: Option<&str>, stopped: bool) {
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
            if !matches!(c.items().last().map(|i| &i.kind), Some(ItemKind::Note(Note::Stopped))) {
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
    // Whole numbers only: "65000 tokens" is not a 500.
    let code = |cs: &[&str]| m.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| cs.contains(&w));
    if code(&["401"]) || any(&["api key", "apikey", "api_key", "unauthorized", "authentication", "credential", "invalid key", "no key"]) {
        ErrorKind::NoKey
    } else if code(&["402", "429", "500", "502", "503", "504"])
        || any(&["fetch failed", "network", "timed out", "timeout", "dns", "connect", "tls", "http ", "rate limit", "overloaded", "insufficient balance"])
    {
        ErrorKind::Network
    } else {
        ErrorKind::Other
    }
}

/// A restored conversation: turns split on user messages.
pub fn from_history<L: Log + Default>(style: &'static Style, events: &[Event], budget: u64, image: &dyn Fn(&str) -> Option<Arc<Vec<u8>>>) -> L {
    let mut c = L::default();
    let mut id = 0;
    let mut r = Reducer::new(style, 0, budget);
    for ev in events {
        if matches!(ev, Event::TurnStart {}) {
            r = Reducer::new(style, r.turn + 1, budget);
        }
        if let Event::TurnEnd { reason, error } = ev {
            // A stop in the past needs no note; failures do.
            let reason = if matches!(reason.as_str(), "cancelled" | "canceled" | "aborted" | "interrupted") { "completed" } else { reason };
            r.end(&mut c, &mut id, reason, error.as_deref(), false);
            continue;
        }
        r.apply(&mut c, &mut id, ev, None, image);
    }
    r.end(&mut c, &mut id, "completed", None, false);
    c
}
