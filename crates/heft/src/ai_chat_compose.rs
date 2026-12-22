//! The bottom of the chat: the messages waiting for their turn and the field for the next one.

use crate::app::{HeftApp, P_AI};
use crate::i18n::t;
use crate::theme::Pal;
use gpui_kit::assets::IconName as Ico;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::input::Textarea;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use heft_ai::ChatState;

impl HeftApp {
    pub fn render_queue(&mut self, snap: &ChatState, p: &Pal, cx: &mut Context<Self>) -> Option<Div> {
        if snap.queue.is_empty() {
            return None;
        }
        let held = snap.queue_held || !(snap.working || snap.waiting);
        let mut el = v_flex().flex_none().px(px(10.)).pt(px(6.)).gap(px(6.));
        el = el.child(
            h_flex()
                .gap(px(6.))
                .px(px(4.))
                .text_size(px(11.5))
                .text_color(p.text3)
                .child(Icon::new(Ico::Clock).size_3())
                .child(div().flex_1().child(t(if snap.queue_held { "chat-queue-held" } else if held { "chat-queue-unsent" } else { "chat-queue-waiting" })))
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
                    .child(div().flex_1().min_w_0().line_clamp(3).text_ellipsis().child(q.text.clone()))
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

    pub fn render_composer(&mut self, snap: &ChatState, p: &Pal, cx: &mut Context<Self>) -> Div {
        // One still waiting for the assistant can be stopped too.
        let working = snap.working || snap.waiting;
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
