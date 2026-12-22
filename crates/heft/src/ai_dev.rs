//! Dev switches to drive the assistant without touching the mouse:
//! HEFT_AI_ASK="<prompt>" (or "analyze") starts a real turn once the scan ends,
//! HEFT_AI_VIEW=chat|chats|settings opens that view (one `view:` step),
//! HEFT_AI_SCRIPT="step;step;..." runs steps in order:
//! `ask:<text>`, `say:<question>|<answer>` (a made-up exchange, no engine), `analyze`, `steer` (first queued message now), `stop`, `send` (held queue),
//! `retry`, `new`, `open-last`, `view:chat|insights|chats|settings`, `details:on|off`,
//! `wait:<seconds>`, `wait-working`, `wait-idle`, `quit`, `via:auto|claude|codex|key` (what runs the turns). While a turn runs, `ask` queues.
//! Snapshots: `wait-refresh` (the background rescan replaced the snapshot), `offer` (print
//! whether a new analysis is offered, and the findings), `reanalyze` (its button),
//! `wait-update` (a newer exe is in place), `restart`.
//! Updates: `about` (open the page), `update-check` (as "Check now"), `update`
//! (its button), `wait-updater` (until no check or download runs; prints the state),
//! `update-restart` (restart only when an update was installed).
//! Screenshots (tools\shots-lang.ps1): `shot:<name>` prints `[shot] <name>` and waits until
//! `$HEFT_SHOT_DIR\<name>.png` exists (15 s at most); `confirm` (the removal dialog for the safe
//! findings), `close-dialog`, `about-close`, `home` (start screen), `lang:<code>` (switch language now),
//! `search:<text>` / `type:<text>` / `model-search:<text>` (put text in the search box / the chat box /
//! the agent model field of the settings, as if typed).
//! Files: `open:<name>` / `reveal:<name>` (a child of the scan root, as Enter / the menu item).
//! Crash handling (crash.rs): `panic:bg` (a background task panics), `panic:ui` (the UI thread panics).

use crate::ai_chat::Sheet;
use crate::app::{HeftApp, P_AI, P_ROOT};
use gpui_kit::*;
use std::time::{Duration, Instant};

pub struct Script(Vec<String>);

impl Script {
    pub fn from_env() -> Option<Script> {
        if let Ok(s) = std::env::var("HEFT_AI_SCRIPT") {
            return Some(Script(s.split(';').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()));
        }
        if let Ok(ask) = std::env::var("HEFT_AI_ASK") {
            return Some(Script(if ask == "analyze" { vec!["analyze".into()] } else { vec!["view:chat".into(), format!("ask:{ask}")] }));
        }
        // "spotlight" and "confirm" are not views of the panel (see `Settings::spotlight`, `ai_dev_confirm`).
        let view = std::env::var("HEFT_AI_VIEW").ok().filter(|v| matches!(v.as_str(), "chat" | "chats" | "settings" | "key"))?;
        Some(Script(vec![format!("view:{view}")]))
    }
}

impl HeftApp {
    /// Once per run, when the first scan ends.
    pub fn ai_start_script(&mut self, cx: &mut Context<Self>) {
        let Some(Script(steps)) = self.ai.script.take() else { return };
        cx.spawn(async move |this: WeakEntity<Self>, cx: &mut AsyncApp| {
            for step in steps {
                let (cmd, arg) = step.split_once(':').map(|(a, b)| (a.to_string(), b.to_string())).unwrap_or((step.clone(), String::new()));
                eprintln!("[script] {step}");
                match cmd.as_str() {
                    "wait" => cx.background_executor().timer(Duration::from_secs_f64(arg.parse().unwrap_or(1.))).await,
                    "wait-working" | "wait-idle" => {
                        let want = cmd == "wait-working";
                        let t0 = Instant::now();
                        while t0.elapsed() < Duration::from_secs(900) {
                            let working = this.update(cx, |a, _| a.ai.hub.chat().working).unwrap_or(!want);
                            if working == want {
                                break;
                            }
                            cx.background_executor().timer(Duration::from_millis(200)).await;
                        }
                    }
                    "wait-refresh" | "wait-update" => {
                        let t0 = Instant::now();
                        while t0.elapsed() < Duration::from_secs(900) {
                            let done = this
                                .update(cx, |a, _| if cmd == "wait-update" { a.ver.ready } else { a.snap.refresh.is_none() && !a.snap.swapping })
                                .unwrap_or(true);
                            if done {
                                break;
                            }
                            cx.background_executor().timer(Duration::from_millis(200)).await;
                        }
                        eprintln!("[script] {cmd} done after {:.1} s", t0.elapsed().as_secs_f64());
                    }
                    "wait-updater" => {
                        let t0 = Instant::now();
                        while t0.elapsed() < Duration::from_secs(900) {
                            use crate::update_ui::Phase;
                            let busy = this.update(cx, |a, _| matches!(a.upd.phase, Phase::Checking | Phase::Downloading)).unwrap_or(false);
                            if !busy {
                                break;
                            }
                            cx.background_executor().timer(Duration::from_millis(200)).await;
                        }
                        let _ = this.update(cx, |a, _| {
                            let phase = match &a.upd.phase {
                                crate::update_ui::Phase::Failed(e) => format!("failed: {e}"),
                                crate::update_ui::Phase::Installed => "installed".into(),
                                _ => "idle".into(),
                            };
                            eprintln!("[script] updater {phase}, latest {:?}", a.upd.latest.as_ref().map(|m| m.version.clone()));
                        });
                    }
                    "shot" => {
                        eprintln!("[shot] {arg}");
                        let file = std::env::var_os("HEFT_SHOT_DIR").map(|d| std::path::PathBuf::from(d).join(format!("{arg}.png")));
                        let t0 = Instant::now();
                        while file.as_ref().is_some_and(|f| !f.exists()) && t0.elapsed() < Duration::from_secs(15) {
                            cx.background_executor().timer(Duration::from_millis(100)).await;
                        }
                    }
                    // "open:<name>" / "reveal:<name>": a child of the scan root, as a double click / the menu would.
                    "open" | "reveal" => {
                        let _ = cx.update(|cx| {
                            let Some(win) = cx.windows().into_iter().next() else { return };
                            let _ = win.update(cx, |_, window, cx| {
                                let _ = this.update(cx, |a, cx| {
                                    let id = a.with_tree(|t| t.children_iter(t.root()).find(|&c| t.get(c).name == arg)).flatten();
                                    eprintln!("[script] {cmd} {arg}: {}", if id.is_some() { "found" } else { "not found" });
                                    match id {
                                        Some(id) if cmd == "open" => a.open_node(id, window, cx),
                                        Some(id) => a.reveal_node(id, window, cx),
                                        None => {}
                                    }
                                });
                            });
                        });
                    }
                    // "panic:bg" / "panic:ui": a deliberate panic in a background job or on the UI thread (crash.rs).
                    "panic" => {
                        if arg == "ui" {
                            let _ = this.update(cx, |_, _| if true { panic!("deliberate panic on the UI thread (script step)") });
                        } else {
                            cx.background_executor().spawn(async { if true { panic!("deliberate panic in a background task (script step)") } }).detach();
                        }
                    }
                    "close-dialog" | "lang" | "search" | "type" | "model-search" => {
                        let _ = cx.update(|cx| {
                            let Some(win) = cx.windows().into_iter().next() else { return };
                            let _ = win.update(cx, |_, window, cx| {
                                if cmd == "lang" {
                                    let _ = this.update(cx, |a, cx| a.set_language(&arg, window, cx));
                                } else if cmd == "search" || cmd == "type" || cmd == "model-search" {
                                    let _ = this.update(cx, |a, cx| {
                                        if cmd == "search" {
                                            // `set_value` tells nobody about the change.
                                            a.filter.update(cx, |s, cx| s.set_value(arg.clone(), window, cx));
                                            a.filter_text = heft_core::fold_name(&arg);
                                            a.refilter(cx);
                                        } else if cmd == "model-search" {
                                            a.ai.cu.agent_model_input.update(cx, |s, cx| s.set_value(arg.clone(), window, cx));
                                            a.touch(crate::app::P_AI, cx);
                                        } else {
                                            a.ai.cu.composer.update(cx, |s, cx| s.set_value(arg.clone(), window, cx));
                                        }
                                    });
                                } else {
                                    use gpui_kit::component::WindowExt as _;
                                    window.close_all_dialogs(cx);
                                }
                            });
                        });
                    }
                    "quit" => {
                        cx.background_executor().spawn(async { crate::snapshot::flush() }).await;
                        let _ = cx.update(|cx| cx.quit());
                    }
                    _ => {
                        let _ = this.update(cx, |a, cx| a.script_step(&cmd, &arg, cx));
                    }
                }
            }
        })
        .detach();
    }

    fn script_step(&mut self, cmd: &str, arg: &str, cx: &mut Context<Self>) {
        let hub = self.ai.hub.clone();
        match cmd {
            "ask" => hub.ask(arg, None),
            "analyze" => hub.analyze(),
            // "say:<question>|<answer>": a made-up exchange in the chat, "\n" for a new line.
            "say" => {
                let (q, a) = arg.split_once('|').unwrap_or(("", arg));
                hub.dev_say(&q.replace("\\n", "\n"), &a.replace("\\n", "\n"));
            }
            "steer" => {
                if let Some(q) = hub.chat().queue.first() {
                    hub.steer(q.id)
                }
            }
            "stop" => hub.stop(),
            "send" => hub.send_queue(),
            "retry" => hub.retry(),
            "new" => hub.new_chat(),
            "open-last" => {
                if let Some(c) = hub.chat().chats.first() {
                    hub.open_chat(&c.id)
                }
            }
            "details" => hub.set_details(arg == "on"),
            "offer" => {
                let st = hub.state();
                let paths: usize = st.suggestions.iter().map(|s| s.paths.len()).sum();
                eprintln!(
                    "[script] offer={} suggestions={} paths={paths} highlights={} summary={} tips={}",
                    self.snap.offer,
                    st.suggestions.len(),
                    st.highlights.len(),
                    st.summary.len(),
                    st.tips.len()
                );
            }
            "reanalyze" => self.reanalyze(cx),
            "restart" => self.restart(cx),
            "about" => self.upd.open = true,
            "about-close" => self.upd.open = false,
            "home" => self.go_home(cx),
            "confirm" => self.ai.dev_confirm = true,
            "update-check" => self.update_check(true, cx),
            "update" => self.update_install(cx),
            "update-restart" => {
                if self.upd.phase == crate::update_ui::Phase::Installed {
                    self.restart(cx)
                }
            }
            // The key typed in the settings; taken from HEFT_AI_KEY so it never sits in a script.
            "setkey" => hub.set_key(&std::env::var("HEFT_AI_KEY").unwrap_or_default()),
            // What the assistant runs through: auto|claude|codex|key.
            "via" => {
                if let Some(b) = heft_ai::Backend::parse(arg) {
                    hub.set_backend(b)
                }
            }
            "view" => {
                self.open_ai_panel(cx);
                match arg {
                    "insights" => self.ai_close_chat(cx),
                    "chats" => {
                        self.ai.chat = true;
                        self.ai.cu.sheet = Sheet::Chats;
                    }
                    "settings" | "key" => {
                        self.ai.chat = true;
                        self.ai.cu.sheet = Sheet::Settings;
                    }
                    _ => {
                        self.ai.chat = true;
                        self.ai.cu.sheet = Sheet::None;
                    }
                }
                self.chat_sync(true, cx);
            }
            _ => eprintln!("[script] unknown step {cmd}"),
        }
        self.touch(P_ROOT | P_AI, cx);
    }
}
