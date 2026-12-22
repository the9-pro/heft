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
use heft_ai::{AgentModel, ApiConf, ApiProvider, Backend, ChatState, PROVIDERS, Via};

/// Models listed as choices; the rest are found by typing.
const SHOWN: usize = 6;
/// Suggestions under the model field.
const SUGGEST: usize = 6;

/// Which model field.
#[derive(Copy, Clone)]
pub enum Pick {
    Agent(Via),
    Api,
}

impl Pick {
    fn n(self) -> usize {
        match self {
            Pick::Agent(_) => 0,
            Pick::Api => 1,
        }
    }
}

fn model_name(m: &AgentModel) -> String {
    if m.id.is_empty() {
        t("settings-agent-default").to_string()
    } else if m.label.is_empty() {
        m.id.clone()
    } else {
        m.label.clone()
    }
}

/// Items whose id or name contains every word of `q` (case ignored); ids starting with it first.
fn matches(items: &[(String, String)], q: &str) -> Vec<(String, String)> {
    let q = q.to_lowercase();
    let words: Vec<&str> = q.split_whitespace().collect();
    let mut hits: Vec<&(String, String)> = items
        .iter()
        .filter(|(id, name)| {
            let hay = format!("{} {}", id.to_lowercase(), name.to_lowercase());
            words.iter().all(|w| hay.contains(w))
        })
        .collect();
    hits.sort_by_key(|(id, _)| !id.to_lowercase().starts_with(&q));
    hits.into_iter().cloned().collect()
}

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
    heft_ai::provider_name(p).to_string()
}

/// The agent whose model the settings show (chosen, or what Auto runs through).
pub fn agent_shown(s: &ChatState) -> Option<Via> {
    match s.backend {
        Backend::Claude => Some(Via::Claude),
        Backend::Codex => Some(Via::Codex),
        Backend::Auto => s.via.filter(|v| *v != Via::Engine),
        Backend::Key => None,
    }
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
        let Some(v) = agent_shown(s) else { return el };
        // The agent's model: its own list (recommended first, a few shown), search over all of it, any name.
        let refreshing = s.refreshing.contains(&v);
        el = el.child(
            h_flex()
                .pt(px(12.))
                .pb(px(4.))
                .gap_2()
                .child(div().flex_1().text_size(px(11.)).font_weight(FontWeight::MEDIUM).text_color(p.text3).child(t("settings-agent-model")))
                .when(refreshing, |d| d.child(div().text_size(px(11.)).text_color(p.text3).child(t("settings-models-refreshing"))))
                .when(!refreshing, |d| {
                    let tip = t("settings-models-refresh");
                    d.child(
                        div()
                            .id("models-refresh")
                            .p(px(2.))
                            .rounded(px(4.))
                            .cursor_pointer()
                            .hover(move |s| s.bg(p.hover))
                            .child(Icon::new(Ico::RefreshCw).size_3().text_color(p.text3))
                            .tooltip(move |window, cx| gpui_kit::component::tooltip::Tooltip::new(tip).build(window, cx))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.ai.hub.refresh_models(v);
                                this.touch(P_AI, cx);
                            })),
                    )
                }),
        );
        let current = s.agent_model_for(v);
        let all: Vec<AgentModel> = s.harness(v).map(|h| h.models.clone()).unwrap_or_default();
        let listed: Vec<&AgentModel> = all.iter().filter(|m| m.listed).collect();
        let mut shown: Vec<AgentModel> = listed.iter().take(SHOWN).map(|m| (*m).clone()).collect();
        if !shown.iter().any(|m| m.id == current) {
            shown.push(all.iter().find(|m| m.id == current).cloned().unwrap_or(AgentModel { id: current.clone(), label: String::new(), listed: true }));
        }
        let recommended = all.first().map(|m| m.id.clone());
        for (i, m) in shown.iter().enumerate() {
            let name = model_name(m);
            let title = if Some(&m.id) == recommended.as_ref() { format!("{name} · {}", t("settings-recommended")) } else { name };
            let sub = (!m.id.is_empty() && m.id != title).then(|| m.id.clone());
            let id = m.id.clone();
            el = el.child(radio(("agent-model", i), m.id == current, title, sub, p).on_click(cx.listener(move |this, _, _, cx| {
                this.ai.hub.set_agent_model(v, &id);
                this.touch(P_AI, cx);
            })));
        }
        let more = listed.len().saturating_sub(SHOWN) + all.iter().filter(|m| !m.listed).count();
        let label_key = if more > 0 { None } else { Some("settings-agent-other") };
        el = el.child(div().pt(px(6.)).pb(px(2.)).text_size(px(11.5)).text_color(p.text3).child(match label_key {
            Some(k) => t(k).to_string(),
            None => tf("settings-models-more", &[("n", (more as i64).into())]),
        }));
        let items: Vec<(String, String)> = all.iter().filter(|m| !m.id.is_empty()).map(|m| (m.id.clone(), m.label.clone())).collect();
        let others: Vec<&str> = listed.iter().map(|m| m.id.as_str()).filter(|id| !id.is_empty() && !shown.iter().any(|x| x.id == *id)).take(2).collect();
        let ph = if others.is_empty() { items.iter().take(2).map(|m| m.0.as_str()).collect::<Vec<_>>().join(", ") } else { others.join(", ") };
        self.set_input_placeholder(0, ph, cx);
        el = self.render_suggest(el, Pick::Agent(v), &items, p, cx);
        el.child(div().pt(px(8.)).text_size(px(11.5)).text_color(p.text3).child(tf("settings-agent-note", &[("agent", Arg::Str(v.label()))])))
    }

    /// The model field with suggestions: what is typed, matched against the list by name and id (a few at
    /// most), a click or Enter picks; a name not in the list can still be used as typed.
    fn render_suggest(&mut self, mut el: Stateful<Div>, pick: Pick, items: &[(String, String)], p: &Pal, cx: &mut Context<Self>) -> Stateful<Div> {
        let input = match pick {
            Pick::Agent(_) => self.ai.cu.agent_model_input.clone(),
            Pick::Api => self.ai.cu.api_model_input.clone(),
        };
        let q = input.read(cx).value().trim().to_string();
        el = el.child(
            h_flex()
                .gap_2()
                .child(div().flex_1().child(Input::new(&input).small()))
                .child(Button::new(("model-save", pick.n())).small().outline().label(t("settings-key-save")).on_click(cx.listener(move |this, _, window, cx| this.chat_pick_model(pick, None, window, cx)))),
        );
        if q.is_empty() {
            return el;
        }
        let hits = matches(items, &q);
        let exact = items.iter().any(|m| m.0 == q);
        let mut list = v_flex().mt(px(4.)).p(px(3.)).gap(px(1.)).rounded(px(6.)).border_1().border_color(p.border).bg(p.control);
        let hover = p.hover;
        for (i, (id, name)) in hits.iter().take(SUGGEST).enumerate() {
            let id2 = id.clone();
            list = list.child(
                h_flex()
                    .id(("suggest", pick.n() * 100 + i))
                    .px(px(8.))
                    .py(px(4.))
                    .gap_2()
                    .rounded(px(4.))
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover))
                    .child(div().flex_1().min_w_0().truncate().text_size(px(12.5)).child(if name.is_empty() { id.clone() } else { name.clone() }))
                    .when(!name.is_empty() && name != id, |d| d.child(div().flex_none().max_w(px(200.)).truncate().text_size(px(11.)).text_color(p.text3).child(id.clone())))
                    .on_click(cx.listener(move |this, _, window, cx| this.chat_pick_model(pick, Some(id2.clone()), window, cx))),
            );
        }
        if !exact {
            let q2 = q.clone();
            list = list.child(
                div()
                    .id(("suggest-typed", pick.n()))
                    .px(px(8.))
                    .py(px(4.))
                    .rounded(px(4.))
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover))
                    .text_size(px(12.))
                    .text_color(p.text2)
                    .child(tf("settings-model-use", &[("name", Arg::Str(&q))]))
                    .on_click(cx.listener(move |this, _, window, cx| this.chat_pick_model(pick, Some(q2.clone()), window, cx))),
            );
        }
        el.child(list)
    }

    /// A placeholder made of real names from the list (changed after this frame, with the window).
    fn set_input_placeholder(&mut self, which: usize, ph: String, cx: &mut Context<Self>) {
        if self.ai.cu.placeholders[which] == ph {
            return;
        }
        self.ai.cu.placeholders[which] = ph.clone();
        let input = if which == 0 { self.ai.cu.agent_model_input.clone() } else { self.ai.cu.api_model_input.clone() };
        if let Some(win) = cx.windows().into_iter().next() {
            cx.defer(move |cx| {
                let _ = win.update(cx, |_, window, cx| input.update(cx, |s, cx| s.set_placeholder(ph, window, cx)));
            });
        }
    }

    /// Use a model: the one clicked, or what is typed (Enter / Save): the exact id, else the first match,
    /// else the text as typed.
    pub fn chat_pick_model(&mut self, pick: Pick, chosen: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let input = match pick {
            Pick::Agent(_) => self.ai.cu.agent_model_input.clone(),
            Pick::Api => self.ai.cu.api_model_input.clone(),
        };
        let typed = input.read(cx).value().trim().to_string();
        let s = self.ai.cu.snap.clone();
        let items: Vec<(String, String)> = match pick {
            Pick::Agent(v) => s.harness(v).map(|h| h.models.iter().filter(|m| !m.id.is_empty()).map(|m| (m.id.clone(), m.label.clone())).collect()).unwrap_or_default(),
            Pick::Api => s.api_models.iter().map(|m| (m.clone(), String::new())).collect(),
        };
        let id = match chosen {
            Some(c) => c,
            None if typed.is_empty() => return,
            None if items.iter().any(|m| m.0 == typed) => typed,
            None => matches(&items, &typed).first().map(|m| m.0.clone()).unwrap_or(typed),
        };
        input.update(cx, |s, cx| s.set_value("", window, cx));
        match pick {
            Pick::Agent(v) => self.ai.hub.set_agent_model(v, &id),
            Pick::Api => {
                let mut api = s.api.clone();
                api.model = id;
                self.ai.hub.set_api(api);
            }
        }
        self.touch(P_AI, cx);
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
                        this.ai.cu.api_base_error = None;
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
                .child(Input::new(&self.ai.cu.api_base_input).small())
                .children(self.ai.cu.api_base_error.map(|e| div().pt(px(4.)).text_size(px(12.)).text_color(p.warn).child(t(e))));
        }
        let model = s.api.model();
        el = el
            .child(div().pt(px(8.)).pb(px(2.)).text_size(px(11.5)).text_color(p.text3).child(t("settings-api-model")))
            .when(!model.is_empty(), |d| d.child(div().pb(px(2.)).text_size(px(12.)).child(model)));
        // The provider's own list (read once a key worked) for suggestions; any id can still be typed.
        let items: Vec<(String, String)> = s.api_models.iter().map(|m| (m.clone(), String::new())).collect();
        let ph = if items.is_empty() { "model-id".to_string() } else { items.iter().take(2).map(|m| m.0.as_str()).collect::<Vec<_>>().join(", ") };
        self.set_input_placeholder(1, ph, cx);
        self.render_suggest(el, Pick::Api, &items, p, cx)
    }

    /// The typed address of a custom provider.
    pub fn chat_save_api(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let base = self.ai.cu.api_base_input.read(cx).value().trim().to_string();
        let mut api = self.ai.cu.snap.api.clone();
        if base.is_empty() || api.provider != ApiProvider::Custom {
            return;
        }
        self.ai.cu.api_base_error = (!heft_ai::endpoint_ok(&base)).then_some("settings-api-base-bad");
        if self.ai.cu.api_base_error.is_some() {
            self.touch(P_AI, cx);
            return;
        }
        api.base = base;
        self.ai.cu.api_base_input.update(cx, |s, cx| s.set_value("", window, cx));
        self.ai.hub.set_api(api);
        self.touch(P_AI, cx);
    }
}
