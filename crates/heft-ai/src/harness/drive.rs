//! The driver's side of agent turns: start the agent with the conversation's session, feed its output
//! into the same event path as the engine's (`Driver::on_event` / `on_done`), keep the conversation.

use super::{Out, Tree, Turn};
use crate::backend::Via;
use crate::engine::{Driver, Msg, Running};
use crate::transcript::Reducer;
use dsh_qjs::{Event, Timed, TurnOutcome};
use std::sync::Arc;
use std::time::Instant;

pub struct AgentTurn {
    pub via: Via,
    pub tree: Arc<Tree>,
    /// What the chat showed this turn, kept with the conversation at the end.
    pub events: Vec<Event>,
    /// The message as sent (with the language note).
    pub sent: String,
    /// The agent's session (known after its first line; the conversation's id).
    pub session: Option<String>,
}

impl Driver {
    pub fn agent_turn(&mut self, via: Via, prompt: String) {
        let chat = self.inner.chat.read().clone();
        let Some(h) = chat.harness(via).cloned() else {
            self.fail_now(&format!("{} is not installed on this computer", via.label()));
            return;
        };
        if !h.supported {
            self.fail_now(&heft_i18n::tf("agent-unsupported", &[("agent", heft_i18n::Arg::Str(via.label()))]));
            return;
        }
        if h.signed_in == Some(false) {
            self.fail_now(&format!("{} is not signed in: run it once and sign in", via.label()));
            return;
        }
        if self.bridge.is_none() {
            match super::bridge::start(&self.inner) {
                Ok(b) => self.bridge = Some(b),
                Err(e) => {
                    self.fail_now(&format!("Heft's tools could not be offered to {}: {e}", via.label()));
                    return;
                }
            }
        }
        let bridge = self.bridge.as_ref().expect("bridge started");
        let model = chat.agent_model_for(via);
        let sent = crate::lang::mark(&prompt);
        let resume = chat.session.clone().filter(|_| chat.chat_via == Some(via));
        let exe = std::env::current_exe().map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
        let shown_model = if model.is_empty() { "default".to_string() } else { model.clone() };
        let turn = Turn {
            model,
            resume,
            prompt: sent.clone(),
            system: super::prompt::system(&shown_model),
            exe,
            addr: bridge.addr.clone(),
            token: bridge.fresh_token(),
            mcp_config: super::run_dir().join("mcp.json"),
            prompt_file: super::run_dir().join("system.md"),
        };
        self.seq += 1;
        let seq = self.seq;
        let tx = self.tx.clone();
        let tree = match super::run(&h, turn, move |o, at| {
            let _ = tx.send(Msg::Agent(seq, o, at));
        }) {
            Ok(t) => t,
            Err(e) => {
                self.fail_now(&e);
                return;
            }
        };
        eprintln!("heft-ai: {} turn started", via.label());
        let session = chat.session.clone().filter(|_| chat.chat_via == Some(via));
        // No compaction meter for an agent: its context is its own business.
        let red = Reducer::new(self.turn_no, u64::MAX);
        self.turn = Some(Running {
            seq,
            session: session.clone().unwrap_or_default(),
            started: Instant::now(),
            stop_requested: false,
            red,
            agent: Some(AgentTurn { via, tree, events: Vec::new(), sent, session }),
        });
        self.inner.chat_edit(|c| {
            c.chat_via = Some(via);
            c.context = 0.;
        });
        self.mark_working();
    }

    pub fn on_agent(&mut self, seq: u64, out: Out, at: u64) {
        match out {
            Out::Ev(event) => self.on_event(seq, Timed { at_ms: at, event }),
            Out::Session(id) => {
                let Some(a) = self.turn.as_mut().filter(|t| t.seq == seq).and_then(|t| t.agent.as_mut()) else { return };
                if a.session.is_none() {
                    a.session = Some(id.clone());
                    self.inner.chat_edit(|c| c.session = Some(id.clone()));
                    self.prefs.last_session = Some(id);
                    self.prefs.save();
                }
            }
            Out::Model(m) => {
                if self.turn.as_ref().is_some_and(|t| t.seq == seq) {
                    self.inner.chat_edit(|c| c.agent_model = Some(m));
                }
            }
            Out::End(error) => {
                let ms = self.turn.as_ref().map_or(0, |t| t.started.elapsed().as_millis() as u64);
                let reason = if error.is_some() { "error" } else { "completed" }.to_string();
                self.on_done(seq, Ok(TurnOutcome { reason, error, turn: None, ms }));
            }
        }
    }

    /// The turn is over: keep it with the conversation (the agent keeps its own side).
    pub fn agent_done(&mut self, a: AgentTurn, reason: &str, error: Option<&str>) {
        let Some(id) = a.session else { return };
        let mut events = Vec::with_capacity(a.events.len() + 3);
        events.push(Event::TurnStart {});
        events.push(Event::User { text: a.sent });
        events.extend(a.events.into_iter().filter(|e| !matches!(e, Event::TextDelta { .. } | Event::ReasoningDelta { .. })));
        events.push(Event::TurnEnd { reason: reason.to_string(), error: error.map(str::to_string) });
        super::chats::append(&id, a.via, &events);
    }
}
