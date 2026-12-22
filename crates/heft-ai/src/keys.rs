//! The driver's side of API keys: saving, checking and removing the selected provider's key, what the chat
//! shows of it, and what could not be written to the disk yet.

use crate::engine::{Driver, KEY_REF, Msg, first_line};
use crate::{ApiConf, ApiProvider, KeyCheck, KeyState, NO_KEY_HINT};
use dsh_app::providers::NO_KEY;
use heft_i18n::{Arg, t, tf};
use serde_json::json;

/// A DeepSeek key for this run and later ones (development). DEEPSEEK_API_KEY is left alone: people set it
/// for other tools, and it must not spend that account's money or replace the key typed in Heft.
fn env_key() -> Option<String> {
    std::env::var("HEFT_DEEPSEEK_KEY").ok().map(|k| k.trim().to_string()).filter(|k| !k.is_empty())
}

fn last4(k: &str) -> String {
    let c: Vec<char> = k.chars().collect();
    if c.len() < 8 { String::new() } else { c[c.len() - 4..].iter().collect() }
}

/// A question can go to `api`: a server of the person's own has no address or model until they are typed.
pub fn reachable(api: &ApiConf) -> bool {
    api.provider == ApiProvider::DeepSeek || dsh_app::providers::profile(api).is_some()
}

impl Driver {
    /// The selected provider's credential reference.
    fn key_ref(&self) -> &'static str {
        self.inner.chat.read().api.provider.info().key_ref
    }

    pub fn store_env_key(&mut self) {
        let Some(k) = env_key() else { return };
        if self.engine().rpc("credentials/set", json!({ "ref": KEY_REF, "value": k })).wait().is_ok() {
            self.set_hint(KEY_REF, last4(&k));
        }
    }

    pub fn set_key(&mut self, key: String) {
        let api = self.inner.chat.read().api.clone();
        let own_server = api.provider == ApiProvider::Custom;
        let key = match key.is_empty() {
            true if own_server => NO_KEY.to_string(),
            true => return,
            false => key,
        };
        let r = self.key_ref();
        self.key_seq += 1;
        match self.engine().rpc("credentials/set", json!({ "ref": r, "value": key })).wait() {
            Ok(_) => {
                self.set_hint(r, if key == NO_KEY { NO_KEY_HINT.into() } else { last4(&key) });
                self.load_models();
                self.inner.run.lock().error = None;
                // An address saved before such ones were refused.
                let bad = own_server && !api.base().is_empty() && !dsh_qjs::endpoint_ok(&api.base());
                self.inner.chat_edit(|c| {
                    c.keys_saved += 1;
                    c.key_error = bad.then(|| t("settings-api-base-bad").into());
                    c.key_check = if bad { KeyCheck::None } else { KeyCheck::Checking };
                });
                if !bad {
                    let (tx, seq) = (self.tx.clone(), self.key_seq);
                    std::thread::spawn(move || {
                        let r = crate::api::check(&api, &key);
                        let ok = matches!(r, KeyCheck::Ok(_));
                        let _ = tx.send(Msg::KeyChecked(seq, r));
                        // A working key: the provider's model list for the model field.
                        if ok {
                            let _ = tx.send(Msg::ApiModels(api.provider, crate::api::models(&api, &key)));
                        }
                    });
                }
            }
            Err(e) => {
                let e = first_line(&e).replace(&key, "…");
                eprintln!("heft-ai: storing the key failed: {e}");
                self.inner.chat_edit(|c| {
                    c.key_check = KeyCheck::None;
                    c.key_error = Some(tf("settings-key-not-stored", &[("error", Arg::Str(&e))]));
                });
            }
        }
        self.refresh_key();
    }

    pub fn clear_key(&mut self) {
        let r = self.key_ref();
        self.key_seq += 1;
        let _ = self.engine().rpc("credentials/unset", json!({ "ref": r })).wait();
        self.set_hint(r, String::new());
        self.inner.chat_edit(|c| {
            c.key_check = KeyCheck::None;
            c.key_error = None;
        });
        self.refresh_key();
        self.load_models();
    }

    pub fn key_checked(&mut self, seq: u64, r: KeyCheck) {
        if seq != self.key_seq {
            return;
        }
        // The question that waited for the key goes out unless the provider refused the key.
        let go = r != KeyCheck::Rejected && reachable(&self.inner.chat.read().api);
        self.inner.chat_edit(|c| c.key_check = r);
        if go {
            self.resend_waiting();
        }
    }

    pub fn refresh_key(&mut self) {
        let r = self.key_ref();
        let configured = self
            .engine()
            .rpc("credentials/describe", json!({ "refs": [r] }))
            .wait()
            .map(|v| v[r]["configured"].as_bool() == Some(true))
            .unwrap_or(false);
        let hint = if r == KEY_REF { self.prefs.key_hint.clone() } else { self.prefs.key_hints.get(r).cloned().unwrap_or_default() };
        let unreadable = !configured && self.engine().keys_unreadable();
        self.inner.chat_edit(|c| {
            c.key = if configured { KeyState::Present { hint } } else { KeyState::Missing };
            if unreadable && c.key_error.is_none() {
                c.key_error = Some(t("settings-key-unreadable").into());
            }
        });
        self.refresh_via();
    }

    fn set_hint(&mut self, key_ref: &str, hint: String) {
        if key_ref == KEY_REF {
            self.prefs.key_hint = hint;
        } else if hint.is_empty() {
            self.prefs.key_hints.remove(key_ref);
        } else {
            self.prefs.key_hints.insert(key_ref.to_string(), hint);
        }
        self.prefs.save();
    }

    /// Say it while something of the engine's (a key, a conversation) could not be written to the disk.
    pub fn show_unsaved(&mut self) {
        let Some(now) = self.engine.as_ref().map(|e| (e.save_error(), e.keys_unsaved())) else { return };
        if now == self.unsaved {
            return;
        }
        let line = |key, e: &Option<String>| e.as_ref().map(|e| tf(key, &[("error", Arg::Str(e))]));
        let lines: Vec<String> = [line("chat-not-saved", &now.0), line("settings-key-change-lost", &now.1)].into_iter().flatten().collect();
        let text = (!lines.is_empty()).then(|| lines.join("\n"));
        self.unsaved = now;
        self.inner.chat_edit(|c| c.not_saved = text);
    }
}
