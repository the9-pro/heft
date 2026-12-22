//! In-panel sheets of the chat: the conversations list and the assistant
//! settings (what runs it, key and provider, model, reasoning level, details, memory).

use crate::ai_chat::Sheet;
use crate::ai_chat_backend::{engine_shown, key_text};
use crate::app::{HeftApp, P_AI};
use crate::i18n::{Arg, t, tf};
use crate::theme::Pal;
use gpui_kit::assets::IconName as Ico;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::{Input, InputEvent, InputState};
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use heft_ai::{EngineState, KeyState};

/// "5 min ago", without a time zone database.
pub(crate) fn ago(ms: Option<f64>) -> String {
    let Some(ms) = ms else { return String::new() };
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as f64).unwrap_or(ms);
    crate::i18n::ago(((now - ms) / 1000.).max(0.) as u64)
}

fn sheet_head(title: &'static str, p: &Pal, cx: &mut Context<HeftApp>) -> Div {
    let hover = p.hover;
    h_flex()
        .px(px(14.))
        .pt(px(12.))
        .pb(px(6.))
        .child(div().flex_1().font_weight(FontWeight::SEMIBOLD).text_size(px(14.)).child(t(title)))
        .child(
            div()
                .id("sheet-close")
                .size(px(26.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(5.))
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .child(Icon::new(Ico::X).size_4().text_color(p.text2))
                .on_click(cx.listener(|this, _, _, cx| this.chat_sheet(Sheet::None, cx))),
        )
}

fn label(text: &'static str, p: &Pal) -> Div {
    div().pt(px(12.)).pb(px(4.)).text_size(px(11.)).font_weight(FontWeight::MEDIUM).text_color(p.text3).child(t(text))
}

impl HeftApp {
    pub fn render_chats_sheet(&mut self, p: &Pal, cx: &mut Context<Self>) -> AnyElement {
        let snap = self.ai.cu.snap.clone();
        let hover = p.hover;
        let mut list = v_flex().id("chats-list").flex_1().min_h_0().overflow_y_scroll().px(px(8.)).gap(px(1.));
        if let Some(hidden) = self.ai.cu.undo_hide.clone() {
            list = list.child(
                h_flex()
                    .mx(px(6.))
                    .my(px(4.))
                    .px(px(10.))
                    .py(px(6.))
                    .gap_2()
                    .rounded(px(8.))
                    .bg(p.control)
                    .text_size(px(12.))
                    .child(div().flex_1().child(t("chats-removed")))
                    .child(Button::new("chat-undo").xsmall().ghost().label(t("chats-undo")).on_click(cx.listener(move |this, _, _, cx| {
                        this.ai.hub.unhide_chat(&hidden);
                        this.ai.cu.undo_hide = None;
                        this.touch(P_AI, cx);
                    }))),
            );
        }
        if let Some(text) = &snap.notice {
            list = list.child(div().px(px(8.)).py(px(4.)).text_size(px(12.)).text_color(p.warn).child(text.clone()));
        }
        if snap.chats.is_empty() {
            list = list.child(div().p(px(8.)).text_size(px(12.)).text_color(p.text3).child(t("chats-empty")));
        }
        for (i, c) in snap.chats.iter().enumerate() {
            let id = c.id.clone();
            let current = snap.session.as_deref() == Some(c.id.as_str());
            let title = c.title.clone().unwrap_or_else(|| t("chat-untitled").to_string());
            if let Some((rid, input)) = &self.ai.cu.rename {
                if *rid == c.id {
                    list = list.child(div().px(px(6.)).py(px(4.)).child(Input::new(input).small()));
                    continue;
                }
            }
            let (open_id, ren_id, hide_id) = (id.clone(), id.clone(), id.clone());
            let ren_title = title.clone();
            list = list.child(
                h_flex()
                    .id(("chat-row", i))
                    .px(px(8.))
                    .py(px(6.))
                    .gap_2()
                    .rounded(px(6.))
                    .cursor_pointer()
                    .when(current, |d| d.bg(p.selected))
                    .hover(move |s| s.bg(hover))
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(div().truncate().text_size(px(12.5)).child(title))
                            .child(div().text_size(px(11.)).text_color(p.text3).child(ago(c.updated))),
                    )
                    .child(
                        div()
                            .id(("chat-ren", i))
                            .p(px(3.))
                            .cursor_pointer()
                            .child(Icon::new(Ico::Pencil).size_3p5().text_color(p.text3))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                cx.stop_propagation();
                                this.chat_start_rename(ren_id.clone(), &ren_title, window, cx);
                            })),
                    )
                    .child(
                        div()
                            .id(("chat-hide", i))
                            .p(px(3.))
                            .cursor_pointer()
                            .child(Icon::new(Ico::Trash).size_3p5().text_color(p.text3))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.ai.hub.hide_chat(&hide_id);
                                this.ai.cu.undo_hide = Some(hide_id.clone());
                                this.touch(P_AI, cx);
                            })),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if this.ai.cu.snap.working {
                            return;
                        }
                        this.ai.hub.open_chat(&open_id);
                        this.ai.cu.sheet = Sheet::None;
                        this.ai.cu.undo_hide = None;
                        this.touch(P_AI, cx);
                    })),
            );
        }
        v_flex()
            .flex_1()
            .min_h_0()
            .child(sheet_head("chats-title", p, cx))
            .child(
                div().px(px(14.)).pb(px(8.)).child(
                    Button::new("chats-new").small().outline().icon(Icon::new(Ico::Plus)).label(t("chat-new")).disabled(snap.working).on_click(cx.listener(|this, _, _, cx| {
                        this.ai.hub.new_chat();
                        this.ai.cu.sheet = Sheet::None;
                        this.touch(P_AI, cx);
                    })),
                ),
            )
            .when(snap.working, |d| d.child(div().px(px(14.)).pb(px(6.)).text_size(px(11.5)).text_color(p.text3).child(t("chats-busy"))))
            .child(list)
            .into_any_element()
    }

    fn chat_start_rename(&mut self, id: String, title: &str, window: &mut Window, cx: &mut Context<Self>) {
        let title = title.to_string();
        let input = cx.new(|cx| {
            let mut s = InputState::new(window, cx);
            s.set_value(title.clone(), window, cx);
            s
        });
        let rid = id.clone();
        let sub = cx.subscribe_in(&input, window, move |this: &mut HeftApp, input, ev: &InputEvent, _, cx| match ev {
            InputEvent::PressEnter { .. } => {
                let v = input.read(cx).value().to_string();
                this.ai.hub.rename_chat(&rid, &v);
                this.ai.cu.rename = None;
                this.touch(P_AI, cx);
            }
            InputEvent::Blur => {
                this.ai.cu.rename = None;
                this.touch(P_AI, cx);
            }
            _ => {}
        });
        sub.detach();
        input.update(cx, |s, cx| s.focus(window, cx));
        self.ai.cu.rename = Some((id, input));
        self.touch(P_AI, cx);
    }

    pub fn render_settings_sheet(&mut self, p: &Pal, cx: &mut Context<Self>) -> AnyElement {
        let snap = self.ai.cu.snap.clone();
        let mut el = v_flex().id("settings").flex_1().min_h_0().overflow_y_scroll().px(px(14.)).pb(px(14.));
        el = self.render_backend(el, &snap, p, cx);
        let engine = engine_shown(&snap);
        if engine {
            el = self.render_provider(el, &snap, p, cx);
            el = self.render_key(el, &snap, p, cx);
        }
        // Details and memory.
        let details = snap.details;
        el = el.child(label("settings-actions", p)).child(
            h_flex()
                .id("details")
                .gap_2()
                .py(px(4.))
                .cursor_pointer()
                .child(Icon::new(if details { Ico::SquareCheck } else { Ico::Square }).size_4().text_color(if details { p.accent } else { p.text3 }))
                .child(div().text_size(px(12.5)).child(t("settings-details")))
                .on_click(cx.listener(move |this, _, _, _| this.ai.hub.set_details(!details))),
        );
        // The engine's meter; an agent keeps its own context.
        if engine && snap.via == Some(heft_ai::Via::Engine) {
            let pct = (snap.context * 100.).round() as u32;
            el = el.child(label("settings-memory", p)).child(
                v_flex()
                    .gap(px(4.))
                    .child(div().text_size(px(12.)).text_color(if pct >= 70 { p.warn } else { p.text2 }).child(crate::i18n::tf("settings-memory-used", &[("pct", pct.into())])))
                    .child(h_flex().h(px(4.)).w_full().rounded_full().bg(p.track).child(div().h_full().w(relative(snap.context.max(0.01))).rounded_full().bg(if pct >= 70 { p.warn } else { p.accent })))
                    .child(div().text_size(px(11.)).text_color(p.text3).child(t("settings-memory-hint"))),
            );
        }
        v_flex().flex_1().min_h_0().child(sheet_head("chat-settings", p, cx)).child(el).into_any_element()
    }

    /// The API key of the selected provider, its check, the engine's models and reasoning levels.
    fn render_key(&mut self, mut el: Stateful<Div>, snap: &heft_ai::ChatState, p: &Pal, cx: &mut Context<Self>) -> Stateful<Div> {
        let hover = p.hover;
        el = el.child(div().pt(px(12.)).pb(px(4.)).text_size(px(11.)).font_weight(FontWeight::MEDIUM).text_color(p.text3).child(key_text(snap, "settings-key", "settings-api-key")));
        let store = if cfg!(windows) {
            key_text(snap, "settings-key-store-win", "settings-api-key-store-win")
        } else if cfg!(target_os = "macos") {
            key_text(snap, "settings-key-store-mac", "settings-api-key-store-mac")
        } else {
            key_text(snap, "settings-key-store-other", "settings-api-key-store-other")
        };
        el = match &snap.key {
            KeyState::Present { hint } => {
                let saved = if hint == heft_ai::NO_KEY_HINT {
                    t("settings-key-none").to_string()
                } else if hint.is_empty() {
                    t("settings-key-saved").to_string()
                } else {
                    format!("{} ••••{hint}", t("settings-key-saved"))
                };
                el.child(
                h_flex()
                    .gap_2()
                    .px(px(10.))
                    .py(px(8.))
                    .rounded(px(8.))
                    .bg(p.control)
                    .child(Icon::new(Ico::KeyRound).size_4().text_color(p.v_safe))
                    .child(div().flex_1().text_size(px(12.5)).child(saved))
                    .child(Button::new("key-clear").xsmall().ghost().label(t("settings-key-remove")).on_click(cx.listener(|this, _, _, cx| {
                        this.ai.hub.clear_key();
                        this.touch(P_AI, cx);
                    }))),
                )
            }
            _ if matches!(snap.engine, EngineState::Failed(_)) => {
                let EngineState::Failed(e) = &snap.engine else { return el };
                el.child(div().text_size(px(12.5)).text_color(p.warn).child(tf("settings-engine-failed", &[("error", Arg::Str(e))])))
            }
            KeyState::Unknown if snap.engine != EngineState::Ready => {
                el.child(div().text_size(px(12.)).text_color(p.text3).child(t("settings-starting")))
            }
            _ => el.child(
                h_flex()
                    .gap_2()
                    .child(div().flex_1().child(Input::new(&self.ai.cu.key_input).small()))
                    .child(Button::new("key-save").small().primary().label(t("settings-key-save")).on_click(cx.listener(|this, _, window, cx| this.chat_save_key(window, cx)))),
            )
            .when(snap.api.provider == heft_ai::ApiProvider::Custom, |d| d.child(div().pt(px(6.)).text_size(px(11.5)).text_color(p.text3).child(t("settings-key-optional")))),
        };
        for e in snap.key_error.iter().chain(&snap.not_saved) {
            el = el.child(div().pt(px(6.)).text_size(px(12.5)).text_color(p.warn).child(e.clone()));
        }
        let check = match &snap.key_check {
            heft_ai::KeyCheck::None => None,
            heft_ai::KeyCheck::Checking => Some((p.text3, key_text(snap, "settings-key-checking", "settings-api-key-checking"))),
            heft_ai::KeyCheck::Ok(b) if b.is_empty() => Some((p.v_safe, t("settings-key-ok").to_string())),
            heft_ai::KeyCheck::Ok(b) if heft_ai::zero_balance(b) => Some((p.warn, tf("settings-key-no-balance", &[("balance", Arg::Str(b))]))),
            heft_ai::KeyCheck::Ok(b) => Some((p.v_safe, crate::i18n::tf("settings-key-ok-balance", &[("balance", crate::i18n::Arg::Str(b))]))),
            heft_ai::KeyCheck::Rejected => Some((p.warn, key_text(snap, "settings-key-rejected", "settings-api-key-rejected"))),
            heft_ai::KeyCheck::Offline => Some((p.warn, key_text(snap, "settings-key-offline", "settings-api-key-offline"))),
        };
        if let Some((color, text)) = check {
            el = el.child(div().pt(px(6.)).text_size(px(12.5)).text_color(color).child(text));
        }
        let keys_url = snap.api.provider.info().keys_url;
        el = el.child(div().pt(px(6.)).text_size(px(11.5)).text_color(p.text3).child(store)).when(!keys_url.is_empty(), |d| {
            d.child(
                div()
                    .id("key-link")
                    .pt(px(4.))
                    .text_size(px(11.5))
                    .text_color(p.accent)
                    .cursor_pointer()
                    .child(key_text(snap, "settings-key-get", "settings-api-key-get"))
                    .on_click(move |_, _, cx| cx.open_url(keys_url)),
            )
        });
        // Model.
        if !snap.models.is_empty() {
            // Other providers' model is typed above.
            let list = snap.api.provider == heft_ai::ApiProvider::DeepSeek;
            if list {
                el = el.child(label("settings-model", p));
            }
            for (i, m) in snap.models.iter().enumerate().filter(|_| list) {
                let on = m.id == snap.model;
                let id = m.id.clone();
                el = el.child(
                    h_flex()
                        .id(("model", i))
                        .px(px(8.))
                        .py(px(6.))
                        .gap_2()
                        .rounded(px(6.))
                        .cursor_pointer()
                        .when(on, |d| d.bg(p.selected))
                        .hover(move |s| s.bg(hover))
                        .child(Icon::new(if on { Ico::CircleCheck } else { Ico::Circle }).size_3p5().text_color(if on { p.accent } else { p.text3 }))
                        .child(div().flex_1().text_size(px(12.5)).child(m.label.clone()))
                        .child(div().text_size(px(11.)).text_color(p.text3).child(m.id.clone()))
                        .on_click(cx.listener(move |this, _, _, _| this.ai.hub.set_model(&id))),
                );
            }
            let efforts = snap.models.iter().find(|m| m.id == snap.model).map(|m| m.efforts.clone()).unwrap_or_default();
            if !efforts.is_empty() {
                el = el.child(label("settings-reasoning", p));
                let mut seg = h_flex().gap(px(4.)).flex_wrap();
                for (i, e) in std::iter::once(String::new()).chain(efforts).enumerate() {
                    let on = e == snap.effort;
                    let text = match e.as_str() {
                        "" => t("effort-default").to_string(),
                        "off" => t("effort-off").to_string(),
                        "low" => t("effort-low").to_string(),
                        "high" => t("effort-high").to_string(),
                        "max" => t("effort-max").to_string(),
                        x => x.to_string(),
                    };
                    seg = seg.child(
                        div()
                            .id(("effort", i))
                            .px(px(10.))
                            .py(px(4.))
                            .rounded_full()
                            .border_1()
                            .border_color(if on { p.accent } else { p.border })
                            .when(on, |d| d.bg(p.selected))
                            .text_size(px(12.))
                            .cursor_pointer()
                            .child(text)
                            .on_click(cx.listener(move |this, _, _, _| this.ai.hub.set_effort(&e))),
                    );
                }
                el = el.child(seg);
            }
        }
        el
    }
}
