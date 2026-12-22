//! One small tip at a time: on top of the open Findings panel, else a callout
//! above the status bar on the right, clear of the map's legend; the rest wait
//! in the queue. Fades in, and out when closed.

use crate::app::{HeftApp, P_AI, P_ROOT};
use crate::i18n::t;
use crate::theme::pal;
use gpui_kit::assets::IconName as Ico;
use gpui_kit::*;
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder as _;
use std::time::{Duration, Instant};

impl HeftApp {
    /// The callout over the window.
    pub fn render_ai_tip(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let panel = self.settings.ai_panel;
        if self.scan.is_none() || panel && !self.ai.chat {
            return None;
        }
        let right = if panel { self.ai_w() + 28. } else { 16. };
        let bottom = 38. + if self.map_shown() { crate::treemap::MAP_FOOT } else { 0. };
        self.ai_tip(cx, |el| el.absolute().right(px(right)).bottom(px(bottom)).max_w(px(420.)).shadow_md())
    }

    /// The same tip as the first block of the Findings panel.
    pub fn render_panel_tip(&mut self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.ai_tip(cx, |el| el.mx(px(12.)).mt(px(12.)))
    }

    fn ai_tip(&mut self, cx: &mut Context<Self>, place: impl FnOnce(Div) -> Div) -> Option<AnyElement> {
        let tip = self.ai.current_tip()?.clone();
        let p = pal(cx);
        let closing = self.ai.tip_closing.is_some_and(|c| c.0 == tip.id);
        let id = tip.id;
        let path = tip.path.clone();
        let (accent, hover) = (p.accent, p.hover);
        let el = place(h_flex())
            .pl(px(12.))
            .pr(px(6.))
            .py(px(8.))
            .gap(px(10.))
            .items_start()
            .rounded(px(8.))
            .bg(if p.dark { rgb(0x2f3239) } else { rgb(0xffffff) })
            .border_1()
            .border_color(p.border)
            .text_size(px(12.))
            .child(Icon::new(Ico::Sparkles).mt(px(2.)).size_3p5().flex_none().text_color(p.accent))
            .child(div().flex_1().min_w_0().line_height(px(17.)).child(tip.text.clone()))
            .when_some(path, |el, path| {
                el.child(
                    div()
                        .id("tip-show")
                        .flex_none()
                        .text_color(accent)
                        .cursor_pointer()
                        .child(t("ai-card-show"))
                        .on_click(cx.listener(move |this, _, _, cx| this.ai_reveal(&path, cx))),
                )
            })
            .child(
                div()
                    .id("tip-close")
                    .size(px(18.))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(px(4.))
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover))
                    .child(Icon::new(Ico::X).size_3().text_color(p.text3))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.ai.tip_closing = Some((id, Instant::now()));
                        this.touch(P_ROOT | P_AI, cx);
                    })),
            );
        let anim = Animation::new(Duration::from_millis(220)).with_easing(ease_in_out);
        Some(if closing {
            el.with_animation(("tip-out", id), anim, |el, d| el.opacity(1. - d)).into_any_element()
        } else {
            el.with_animation(("tip-in", id), anim, |el, d| el.opacity(d)).into_any_element()
        })
    }
}
