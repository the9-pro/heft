//! The driver's side of agent turns: start the agent with the conversation's session, feed its output
//! into the same event path as the engine's (`Driver::on_event` / `on_done`), keep the conversation.

use super::{Out, Tree};
use crate::backend::Via;
use crate::engine::{Driver, Msg, Running};
use crate::{ChatItem, ErrorKind, ItemKind, transcript};
use dsh_agents::{Turn, chats};
use dsh_qjs::{Event, Timed, TurnOutcome};
use std::sync::Arc;
use std::time::Instant;

pub struct AgentTurn {
    pub via: Via,
    pub tree: Arc<Tree>,
    /// The message as the person wrote it, and as sent (with the language note).
    prompt: String,
    sent: String,
    /// The agent's session (known after its first line; the conversation's id).
    session: Option<String>,
    /// `session` was given to the agent to go on with.
    resumed: bool,
    /// The conversation goes on in a new session instead of this one, which the agent lost.
    replaces: Option<String>,
    /// The question is kept with the conversation (done at the agent's first word).
    opened: bool,
    /// Streamed text whose complete message has not come yet.
    half: String,
}

impl AgentTurn {
    /// Keep events with the conversation as they come: closing the app mid-turn loses nothing complete.
    fn keep(&mut self, events: impl IntoIterator<Item = Event>) {
        let Some(id) = &self.session else { return };
        let mut all = Vec::new();
        if !std::mem::replace(&mut self.opened, true) {
            all.extend([Event::TurnStart {}, Event::User { text: self.sent.clone() }]);
        }
        all.extend(events);
        if !all.is_empty() {
            chats::append(super::app(), id, self.via, &all);
        }
    }

    /// The text cut off before its complete message, as the chat still shows it.
    fn half(&mut self) -> Option<Event> {
        let text = std::mem::take(&mut self.half);
        (!text.trim().is_empty()).then_some(Event::Assistant { text, reasoning: None, tool_calls: Vec::new(), usage: None })
    }

    pub fn record(&mut self, ev: &Event) {
        match ev {
            Event::TextDelta { text } => self.half.push_str(text),
            Event::ReasoningDelta { .. } => {}
            Event::Assistant { .. } => {
                self.half.clear();
                self.keep([ev.clone()]);
            }
            _ => {
                let half = self.half();
                self.keep(half.into_iter().chain([ev.clone()]));
            }
        }
    }
}

/// What was said so far, for an agent that lost its own record: the latest messages, shortened.
fn recap(items: &[Arc<ChatItem>]) -> String {
    let before = items.iter().rposition(|i| matches!(i.kind, ItemKind::User(_))).unwrap_or(0);
    let mut room = 12_000usize;
    let mut said = Vec::new();
    for i in items[..before].iter().rev() {
        let (who, text) = match &i.kind {
            ItemKind::User(t) => ("The person", t),
            ItemKind::Text { text, .. } => ("You", text),
            _ => continue,
        };
        let short: String = text.chars().take(2_000).collect();
        let Some(left) = room.checked_sub(short.len()) else { break };
        room = left;
        said.push(format!("{who}: {short}"));
    }
    if said.is_empty() {
        return String::new();
    }
    said.reverse();
    format!(
        "(Heft: your own record of this conversation is gone. Its latest messages, shortened; look things up again \
         with the tools when details matter.\n\n{}\n\nEnd of the earlier messages, the new one follows.)\n\n",
        said.join("\n\n")
    )
}

impl Driver {
    pub fn agent_turn(&mut self, via: Via, prompt: String) {
        let (problem, resume) = {
            let c = self.inner.chat.read();
            (c.agent_problem(via), c.session.clone().filter(|_| c.chat_via == Some(via)))
        };
        let started = match problem {
            Some(p) => Err(p),
            None => self.launch(via, prompt.clone(), resume, None),
        };
        if let Err(e) = started {
            // Installed, signed in or moved to another folder since the last look?
            if !self.hold(&prompt) {
                self.fail_with(ErrorKind::Other, &e);
                self.unsent = Some(self.item_id);
            }
        }
    }

    /// Start the agent. `resume`: the session to go on with; `replaces`: the one it lost instead.
    fn launch(&mut self, via: Via, prompt: String, resume: Option<String>, replaces: Option<String>) -> Result<(), String> {
        let chat = self.inner.chat.read().clone();
        let h = chat.harness(via).ok_or("the agent is gone")?;
        if self.bridge.is_none() {
            let b = super::start_bridge(&self.inner).map_err(|e| format!("Heft's tools could not be offered to {}: {e}", via.label()))?;
            self.bridge = Some(b);
        }
        let bridge = self.bridge.as_ref().expect("bridge started");
        let model = chat.agent_model_for(via);
        let sent = crate::lang::mark(&prompt, self.inner.scan.read().root.as_deref());
        let earlier = if replaces.is_some() { recap(&chat.items) } else { String::new() };
        let shown_model = if model.is_empty() { "default".to_string() } else { model.clone() };
        let turn = Turn {
            model,
            resume: resume.clone(),
            prompt: format!("{earlier}{sent}"),
            system: super::prompt::system(&shown_model),
            addr: bridge.addr.clone(),
            token: bridge.fresh_token(),
        };
        self.seq += 1;
        let seq = self.seq;
        let tx = self.tx.clone();
        let tree = dsh_agents::run(super::app(), h, turn, move |o, at| {
            let _ = tx.send(Msg::Agent(seq, o, at));
        })?;
        eprintln!("heft-ai: {} turn started", via.label());
        // No compaction meter for an agent: its context is its own business.
        let red = transcript::reducer(self.turn_no, u64::MAX);
        self.turn = Some(Running {
            seq,
            session: resume.clone().unwrap_or_default(),
            started: Instant::now(),
            stop_requested: false,
            red,
            agent: Some(AgentTurn { via, tree, prompt, sent, resumed: resume.is_some(), session: resume, replaces, opened: false, half: String::new() }),
        });
        self.inner.chat_edit(|c| {
            c.chat_via = Some(via);
            c.context = 0.;
        });
        self.mark_working();
        Ok(())
    }

    /// The agent no longer has the conversation's session (its own cleanup, another config folder): the same
    /// question once more in a new session, with a recap. False: the turn ended for another reason.
    fn start_over(&mut self, seq: u64, error: &str) -> bool {
        if !chats::session_lost(error) {
            return false;
        }
        let Some(t) = self.turn.take_if(|t| t.seq == seq && !t.stop_requested && t.agent.as_ref().is_some_and(|a| a.resumed && !a.opened)) else { return false };
        let a = t.agent.as_ref().expect("checked");
        eprintln!("heft-ai: {} no longer has this conversation, starting a new session for it", a.via.label());
        let (via, prompt, old) = (a.via, a.prompt.clone(), a.session.clone());
        if self.launch(via, prompt, None, old).is_err() {
            // Ends with the agent's error.
            self.turn = Some(t);
            return false;
        }
        true
    }

    fn on_session(&mut self, seq: u64, id: String) {
        let Some(a) = self.turn.as_mut().filter(|t| t.seq == seq).and_then(|t| t.agent.as_mut()) else { return };
        if a.session.is_some() {
            return a.keep([]);
        }
        let old = a.replaces.take();
        if let Some(old) = &old {
            chats::change_id(super::app(), old, &id);
        }
        a.session = Some(id.clone());
        a.keep([]);
        for h in self.prefs.hidden.iter_mut().filter(|h| Some(h.as_str()) == old.as_deref()) {
            *h = id.clone();
        }
        self.inner.chat_edit(|c| c.session = Some(id.clone()));
        self.remember(Some(id));
    }

    pub fn on_agent(&mut self, seq: u64, out: Out, at: u64) {
        match out {
            Out::Ev(event) => self.on_event(seq, Timed { at_ms: at, event }),
            Out::Session(id) => self.on_session(seq, id),
            Out::Model(m) => {
                if self.turn.as_ref().is_some_and(|t| t.seq == seq) {
                    self.inner.chat_edit(|c| c.agent_model = Some(m));
                }
            }
            Out::End(error) => {
                if error.as_ref().is_some_and(|e| self.start_over(seq, e)) {
                    return;
                }
                let ms = self.turn.as_ref().map_or(0, |t| t.started.elapsed().as_millis() as u64);
                let reason = if error.is_some() { "error" } else { "completed" }.to_string();
                self.on_done(seq, Ok(TurnOutcome { reason, error, turn: None, ms }));
            }
        }
    }

    /// The turn is over: its end goes to the conversation too (the agent keeps its own side).
    pub fn agent_done(&mut self, mut a: AgentTurn, reason: &str, error: Option<&str>) {
        let half = a.half();
        a.keep(half.into_iter().chain([Event::TurnEnd { reason: reason.to_string(), error: error.map(str::to_string) }]));
    }
}
