//! Looking for the agents: at start, and again when the answer may have changed since (one was installed,
//! signed in, or updated itself to another folder): the settings opened, an agent that cannot run was
//! chosen, or a question is about to fail for lack of one. That question waits for the answer (`hold`)
//! and goes out once more, whatever the answer is.

use super::detect;
use crate::backend::{Harness, Via};
use crate::engine::{Cmd, Driver, Msg};
use crate::{ItemKind, Note};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Opening the settings again this soon does not look again: every look starts several processes.
const AGAIN: Duration = Duration::from_secs(10);

#[derive(Default)]
pub struct Looking {
    running: bool,
    ended: Option<Instant>,
    /// The question waiting for the answer (shown in the chat already).
    held: Option<String>,
    /// The held question goes out now: nothing more to wait for.
    answered: bool,
}

impl Looking {
    pub fn holds(&self) -> bool {
        self.held.is_some()
    }

    pub fn held(&self) -> Option<String> {
        self.held.clone()
    }
}

impl Driver {
    /// On a thread, one at a time: a few short commands (`Msg::Detected` brings the answer).
    pub fn look_for_agents(&mut self) {
        if std::mem::replace(&mut self.looking.running, true) {
            return;
        }
        let tx = self.tx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(Msg::Detected(detect::detect(super::app())));
        });
    }

    pub fn look_again(&mut self) {
        if self.looking.ended.is_none_or(|t| t.elapsed() > AGAIN) {
            self.look_for_agents();
        }
    }

    /// The question cannot go to an agent as things stood at the last look: look again before saying so.
    /// False: that was just done.
    pub fn hold(&mut self, prompt: &str) -> bool {
        if self.looking.answered {
            return false;
        }
        self.looking.held = Some(prompt.to_string());
        self.look_for_agents();
        self.mark_working();
        true
    }

    fn unhold(&mut self) -> Option<String> {
        let prompt = self.looking.held.take()?;
        self.inner.run.lock().working = false;
        self.inner.chat_edit(|c| c.working = false);
        self.inner.refresh_status();
        Some(prompt)
    }

    /// Stop pressed while a question is held or waits for the start: as in a turn, the queue stays until
    /// "Send".
    pub fn drop_held(&mut self) {
        self.unhold();
        self.pending.retain(|c| !matches!(c, Cmd::Ask(_)));
        self.item_id += 1;
        let (id, turn) = (self.item_id, self.turn_no);
        self.inner.chat_edit(|c| {
            c.items.push(Arc::new(crate::ChatItem { id, turn, kind: ItemKind::Note(Note::Stopped) }));
            c.queue_held = !c.queue.is_empty();
        });
    }

    pub fn on_detected(&mut self, found: Vec<Harness>) {
        for h in &found {
            eprintln!("heft-ai: found {} {} at {} (signed in: {:?})", h.via.label(), h.version, h.exe.display(), h.signed_in);
        }
        self.looking.running = false;
        self.looking.ended = Some(Instant::now());
        self.detected = true;
        // Lists not kept for this version are asked for in the background; the fallback shows meanwhile.
        let stale: Vec<Via> = found.iter().filter(|h| h.supported && !h.models_fresh).map(|h| h.via).collect();
        self.inner.chat_edit(|c| {
            c.harnesses = found;
            c.detecting = false;
        });
        for v in stale {
            self.ask_models(v);
        }
        let nothing_ran = self.inner.chat.read().via.is_none();
        self.refresh_via();
        if let Some(prompt) = self.unhold() {
            self.looking.answered = true;
            self.start_turn(prompt);
            self.looking.answered = false;
        } else if nothing_ran {
            self.send_waiting();
        }
        self.flush_pending();
    }

    /// The question that was answered with "a key is needed" goes out if an agent can take it now.
    pub fn send_waiting(&mut self) {
        let agent = matches!(self.inner.chat.read().via, Some(Via::Claude | Via::Codex));
        if agent {
            self.resend_waiting();
        }
    }
}
