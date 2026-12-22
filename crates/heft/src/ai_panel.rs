//! The Insights panel (what can be freed, what takes the space, the
//! suggestion cards, the selection footer) and the assistant chip in the toolbar.

use crate::app::{HeftApp, P_AI};
use crate::i18n::t;
use crate::theme::{Pal, card, pal, tabular};
use gpui_kit::assets::IconName as Ico;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use heft_ai::{Phase, Verdict};
pub fn size_text(b: u64) -> String {
    crate::i18n::size_auto(b)
}

/// Small coloured dot.
pub fn dot(c: Hsla, d: f32) -> Div {
    div().size(px(d)).flex_none().rounded_full().bg(c)
}

/// Quiet text button used on cards and in the panel.
pub fn text_btn(id: impl Into<ElementId>, label: &str, p: &Pal) -> Stateful<Div> {
    let text = p.text;
    div()
        .id(id.into())
        .text_size(px(12.))
        .text_color(p.text2)
        .cursor_pointer()
        .hover(move |s| s.text_color(text))
        .child(label.to_string())
}

/// Small icon button without a frame (panel header).
fn head_btn(id: &'static str, icon: Ico, tip: &'static str, p: &Pal) -> Stateful<Div> {
    let hover = p.hover;
    div()
        .id(id)
        .size(px(26.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(5.))
        .cursor_pointer()
        .hover(move |s| s.bg(hover))
        .child(Icon::new(icon).size_3p5().text_color(p.text2))
        .tooltip(move |window, cx| Tooltip::new(t(tip)).build(window, cx))
}

pub fn section_title(text: &str, p: &Pal) -> Div {
    div().text_size(px(11.)).font_weight(FontWeight::MEDIUM).text_color(p.text3).child(text.to_string())
}

impl HeftApp {
    fn pulse_alpha(&self) -> f32 {
        [1., 0.55, 0.25, 0.55][(self.ai.pulse % 4) as usize]
    }

    /// Text of the chip while the assistant does not work.
    pub fn ai_chip_label(&self) -> String {
        let freeable = self.ai.freeable();
        match self.ai.st.status.phase {
            Phase::Error => t("ai-chip-error").to_string(),
            _ if freeable > 0 => crate::i18n::tf("ai-chip-freeable", &[("size", crate::i18n::Arg::Str(&size_text(freeable)))]),
            _ => t("ai-chip").to_string(),
        }
    }

    /// The only always-visible trace of the assistant: state, live status, or the freeable total.
    /// `short`: only the icon, there is no room; the text goes to the tooltip.
    pub fn render_ai_chip(&mut self, short: bool, p: &Pal, cx: &mut Context<Self>) -> Stateful<Div> {
        let s = &self.ai.st.status;
        let freeable = self.ai.freeable();
        let (icon_c, text_c) = match s.phase {
            Phase::Error => (p.warn, p.warn),
            Phase::Working => (p.accent, p.text),
            _ if freeable > 0 => (p.v_safe, p.v_safe),
            Phase::Offline | Phase::Starting => (p.text3, p.text2),
            Phase::Idle => (p.accent, p.text2),
        };
        let mut chip = h_flex()
            .id("ai-chip")
            .h(px(32.))
            .flex_none()
            .max_w(px(260.))
            .px(px(10.))
            .gap(px(7.))
            .rounded(px(6.))
            .border_1()
            .border_color(p.border)
            .text_size(px(12.))
            .text_color(text_c)
            .font_features(tabular())
            .cursor_pointer()
            .when(self.settings.ai_panel, |d| d.bg(p.seg_active))
            .hover({
                let c = p.control;
                move |st| st.bg(c)
            })
            .child(Icon::new(Ico::Sparkles).size_4().flex_none().text_color(icon_c));
        chip = match s.phase {
            Phase::Working => {
                let text = if s.text.is_empty() { t("ai-thinking").to_string() } else { crate::ai_labels::status_line(&s.text) };
                chip.child(dot(p.accent.opacity(self.pulse_alpha()), 6.))
                    .when(!short, |d| d.child(div().min_w_0().truncate().child(text)))
                    .when(!short && s.steps > 0, |d| d.child(div().flex_none().text_color(p.text3).child(format!("{}", s.steps))))
            }
            _ if short => chip,
            _ => chip.child(div().min_w_0().truncate().when(freeable > 0, |d| d.font_weight(FontWeight::MEDIUM)).child(self.ai_chip_label())),
        };
        // The offer to analyse again waits in the closed panel.
        let chip = chip.when(self.snap.offer && !self.settings.ai_panel, |d| d.child(dot(p.accent, 6.)));
        let tip = match s.phase {
            Phase::Error | Phase::Starting if !s.text.is_empty() => s.text.clone(),
            Phase::Offline => t("ai-offline-tip").to_string(),
            _ if short && s.phase != Phase::Working => self.ai_chip_label(),
            _ => t("ai-insights").to_string(),
        };
        chip.tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
            .on_click(cx.listener(|this, _, _, cx| this.toggle_ai_panel(cx)))
    }

    pub fn render_ai_panel(&mut self, cx: &mut Context<Self>) -> AnyElement {
        let p = pal(cx);
        if self.ai.chat {
            return self.render_ai_chat(&p, cx);
        }
        let head = h_flex()
            .h(px(40.))
            .flex_none()
            .pl(px(12.))
            .pr(px(6.))
            .gap_1()
            .border_b_1()
            .border_color(p.divider)
            .child(Icon::new(Ico::Sparkles).size_4().text_color(p.accent))
            .child(div().pl_1().font_weight(FontWeight::SEMIBOLD).child(t("ai-insights")))
            .child(div().flex_1())
            .child(
                Button::new("ai-chat")
                    .small()
                    .ghost()
                    .icon(Icon::new(Ico::MessageCircle))
                    .label(t("ai-chat"))
                    .on_click(cx.listener(|this, _, window, cx| this.ai_open_chat(window, cx))),
            )
            .child(head_btn("ai-close", Ico::X, "close", &p).on_click(cx.listener(|this, _, _, cx| this.toggle_ai_panel(cx))));
        let body = v_flex()
            .id("ai-body")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .children(self.render_offer(&p, cx))
            .children(self.render_panel_tip(cx))
            .child(self.ai_header(&p, cx))
            .children(self.ai_space(&p, cx))
            .child(self.ai_groups(&p, cx));
        card(&p).size_full().flex().flex_col().font_features(tabular()).child(head).child(body).children(self.ai_footer(&p, cx)).into_any_element()
    }

    /// "Can be freed": the total, the stacked bar and its legend; or the empty and working states.
    fn ai_header(&mut self, p: &Pal, cx: &mut Context<Self>) -> Div {
        let st = self.ai.st.clone();
        let s = &st.status;
        let parts = [Verdict::Safe, Verdict::ProbablySafe, Verdict::Review].map(|v| (v, st.reclaimable(v)));
        let flagged: u64 = parts.iter().map(|x| x.1).sum();
        let mut el = v_flex().px(px(14.)).pt(px(14.)).pb(px(14.)).gap(px(10.)).border_b_1().border_color(p.divider);
        // A question asked while the assistant starts: said at once, and it can be taken back.
        let waiting = s.phase != Phase::Working && self.ai.cu.snap.waiting;
        let ask_key = self.ai.cu.snap.needs_key();
        if waiting {
            el = el.child(
                h_flex()
                    .gap_2()
                    .text_size(px(12.))
                    .child(dot(p.accent, 7.))
                    .child(div().flex_1().min_w_0().text_color(p.text).child(t("ai-waiting")))
                    .child(Button::new("ai-stop").xsmall().outline().label(t("ai-stop")).on_click(cx.listener(|this, _, _, _| this.ai.hub.stop()))),
            );
        } else if s.phase == Phase::Working {
            el = el.child(
                h_flex()
                    .gap_2()
                    .text_size(px(12.))
                    .child(dot(p.accent.opacity(self.pulse_alpha()), 7.))
                    .child(div().flex_1().min_w_0().truncate().text_color(p.text).child(if s.text.is_empty() {
                        t("ai-thinking").to_string()
                    } else {
                        crate::ai_labels::status_line(&s.text)
                    }))
                    .when(s.steps > 0, |d| d.child(div().text_color(p.text3).child(crate::i18n::tf("ai-steps", &[("n", s.steps.into())]))))
                    .child(
                        Button::new("ai-stop")
                            .xsmall()
                            .outline()
                            .label(t("ai-stop"))
                            .on_click(cx.listener(|this, _, _, _| this.ai.hub.stop())),
                    ),
            );
        } else if matches!(s.phase, Phase::Error | Phase::Starting) && !s.text.is_empty() {
            let c = if s.phase == Phase::Error { p.warn } else { p.text2 };
            el = el.child(
                h_flex()
                    .id("ai-status")
                    .when(ask_key, |d| d.cursor_pointer().on_click(cx.listener(|this, _, _, cx| this.chat_sheet(crate::ai_chat::Sheet::Settings, cx))))
                    .gap_2()
                    .px(px(8.))
                    .py(px(6.))
                    .rounded(px(6.))
                    .bg(if s.phase == Phase::Error { p.warn_bg } else { p.hover })
                    .text_size(px(12.))
                    .text_color(c)
                    .child(Icon::new(if s.phase == Phase::Error { Ico::TriangleAlert } else { Ico::Info }).size_3p5().flex_none())
                    .child(div().flex_1().min_w_0().child(s.text.clone())),
            );
        }
        if flagged == 0 {
            if waiting || s.phase == Phase::Working {
                return el;
            }
            let quick = |id: &'static str, label: &'static str| {
                let hover = p.hover;
                div()
                    .id(id)
                    .h(px(26.))
                    .px(px(10.))
                    .flex()
                    .items_center()
                    .rounded_full()
                    .border_1()
                    .border_color(p.border)
                    .text_size(px(12.))
                    .text_color(p.text2)
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover))
                    .child(t(label))
            };
            return el
                .child(section_title(t("ai-can-free"), p))
                .child(div().text_size(px(13.)).text_color(p.text2).child(t("ai-nothing-yet")))
                .child(
                    Button::new("ai-analyze")
                        .primary()
                        .icon(Icon::new(Ico::Sparkles))
                        .label(t("ai-analyze"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.ai.hub.analyze();
                            // Findings appear here as they are flagged; without a key, ask for it.
                            if this.ai.cu.snap.needs_key() {
                                this.chat_sheet(crate::ai_chat::Sheet::Settings, cx);
                            }
                            this.touch(P_AI, cx);
                        })),
                )
                // Automatic may have picked Claude Code or Codex: say who gets the names before the first turn.
                .children(crate::ai_chat_backend::via_line(&self.ai.cu.snap).map(|via| {
                    div()
                        .id("ai-analyze-via")
                        .text_size(px(11.5))
                        .text_color(p.text3)
                        .cursor_pointer()
                        .child(crate::i18n::tf("ai-analyze-via", &[("via", crate::i18n::Arg::Str(&via))]))
                        .on_click(cx.listener(|this, _, _, cx| this.chat_sheet(crate::ai_chat::Sheet::Settings, cx)))
                }))
                .child(
                    h_flex()
                        .flex_wrap()
                        .gap(px(6.))
                        .child(quick("q-delete", "ask-delete").on_click(cx.listener(|this, _, w, cx| {
                            this.ai_ask(t("ask-delete"), None, w, cx)
                        })))
                        .child(quick("q-space", "ask-space").on_click(cx.listener(|this, _, w, cx| {
                            this.ai_ask(t("ask-space"), None, w, cx)
                        })))
                        .child(quick("q-folder", "ask-what-folder").on_click(cx.listener(|this, _, w, cx| {
                            let sel = this.selected.and_then(|id| this.node_path(id));
                            this.ai_ask(t("ask-what-folder"), sel, w, cx)
                        }))),
                );
        }
        let total = self.ai.freeable();
        let mut bar = h_flex().h(px(6.)).w_full().gap(px(2.)).rounded_full().overflow_hidden().bg(p.track);
        let mut legend = h_flex().gap(px(12.)).flex_wrap().text_size(px(11.)).text_color(p.text2);
        for (v, b) in parts {
            let c = crate::ai::Tone::of(v).color(p);
            if b > 0 {
                bar = bar.child(div().h_full().w(relative(b as f32 / flagged as f32)).bg(c));
            }
            legend = legend.child(
                h_flex()
                    .gap(px(5.))
                    .child(dot(c, 7.))
                    .child(crate::ai::verdict_label(v))
                    .child(div().text_color(p.text3).child(size_text(b))),
            );
        }
        el.child(section_title(t("ai-can-free"), p))
            .child(
                h_flex()
                    .items_end()
                    .gap_2()
                    .child(div().text_size(px(28.)).line_height(px(32.)).font_weight(FontWeight::SEMIBOLD).child(size_text(total)))
                    .child(div().pb(px(4.)).text_size(px(12.)).text_color(p.text3).child(t("ai-safe-and-probably"))),
            )
            .child(bar)
            .child(legend)
    }

    /// "What takes the space": plain sentences, size on the right; a click reveals the path.
    fn ai_space(&mut self, p: &Pal, cx: &mut Context<Self>) -> Option<Div> {
        let st = self.ai.st.clone();
        if st.summary.is_empty() {
            return None;
        }
        let mut el = v_flex().px(px(8.)).pt(px(12.)).pb(px(8.)).gap(px(1.)).border_b_1().border_color(p.divider);
        el = el.child(div().px(px(6.)).pb(px(4.)).child(section_title(t("ai-what-takes"), p)));
        for (i, line) in st.summary.iter().enumerate() {
            let path = line.path.clone();
            let hover = p.hover;
            el = el.child(
                h_flex()
                    .id(("ai-sum", i))
                    .px(px(6.))
                    .py(px(5.))
                    .gap_3()
                    .items_start()
                    .rounded(px(5.))
                    .text_size(px(12.5))
                    .when(path.is_some(), |d| d.cursor_pointer().hover(move |s| s.bg(hover)))
                    .child(div().flex_1().min_w_0().child(line.text.clone()))
                    .when(line.bytes > 0, |d| d.child(div().flex_none().text_color(p.text2).child(size_text(line.bytes))))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(p) = &path {
                            this.ai_reveal(p, cx);
                        }
                    })),
            );
        }
        Some(el)
    }

    /// "Selected 3 · 51 GB" and the only way to remove anything from here: the person's click.
    fn ai_footer(&mut self, p: &Pal, cx: &mut Context<Self>) -> Option<Div> {
        if self.ai.checked.is_empty() {
            let r = &self.removal;
            return (!r.paths.is_empty()).then(|| {
                let text = crate::i18n::tf("ai-removing", &[("n", (r.done + 1).min(r.total).into()), ("total", r.total.into())]);
                div().flex_none().px(px(14.)).py(px(10.)).border_t_1().border_color(p.divider).bg(p.card).text_size(px(12.)).text_color(p.text2).child(text)
            });
        }
        let (n, bytes) = self.ai.st.picked(|s| self.ai.checked.contains(&s.id));
        Some(
            h_flex()
                .flex_none()
                .px(px(14.))
                .py(px(10.))
                .gap_3()
                .border_t_1()
                .border_color(p.divider)
                .bg(p.card)
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .child(div().text_size(px(12.)).text_color(p.text2).child(crate::i18n::tf("ai-selected", &[("n", n.into())])))
                        .child(div().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).child(size_text(bytes))),
                )
                .child(
                    Button::new("ai-trash")
                        .primary()
                        .label(crate::i18n::t_os("ai-trash-selected", "ai-trash-selected-mac"))
                        .on_click(cx.listener(|this, _, window, cx| this.ai_confirm_trash(window, cx))),
                ),
        )
    }
}
