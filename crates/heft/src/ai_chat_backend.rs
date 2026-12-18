//! Settings: what the assistant runs through (Auto, Claude Code, Codex, an API key), the agent's model,
//! the API provider with its address and model; and the "through what, on which model" line of the chat header.

use crate::app::{HeftApp, P_AI};
use crate::i18n::{Arg, t, tf};
use crate::theme::Pal;
use gpui_kit::assets::IconName as Ico;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::Input;
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use heft_ai::{ApiConf, ApiProvider, Backend, ChatState, PROVIDERS, Via};

/// "Claude Code · claude-sonnet-5-5", "DeepSeek · deepseek-flash"; None while nothing can run.
pub fn via_line(s: &ChatState) -> Option<String> {
    let via = s.via?;
    let model = match via {
        Via::Engine => s.model.clone(),
        v => s.agent_model.clone().filter(|_| s.chat_via == Some(v)).unwrap_or_else(|| s.agent_model_for(v)),
    };
    let what = match via {
        Via::Engine => provider_label(s.api.provider),
        v => v.label().to_string(),
    };
    let model = if model.is_empty() { t("settings-agent-default").to_string() } else { model };
    Some(format!("{what} · {model}"))
}

fn provider_label(p: ApiProvider) -> String {
    if p == ApiProvider::Custom { t("settings-provider-custom").to_string() } else { p.info().label.to_string() }
}

/// The key, provider and engine model settings apply (an agent is not in use or chosen).
pub fn engine_shown(s: &ChatState) -> bool {
    match s.backend {
        Backend::Key => true,
        Backend::Auto => !matches!(s.via, Some(Via::Claude | Via::Codex)),
        _ => false,
    }
}

/// Key texts for the selected provider: DeepSeek keeps its own (translated everywhere), others name theirs.
pub fn key_text(s: &ChatState, deepseek: &'static str, other: &'static str) -> String {
    let p = s.api.provider;
    if p == ApiProvider::DeepSeek {
        return t(deepseek).to_string();
    }
    let name = provider_label(p);
    tf(other, &[("provider", Arg::Str(&name))])
}

fn label(text: &'static str, p: &Pal) -> Div {
    div().pt(px(12.)).pb(px(4.)).text_size(px(11.)).font_weight(FontWeight::MEDIUM).text_color(p.text3).child(t(text))
}

fn radio(id: (&'static str, usize), on: bool, title: String, sub: Option<String>, p: &Pal) -> Stateful<Div> {
    let hover = p.hover;
    h_flex()
        .id(id)
        .px(px(8.))
        .py(px(6.))
        .gap_2()
        .rounded(px(6.))
        .cursor_pointer()
        .when(on, |d| d.bg(p.selected))
        .hover(move |s| s.bg(hover))
        .child(Icon::new(if on { Ico::CircleCheck } else { Ico::Circle }).size_3p5().flex_none().text_color(if on { p.accent } else { p.text3 }))
        .child(div().flex_1().min_w_0().text_size(px(12.5)).child(title))
        .when_some(sub, |d, s| d.child(div().flex_none().max_w(px(180.)).truncate().text_size(px(11.)).text_color(p.text3).child(s)))
}

impl HeftApp {
    /// The "runs through" choice and, for an agent, its model.
    pub fn render_backend(&mut self, mut el: Stateful<Div>, s: &ChatState, p: &Pal, cx: &mut Context<Self>) -> Stateful<Div> {
        el = el.child(label("settings-via", p));
        let agent_state = |v: Via| -> String {
            if s.detecting {
                return t("settings-via-detecting").to_string();
            }
            match s.harness(v) {
                None => t("settings-via-missing").to_string(),
                Some(h) if !h.supported => t("settings-via-unsupported").to_string(),
                Some(h) if h.signed_in == Some(false) => t("settings-via-signed-out").to_string(),
                Some(h) => h.version.split_whitespace().find(|w| w.starts_with(|c: char| c.is_ascii_digit())).unwrap_or("").to_string(),
            }
        };
        let auto_sub = s.via.filter(|_| s.backend == Backend::Auto).map(|v| match v {
            Via::Engine => provider_label(s.api.provider),
            v => v.label().to_string(),
        });
        let rows = [
            (Backend::Auto, t("settings-via-auto").to_string(), auto_sub),
            (Backend::Claude, "Claude Code".to_string(), Some(agent_state(Via::Claude))),
            (Backend::Codex, "Codex".to_string(), Some(agent_state(Via::Codex))),
            (Backend::Key, t("settings-via-key").to_string(), None),
        ];
        for (i, (b, title, sub)) in rows.into_iter().enumerate() {
            el = el.child(radio(("via", i), s.backend == b, title, sub, p).on_click(cx.listener(move |this, _, _, cx| {
                this.ai.hub.set_backend(b);
                this.touch(P_AI, cx);
            })));
        }
        if s.backend == Backend::Auto {
            el = el.child(div().pt(px(4.)).text_size(px(11.5)).text_color(p.text3).child(t("settings-via-auto-hint")));
        }
        let agent = match s.backend {
            Backend::Claude => Some(Via::Claude),
            Backend::Codex => Some(Via::Codex),
            Backend::Auto => s.via.filter(|v| *v != Via::Engine),
            Backend::Key => None,
        };
        let Some(v) = agent else { return el };
        // The agent's model: its list (the first is the recommended one), what the person typed, another one.
        el = el.child(label("settings-agent-model", p));
        let current = s.agent_model_for(v);
        let mut models: Vec<(String, String)> = s.harness(v).map(|h| h.models.clone()).unwrap_or_default();
        if !models.iter().any(|m| m.0 == current) {
            models.push((current.clone(), current.clone()));
        }
        for (i, (id, name)) in models.into_iter().enumerate() {
            let name = if id.is_empty() { t("settings-agent-default").to_string() } else { name };
            let title = if i == 0 { format!("{name} · {}", t("settings-recommended")) } else { name };
            let sub = (!id.is_empty() && id != title).then(|| id.clone());
            el = el.child(radio(("agent-model", i), id == current, title, sub, p).on_click(cx.listener(move |this, _, _, cx| {
                this.ai.hub.set_agent_model(v, &id);
                this.touch(P_AI, cx);
            })));
        }
        el.child(div().pt(px(6.)).pb(px(2.)).text_size(px(11.5)).text_color(p.text3).child(t("settings-agent-other")))
            .child(
                h_flex()
                    .gap_2()
                    .child(div().flex_1().child(Input::new(&self.ai.cu.agent_model_input).small()))
                    .child(Button::new("agent-model-save").small().outline().label(t("settings-key-save")).on_click(cx.listener(|this, _, window, cx| this.chat_save_agent_model(window, cx)))),
            )
            .child(div().pt(px(8.)).text_size(px(11.5)).text_color(p.text3).child(tf("settings-agent-note", &[("agent", Arg::Str(v.label()))])))
    }

    /// Where the key goes: provider, and for all but DeepSeek the model (and the address for a custom one).
    pub fn render_provider(&mut self, mut el: Stateful<Div>, s: &ChatState, p: &Pal, cx: &mut Context<Self>) -> Stateful<Div> {
        el = el.child(label("settings-provider", p));
        let mut seg = h_flex().gap(px(4.)).flex_wrap();
        for (i, info) in PROVIDERS.iter().enumerate() {
            let on = info.id == s.api.provider;
            let id = info.id;
            seg = seg.child(
                div()
                    .id(("provider", i))
                    .px(px(10.))
                    .py(px(4.))
                    .rounded_full()
                    .border_1()
                    .border_color(if on { p.accent } else { p.border })
                    .when(on, |d| d.bg(p.selected))
                    .text_size(px(12.))
                    .cursor_pointer()
                    .child(provider_label(id))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if this.ai.cu.snap.api.provider == id {
                            return;
                        }
                        // Typed but not saved fields belonged to the previous provider.
                        this.ai.cu.api_base_input.update(cx, |s, cx| s.set_value("", window, cx));
                        this.ai.cu.api_model_input.update(cx, |s, cx| s.set_value("", window, cx));
                        this.ai.hub.set_api(ApiConf { provider: id, base: String::new(), model: String::new() });
                        this.touch(P_AI, cx);
                    })),
            );
        }
        el = el.child(seg);
        if s.api.provider == ApiProvider::DeepSeek {
            return el;
        }
        if s.api.provider == ApiProvider::Custom {
            let base = s.api.base();
            el = el
                .child(div().pt(px(8.)).pb(px(2.)).text_size(px(11.5)).text_color(p.text3).child(t("settings-api-base")))
                .when(!base.is_empty(), |d| d.child(div().pb(px(2.)).text_size(px(12.)).child(base)))
                .child(Input::new(&self.ai.cu.api_base_input).small());
        }
        let model = s.api.model();
        el.child(div().pt(px(8.)).pb(px(2.)).text_size(px(11.5)).text_color(p.text3).child(t("settings-api-model")))
            .when(!model.is_empty(), |d| d.child(div().pb(px(2.)).text_size(px(12.)).child(model)))
            .child(
                h_flex()
                    .gap_2()
                    .child(div().flex_1().child(Input::new(&self.ai.cu.api_model_input).small()))
                    .child(Button::new("api-save").small().outline().label(t("settings-key-save")).on_click(cx.listener(|this, _, window, cx| this.chat_save_api(window, cx)))),
            )
    }

    pub fn chat_save_agent_model(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let m = self.ai.cu.agent_model_input.read(cx).value().trim().to_string();
        let s = self.ai.cu.snap.clone();
        let v = match s.backend {
            Backend::Claude => Via::Claude,
            Backend::Codex => Via::Codex,
            _ => match s.via {
                Some(v @ (Via::Claude | Via::Codex)) => v,
                _ => return,
            },
        };
        if m.is_empty() {
            return;
        }
        self.ai.cu.agent_model_input.update(cx, |s, cx| s.set_value("", window, cx));
        self.ai.hub.set_agent_model(v, &m);
        self.touch(P_AI, cx);
    }

    /// The typed address and model (empty fields keep what is set).
    pub fn chat_save_api(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let base = self.ai.cu.api_base_input.read(cx).value().trim().to_string();
        let model = self.ai.cu.api_model_input.read(cx).value().trim().to_string();
        if base.is_empty() && model.is_empty() {
            return;
        }
        let mut api = self.ai.cu.snap.api.clone();
        // Only a custom provider has a typed address.
        if !base.is_empty() && api.provider == ApiProvider::Custom {
            api.base = base;
        }
        if !model.is_empty() {
            api.model = model;
        }
        self.ai.cu.api_base_input.update(cx, |s, cx| s.set_value("", window, cx));
        self.ai.cu.api_model_input.update(cx, |s, cx| s.set_value("", window, cx));
        self.ai.hub.set_api(api);
        self.touch(P_AI, cx);
    }
}
