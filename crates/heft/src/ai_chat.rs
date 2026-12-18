//! The assistant's chat, native in gpui: header, transcript, queue, composer,
//! and the in-panel sheets (conversations, settings with the key).
//!
//! The transcript comes from `AiHub::chat()` snapshots. `chat_sync` runs on a
//! 33 ms timer and only when the hub's chat generation moved: it turns items
//! into rows (`ai_chat_rows`), feeds streamed text into per-message
//! `TextViewState`s (markdown is parsed off the UI thread by the text view)
//! and tells the virtual list which rows changed. Nothing here waits for the
//! engine: every action is a command to the hub.

use crate::ai_chat_rows::{Row, build_rows};
use crate::app::{HeftApp, P_AI, P_ROOT, P_TOOLBAR};
use crate::i18n::t;
use crate::theme::{Pal, card};
use gpui_kit::assets::IconName as Ico;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{InputEvent, InputState, Textarea, TextareaState};
use gpui_kit::component::message_scroller::{MessageScroller, MessageScrollerState};
use gpui_kit::component::text::TextViewState;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use heft_ai::{ChatState, ItemKind};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Sheet {
    None,
    Chats,
    Settings,
}

pub struct ChatUi {
    pub snap: Arc<ChatState>,
    seen: u64,
    pub rows: Vec<Row>,
    sigs: Vec<u64>,
    epoch: u64,
    pub scroller: Entity<MessageScrollerState>,
    /// Text view of each assistant message and the length it was last given.
    pub texts: HashMap<u64, (Entity<TextViewState>, usize)>,
    pub composer: Entity<TextareaState>,
    pub key_input: Entity<InputState>,
    /// Settings: another agent model, the API address and model.
    pub agent_model_input: Entity<InputState>,
    pub api_base_input: Entity<InputState>,
    pub api_model_input: Entity<InputState>,
    pub rename: Option<(String, Entity<InputState>)>,
    pub sheet: Sheet,
    /// Expanded action lines (first item id), finished blocks, error details.
    pub open_lines: HashSet<u64>,
    pub open_blocks: HashSet<u64>,
    pub open_errors: HashSet<u64>,
    /// A conversation just hidden, offered back.
    pub undo_hide: Option<String>,
    pub images: HashMap<usize, Arc<Image>>,
    /// Placeholders of the agent and API model fields as last set.
    pub placeholders: [String; 2],
    /// The composer's placeholder is for (working, language generation).
    placeholder_for: (bool, u64),
}

impl ChatUi {
    pub fn new(window: &mut Window, cx: &mut Context<HeftApp>) -> (ChatUi, Vec<Subscription>) {
        let composer = cx.new(|cx| TextareaState::new(window, cx).auto_grow(1, 8).submit_on_enter(true).placeholder(t("chat-placeholder")));
        let key_input = cx.new(|cx| InputState::new(window, cx).masked(true).placeholder("sk-…"));
        let scroller = cx.new(|cx| MessageScrollerState::new(0, cx));
        let agent_model_input = cx.new(|cx| InputState::new(window, cx).placeholder("claude-opus-5-5 / gpt-6.3-astra"));
        let api_base_input = cx.new(|cx| InputState::new(window, cx).placeholder("http://localhost:11434/v1"));
        let api_model_input = cx.new(|cx| InputState::new(window, cx).placeholder("model-id"));
        let mut subs = vec![
            cx.subscribe_in(&composer, window, |this: &mut HeftApp, _, ev: &InputEvent, window, cx| {
                if let InputEvent::PressEnter { shift: false, .. } = ev {
                    this.chat_send(window, cx);
                }
            }),
            cx.subscribe_in(&key_input, window, |this: &mut HeftApp, _, ev: &InputEvent, window, cx| {
                if let InputEvent::PressEnter { .. } = ev {
                    this.chat_save_key(window, cx);
                }
            }),
        ];
        for (input, which) in [(&agent_model_input, 0u8), (&api_base_input, 1), (&api_model_input, 2)] {
            subs.push(cx.subscribe_in(input, window, move |this: &mut HeftApp, _, ev: &InputEvent, window, cx| match ev {
                InputEvent::PressEnter { .. } => match which {
                    0 => {
                        let v = crate::ai_chat_backend::agent_shown(&this.ai.cu.snap);
                        if let Some(v) = v {
                            this.chat_pick_model(crate::ai_chat_backend::Pick::Agent(v), None, window, cx)
                        }
                    }
                    1 => this.chat_save_api(window, cx),
                    _ => this.chat_pick_model(crate::ai_chat_backend::Pick::Api, None, window, cx),
                },
                // Suggestions follow what is typed.
                InputEvent::Change if which != 1 => this.touch(P_AI, cx),
                _ => {}
            }));
        }
        let ui = ChatUi {
            snap: Arc::default(),
            seen: 0,
            rows: Vec::new(),
            sigs: Vec::new(),
            epoch: u64::MAX,
            scroller,
            texts: HashMap::new(),
            composer,
            key_input,
            agent_model_input,
            api_base_input,
            api_model_input,
            rename: None,
            sheet: Sheet::None,
            open_lines: HashSet::new(),
            open_blocks: HashSet::new(),
            open_errors: HashSet::new(),
            undo_hide: None,
            images: HashMap::new(),
            placeholders: Default::default(),
            placeholder_for: (false, heft_i18n::generation()),
        };
        (ui, subs)
    }

    /// Decoded once per picture.
    pub fn image(&mut self, png: &Arc<Vec<u8>>) -> Arc<Image> {
        let k = Arc::as_ptr(png) as usize;
        self.images.entry(k).or_insert_with(|| Arc::new(Image::from_bytes(ImageFormat::Png, png.to_vec()))).clone()
    }
}

/// Starts the 33 ms chat timer: an atomic compare when nothing changed.
pub fn start_sync(cx: &mut Context<HeftApp>) -> Task<()> {
    cx.spawn(async move |this: WeakEntity<HeftApp>, cx: &mut AsyncApp| {
        loop {
            cx.background_executor().timer(Duration::from_millis(33)).await;
            if this.update(cx, |this, cx| this.chat_sync(false, cx)).is_err() {
                break;
            }
        }
    })
}

impl HeftApp {
    /// Pull a new chat snapshot when there is one; `force` rebuilds rows (a toggle changed).
    pub fn chat_sync(&mut self, force: bool, cx: &mut Context<Self>) {
        let g = self.ai.hub.chat_generation();
        if g == self.ai.cu.seen && !force {
            return;
        }
        let _slow = crate::perf::Slow::new("chat sync");
        self.ai.cu.seen = g;
        let old = std::mem::replace(&mut self.ai.cu.snap, self.ai.hub.chat());
        let snap = self.ai.cu.snap.clone();
        let mut touch = 0;
        if old.working != snap.working || old.queue.len() != snap.queue.len() || old.queue_held != snap.queue_held || old.key != snap.key || old.key_check != snap.key_check
            || old.engine != snap.engine || old.title != snap.title || old.chats.len() != snap.chats.len() || old.model != snap.model
            || old.effort != snap.effort || old.details != snap.details || old.loading != snap.loading || old.models.len() != snap.models.len()
            || (old.context >= 0.7) != (snap.context >= 0.7)
            || old.backend != snap.backend || old.via != snap.via || old.chat_via != snap.chat_via || old.agent_model != snap.agent_model
            || old.harnesses != snap.harnesses || old.detecting != snap.detecting || old.api != snap.api
            || old.claude_model != snap.claude_model || old.codex_model != snap.codex_model
            || old.refreshing != snap.refreshing || old.api_models.len() != snap.api_models.len()
        {
            touch |= P_AI;
        }
        if old.chats.iter().map(|c| (&c.id, &c.title)).ne(snap.chats.iter().map(|c| (&c.id, &c.title))) {
            touch |= P_AI;
        }
        // Streamed text goes straight into its text view.
        for it in &snap.items {
            if let ItemKind::Text { text, .. } = &it.kind {
                match self.ai.cu.texts.get_mut(&it.id) {
                    Some((state, len)) => {
                        if *len != text.len() {
                            *len = text.len();
                            state.update(cx, |s, cx| s.set_text(text, cx));
                            touch |= P_AI;
                        }
                    }
                    None => {
                        let src = text.clone();
                        let state = cx.new(|cx| TextViewState::markdown(&src, cx).selectable(true));
                        self.ai.cu.texts.insert(it.id, (state, text.len()));
                    }
                }
            }
        }
        if snap.epoch != self.ai.cu.epoch {
            self.ai.cu.epoch = snap.epoch;
            let live: HashSet<u64> = snap.items.iter().map(|i| i.id).collect();
            self.ai.cu.texts.retain(|id, _| live.contains(id));
            self.ai.cu.images.clear();
        }
        let rows = build_rows(&snap, &self.ai.cu);
        let sigs: Vec<u64> = rows.iter().map(Row::sig).collect();
        let first = self.ai.cu.sigs.iter().zip(&sigs).position(|(a, b)| a != b).unwrap_or(self.ai.cu.sigs.len().min(sigs.len()));
        let (old_n, new_n) = (self.ai.cu.sigs.len(), sigs.len());
        self.ai.cu.rows = rows;
        if first < old_n || new_n != old_n {
            self.ai.cu.scroller.update(cx, |s, cx| {
                s.splice(first..old_n, new_n - first, cx);
            });
            touch |= P_AI;
        }
        self.ai.cu.sigs = sigs;
        if touch != 0 {
            self.touch(touch, cx);
        }
    }

    pub fn ai_open_chat(&mut self, _window: &mut Window, cx: &mut Context<Self>) {
        self.ai.chat = true;
        self.ai.cu.sheet = Sheet::None;
        self.chat_sync(true, cx);
        self.touch(P_ROOT | P_AI | P_TOOLBAR, cx);
    }

    pub fn ai_close_chat(&mut self, cx: &mut Context<Self>) {
        self.ai.chat = false;
        self.touch(P_AI, cx);
    }

    pub fn chat_sheet(&mut self, sheet: Sheet, cx: &mut Context<Self>) {
        self.ai.chat = true;
        self.ai.cu.sheet = if self.ai.cu.sheet == sheet { Sheet::None } else { sheet };
        self.ai.cu.rename = None;
        self.touch(P_AI, cx);
    }

    /// Enter in the composer, or the send button.
    pub fn chat_send(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.ai.cu.composer.read(cx).value().trim().to_string();
        if text.is_empty() {
            return;
        }
        self.ai.cu.composer.update(cx, |s, cx| s.set_value("", window, cx));
        self.ai.hub.ask(&text, None);
        self.ai.cu.scroller.update(cx, |s, cx| s.scroll_to_end(cx));
    }

    pub fn chat_save_key(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let key = self.ai.cu.key_input.read(cx).value().trim().to_string();
        if key.is_empty() {
            return;
        }
        self.ai.cu.key_input.update(cx, |s, cx| s.set_value("", window, cx));
        self.ai.hub.set_key(&key);
        self.touch(P_AI, cx);
    }

    pub fn chat_toggle(&mut self, which: u8, id: u64, cx: &mut Context<Self>) {
        let set = match which {
            0 => &mut self.ai.cu.open_lines,
            1 => &mut self.ai.cu.open_blocks,
            _ => &mut self.ai.cu.open_errors,
        };
        if !set.remove(&id) {
            set.insert(id);
        }
        self.chat_sync(true, cx);
    }

    pub fn chat_lightbox(&mut self, png: Arc<Vec<u8>>, window: &mut Window, cx: &mut Context<Self>) {
        let image = self.ai.cu.image(&png);
        let (w, h) = (self.win_size.0 * 0.85, self.win_size.1 * 0.8);
        window.open_dialog(cx, move |dialog, _, _| {
            dialog.width(px(w)).child(div().h(px(h - 80.)).w_full().child(img(image.clone()).size_full().object_fit(ObjectFit::Contain)))
        });
    }

    /// The chat view inside the AI panel.
    pub fn render_ai_chat(&mut self, p: &Pal, cx: &mut Context<Self>) -> AnyElement {
        let body = match self.ai.cu.sheet {
            Sheet::Chats => self.render_chats_sheet(p, cx),
            Sheet::Settings => self.render_settings_sheet(p, cx),
            Sheet::None => self.render_transcript(p, cx),
        };
        card(p).size_full().flex().flex_col().child(self.chat_head(p, cx)).child(body).into_any_element()
    }

    fn chat_head(&mut self, p: &Pal, cx: &mut Context<Self>) -> Div {
        let snap = self.ai.cu.snap.clone();
        let hover = p.hover;
        let title = snap.title.clone().unwrap_or_else(|| t(if snap.session.is_some() { "chat-untitled" } else { "chat-new" }).to_string());
        // The meter is the engine's: an agent keeps its own context.
        let ring = snap.context >= 0.7 && snap.via == Some(heft_ai::Via::Engine);
        let via = crate::ai_chat_backend::via_line(&snap);
        let icon_btn = |id: &'static str, icon: Ico, tip: String| {
            div()
                .id(id)
                .size(px(28.))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(6.))
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .child(Icon::new(icon).size_4().text_color(p.text2))
                .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
        };
        let pct = (snap.context * 100.).round() as u32;
        h_flex()
            .h(px(42.))
            .flex_none()
            .px(px(6.))
            .gap_1()
            .border_b_1()
            .border_color(p.divider)
            .child(icon_btn("chat-back", Ico::ArrowLeft, t("ai-insights").to_string()).on_click(cx.listener(|this, _, _, cx| this.ai_close_chat(cx))))
            .child(
                h_flex()
                    .id("chat-title")
                    .flex_1()
                    .min_w_0()
                    .h(px(30.))
                    .px(px(6.))
                    .gap_1()
                    .rounded(px(6.))
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover))
                    .child(
                        v_flex()
                            .min_w_0()
                            .child(div().min_w_0().truncate().font_weight(FontWeight::SEMIBOLD).line_height(px(16.)).child(title))
                            .when_some(via, |d, v| d.child(div().min_w_0().truncate().text_size(px(10.5)).line_height(px(13.)).text_color(p.text3).child(v))),
                    )
                    .child(Icon::new(if self.ai.cu.sheet == Sheet::Chats { Ico::ChevronUp } else { Ico::ChevronDown }).size_3p5().flex_none().text_color(p.text3))
                    .on_click(cx.listener(|this, _, _, cx| this.chat_sheet(Sheet::Chats, cx))),
            )
            .child(
                div()
                    .relative()
                    .child(
                        icon_btn(
                            "chat-settings",
                            Ico::SlidersHorizontal,
                            if ring { crate::i18n::tf("chat-settings-memory", &[("pct", pct.into())]) } else { t("chat-settings").to_string() },
                        )
                        .when(ring, |d| d.border_2().border_color(p.warn).rounded_full())
                        .on_click(cx.listener(|this, _, _, cx| this.chat_sheet(Sheet::Settings, cx))),
                    ),
            )
            .child(
                icon_btn("chat-new", Ico::SquarePen, t("chat-new").to_string())
                    .when(snap.working, |d| d.opacity(0.4))
                    .on_click(cx.listener(|this, _, _, cx| {
                        if !this.ai.cu.snap.working {
                            this.ai.hub.new_chat();
                            this.ai.cu.sheet = Sheet::None;
                            this.touch(P_AI, cx);
                        }
                    })),
            )
    }

    fn render_transcript(&mut self, p: &Pal, cx: &mut Context<Self>) -> AnyElement {
        let snap = self.ai.cu.snap.clone();
        let list: AnyElement = if self.ai.cu.rows.is_empty() {
            self.render_intro(p, cx).into_any_element()
        } else {
            let me = cx.entity().downgrade();
            MessageScroller::new("chat-list", self.ai.cu.scroller.clone(), move |ix, window, cx| crate::ai_chat_rows::render_row(&me, ix, window, cx))
                .with_jump_button_label(t("chat-jump-latest"))
                .with_bottom_fade(p.card)
                .with_list_style({
                    let mut s = StyleRefinement::default();
                    s.padding.top = Some(px(10.).into());
                    s.padding.bottom = Some(px(10.).into());
                    s
                })
                .into_any_element()
        };
        v_flex()
            .flex_1()
            .min_h_0()
            .child(div().flex_1().min_h_0().child(list))
            .children(self.render_queue(&snap, p, cx))
            .child(self.render_composer(&snap, p, cx))
            .into_any_element()
    }

    fn render_intro(&mut self, p: &Pal, cx: &mut Context<Self>) -> Div {
        let snap = self.ai.cu.snap.clone();
        let hover = p.hover;
        let chip = |id: &'static str, icon: Ico, label: &'static str| {
            h_flex()
                .id(id)
                .w_full()
                .px(px(10.))
                .py(px(8.))
                .gap_2()
                .rounded(px(8.))
                .border_1()
                .border_color(p.border)
                .text_size(px(12.5))
                .text_color(p.text)
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .child(Icon::new(icon).size_4().flex_none().text_color(p.accent))
                .child(div().min_w_0().child(t(label)))
        };
        let mut el = v_flex().size_full().justify_end().px(px(14.)).pb(px(12.)).gap(px(8.));
        if snap.loading {
            return el.child(div().text_color(p.text3).text_size(px(12.)).child(t("chat-opening")));
        }
        el = el
            .child(div().text_size(px(17.)).font_weight(FontWeight::SEMIBOLD).child(t("chat-intro-title")))
            .child(div().pb(px(6.)).text_size(px(12.5)).text_color(p.text2).child(t(
                "chat-intro-body",
            )))
            .child(chip("intro-analyze", Ico::Sparkles, "ai-analyze").on_click(cx.listener(|this, _, _, cx| {
                this.ai.hub.analyze();
                this.touch(P_AI, cx);
            })))
            .child(chip("intro-space", Ico::ChartPie, "ask-space").on_click(cx.listener(|this, _, _, _| this.ai.hub.ask(t("ask-space"), None))))
            .child(chip("intro-delete", Ico::Trash, "ask-delete").on_click(cx.listener(|this, _, _, _| this.ai.hub.ask(t("ask-delete"), None))))
            .child(chip("intro-folder", Ico::FolderOpen, "ask-what-folder").on_click(cx.listener(|this, _, _, _| {
                let sel = this.selected.and_then(|id| this.node_path(id));
                this.ai.hub.ask(t("ask-what-folder"), sel.as_deref());
            })));
        el
    }

    fn render_queue(&mut self, snap: &ChatState, p: &Pal, cx: &mut Context<Self>) -> Option<Div> {
        if snap.queue.is_empty() {
            return None;
        }
        let held = snap.queue_held || !snap.working;
        let mut el = v_flex().flex_none().px(px(10.)).pt(px(6.)).gap(px(6.));
        el = el.child(
            h_flex()
                .gap(px(6.))
                .px(px(4.))
                .text_size(px(11.5))
                .text_color(p.text3)
                .child(Icon::new(Ico::Clock).size_3())
                .child(div().flex_1().child(t(if held { "chat-queue-held" } else { "chat-queue-waiting" })))
                .when(held, |d| {
                    d.child(
                        Button::new("queue-send").xsmall().primary().label(t("chat-send")).on_click(cx.listener(|this, _, _, cx| {
                            this.ai.hub.send_queue();
                            this.touch(P_AI, cx);
                        })),
                    )
                }),
        );
        for q in &snap.queue {
            let id = q.id;
            let accent = p.accent;
            el = el.child(
                h_flex()
                    .px(px(10.))
                    .py(px(6.))
                    .gap_2()
                    .rounded(px(8.))
                    .border_1()
                    .border_dashed()
                    .border_color(p.border)
                    .text_size(px(12.5))
                    .child(div().flex_1().min_w_0().line_clamp(3).child(q.text.clone()))
                    // Only the engine takes a message mid-turn; an agent gets it after.
                    .when(snap.working && snap.via == Some(heft_ai::Via::Engine), |d| {
                        d.child(
                            h_flex()
                                .id(("q-now", id as usize))
                                .flex_none()
                                .gap(px(3.))
                                .text_color(accent)
                                .font_weight(FontWeight::MEDIUM)
                                .cursor_pointer()
                                .child(Icon::new(Ico::ArrowUp).size_3p5())
                                .child(t("chat-queue-now"))
                                .tooltip(|window, cx| Tooltip::new(t("chat-queue-now-tip")).build(window, cx))
                                .on_click(cx.listener(move |this, _, _, _| this.ai.hub.steer(id))),
                        )
                    })
                    .child(
                        div()
                            .id(("q-x", id as usize))
                            .flex_none()
                            .cursor_pointer()
                            .child(Icon::new(Ico::X).size_3p5().text_color(p.text3))
                            .on_click(cx.listener(move |this, _, _, _| this.ai.hub.unqueue(id))),
                    ),
            );
        }
        Some(el)
    }

    fn render_composer(&mut self, snap: &ChatState, p: &Pal, cx: &mut Context<Self>) -> Div {
        let working = snap.working;
        let want = (working, heft_i18n::generation());
        if self.ai.cu.placeholder_for != want {
            // The placeholder says where a message goes; changed after this frame, with the window.
            self.ai.cu.placeholder_for = want;
            let ph = if working { t("chat-placeholder-queue") } else { t("chat-placeholder") };
            let composer = self.ai.cu.composer.clone();
            if let Some(win) = cx.windows().into_iter().next() {
                cx.defer(move |cx| {
                    let _ = win.update(cx, |_, window, cx| composer.update(cx, |s, cx| s.set_placeholder(ph, window, cx)));
                });
            }
        }
        let (bg, fg) = (p.text, p.card);
        let action = if working {
            div()
                .id("chat-stop")
                .size(px(30.))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .border_2()
                .border_color(p.text)
                .cursor_pointer()
                .child(div().size(px(9.)).rounded(px(2.)).bg(p.text))
                .tooltip(|window, cx| Tooltip::new(t("ai-stop")).build(window, cx))
                .on_click(cx.listener(|this, _, _, _| this.ai.hub.stop()))
        } else {
            div()
                .id("chat-send")
                .size(px(30.))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(bg)
                .cursor_pointer()
                .child(Icon::new(Ico::ArrowUp).size_4().text_color(fg))
                .tooltip(|window, cx| Tooltip::new(t("chat-send-tip")).build(window, cx))
                .on_click(cx.listener(|this, _, window, cx| this.chat_send(window, cx)))
        };
        h_flex()
            .flex_none()
            .m(px(10.))
            .pl(px(4.))
            .pr(px(6.))
            .py(px(4.))
            .gap_1()
            .items_end()
            .rounded(px(12.))
            .bg(p.control)
            .border_1()
            .border_color(p.border)
            .child(div().flex_1().min_w_0().child(Textarea::new(&self.ai.cu.composer).appearance(false).text_size(px(13.))))
            .child(div().pb(px(2.)).child(action))
    }
}
