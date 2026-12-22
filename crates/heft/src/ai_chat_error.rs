//! The error card of the chat: what happened in the words of what ran the turn (the API provider or the
//! agent), the first line of its own message, and the one thing to do about it.

use crate::ai_chat::Sheet;
use crate::ai_chat_rows::mono_box;
use crate::app::{HeftApp, P_AI};
use crate::i18n::{Arg, t, tf};
use crate::theme::Pal;
use gpui_kit::assets::IconName as Ico;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use heft_ai::{ApiProvider, ChatState, ErrorKind, Trouble, Via, provider_name, trouble};

/// Longer messages (in bytes) are cut on the card and whole under "Details".
const SHOWN: usize = 240;
const TOP_UP_DEEPSEEK: &str = "https://platform.deepseek.com/top_up";

#[derive(Clone)]
pub struct ErrorCard {
    pub trouble: Trouble,
    /// The text says why the agent cannot run and what to do, which is still so.
    pub setup: bool,
    /// None: the engine with an API key.
    agent: Option<&'static str>,
    /// None: not known any more (a reopened conversation).
    provider: Option<ApiProvider>,
    text: SharedString,
}

impl ErrorCard {
    pub fn new(c: &ChatState, id: u64, kind: ErrorKind, text: &str, last: bool) -> ErrorCard {
        let agent = c.chat_via.or(c.via).filter(|v| *v != Via::Engine).map(Via::label);
        let provider = c.failed.iter().find(|f| f.0 == id).map(|f| f.1);
        let setup = last && c.via.and_then(|v| c.agent_problem(v)).is_some_and(|p| p == text);
        ErrorCard { trouble: trouble(kind, text, agent.is_some()), setup, agent, provider, text: crate::crash::redact(text).into() }
    }

    fn title(&self) -> String {
        let provider = self.provider.map_or_else(|| t("err-provider-any"), provider_name);
        let who = self.agent.unwrap_or(provider);
        let named = |key| tf(key, &[("provider", Arg::Str(provider))]);
        let agent = |key| tf(key, &[("agent", Arg::Str(who))]);
        // DeepSeek keeps its own texts (translated everywhere).
        let deepseek = self.provider == Some(ApiProvider::DeepSeek);
        match self.trouble {
            Trouble::KeyMissing if deepseek => t("err-nokey-title").to_string(),
            Trouble::KeyMissing => named("err-nokey-title-api"),
            Trouble::KeyRefused => named("err-key-refused-title"),
            Trouble::Balance => named("err-balance-title"),
            Trouble::Limit => tf("err-limit-title", &[("who", Arg::Str(who))]),
            Trouble::Network if deepseek => t("err-network-title").to_string(),
            Trouble::Network => named("err-network-title-api"),
            Trouble::SignIn => agent("err-signin-title"),
            Trouble::Other if self.agent.is_some() => agent("err-agent-title"),
            Trouble::Other => t("err-other-title").to_string(),
        }
    }

    fn body(&self) -> Option<String> {
        Some(match self.trouble {
            Trouble::KeyMissing => t("err-nokey-body").to_string(),
            Trouble::KeyRefused => t("err-key-refused-body").to_string(),
            Trouble::Balance => t("err-balance-body").to_string(),
            Trouble::Limit => t("err-limit-body").to_string(),
            Trouble::Network => t("err-network-body").to_string(),
            Trouble::SignIn => tf("err-signin-body", &[("agent", Arg::Str(self.agent.unwrap_or("")))]),
            Trouble::Other if self.agent.is_some() => return None,
            Trouble::Other => t("err-other-body").to_string(),
        })
    }
}

/// The chosen agent is not there, not signed in or cannot be used: said on the card itself.
fn render_setup_error(app: &WeakEntity<HeftApp>, p: &Pal, id: u64, text: SharedString) -> Div {
    let (w, w2) = (app.clone(), app.clone());
    v_flex()
        .gap(px(6.))
        .px(px(12.))
        .py(px(10.))
        .rounded(px(10.))
        .bg(p.warn_bg)
        .border_1()
        .border_color(p.warn.opacity(0.35))
        .child(
            h_flex()
                .gap_2()
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(Icon::new(Ico::CircleAlert).size_4().text_color(p.warn))
                .child(t("err-setup-title")),
        )
        .child(div().text_size(px(12.5)).text_color(p.text2).child(text))
        .child(
            h_flex()
                .gap_2()
                .child(Button::new(("err-again", id as usize)).small().primary().label(t("err-retry")).on_click(move |_, _, cx| {
                    let _ = w.update(cx, |this, cx| {
                        this.ai.hub.retry();
                        this.touch(P_AI, cx);
                    });
                }))
                .child(Button::new(("err-settings", id as usize)).small().outline().label(t("err-setup-settings")).on_click(move |_, _, cx| {
                    let _ = w2.update(cx, |this, cx| this.chat_sheet(Sheet::Settings, cx));
                })),
        )
}

pub fn render_error(app: &WeakEntity<HeftApp>, p: &Pal, id: u64, card: ErrorCard, last: bool, open: bool) -> Div {
    if card.setup {
        return render_setup_error(app, p, id, card.text);
    }
    let key = matches!(card.trouble, Trouble::KeyMissing | Trouble::KeyRefused);
    let missing = card.trouble == Trouble::KeyMissing;
    let long = card.text.len() > SHOWN;
    let (w, w2, w3) = (app.clone(), app.clone(), app.clone());
    v_flex()
        .gap(px(6.))
        .px(px(12.))
        .py(px(10.))
        .rounded(px(10.))
        .bg(p.warn_bg)
        .border_1()
        .border_color(p.warn.opacity(0.35))
        .child(
            h_flex()
                .gap_2()
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(Icon::new(if key { Ico::KeyRound } else { Ico::CircleAlert }).size_4().flex_none().text_color(p.warn))
                .child(div().min_w_0().child(card.title())),
        )
        .children(card.body().map(|b| div().text_size(px(12.5)).text_color(p.text2).child(b)))
        .when(missing, |d| d.child(div().text_size(px(12.5)).text_color(p.text2).child(t("err-nokey-agents"))))
        .when(!missing, |d| d.child(div().text_size(px(11.5)).text_color(p.text3).child(dsh_app::clip(&card.text, SHOWN))))
        .child(
            h_flex()
                .gap_3()
                .flex_wrap()
                .when(key || last, |d| {
                    d.child(Button::new(("err-act", id as usize)).small().primary().label(t(if key { "err-nokey-action" } else { "err-retry" })).on_click(move |_, _, cx| {
                        let _ = w.update(cx, |this, cx| {
                            if key {
                                this.chat_sheet(Sheet::Settings, cx);
                            } else {
                                this.ai.hub.retry();
                            }
                            this.touch(P_AI, cx);
                        });
                    }))
                })
                .when(card.trouble == Trouble::Balance && card.provider == Some(ApiProvider::DeepSeek), |d| {
                    d.child(Button::new(("err-topup", id as usize)).small().outline().label(t("err-balance-action")).on_click(|_, _, cx| cx.open_url(TOP_UP_DEEPSEEK)))
                })
                .when(card.trouble == Trouble::SignIn, |d| {
                    d.child(Button::new(("err-set", id as usize)).small().outline().label(t("err-setup-settings")).on_click(move |_, _, cx| {
                        let _ = w3.update(cx, |this, cx| this.chat_sheet(Sheet::Settings, cx));
                    }))
                })
                .when(long, |d| {
                    d.child(
                        div()
                            .id(("err-more", id as usize))
                            .text_size(px(11.5))
                            .text_color(p.text3)
                            .cursor_pointer()
                            .child(t(if open { "err-hide-details" } else { "err-details" }))
                            .on_click(move |_, _, cx| {
                                let _ = w2.update(cx, |this, cx| this.chat_toggle(2, id, cx));
                            }),
                    )
                }),
        )
        .when(open && long, |d| d.child(mono_box(card.text.to_string(), p)))
}
