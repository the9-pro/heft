//! Suggestion cards, largest first, grouped by verdict; "Keep" goes into a
//! collapsed "Leave as is" group.

use crate::ai::{Tone, verdict_label};
use crate::ai_panel::{dot, section_title, size_text, text_btn};
use crate::app::{HeftApp, P_AI, P_HOVER};
use crate::i18n::t;
use crate::theme::Pal;
use gpui_kit::assets::IconName as Ico;
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use heft_ai::{Suggestion, Verdict};

fn checkbox(id: u64, on: bool, p: &Pal) -> Stateful<Div> {
    let fg = if p.dark { rgb(0x0b1a24) } else { rgb(0xffffff) };
    div()
        .id(("ai-check", id))
        .size(px(16.))
        .mt(px(1.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(4.))
        .border_1()
        .cursor_pointer()
        .map(|d| if on { d.bg(p.accent).border_color(p.accent) } else { d.border_color(p.text3.opacity(0.7)) })
        .when(on, |d| d.child(Icon::new(Ico::Check).size_3().text_color(fg)))
}

fn domain(url: &str) -> String {
    let rest = url.split("://").nth(1).unwrap_or(url);
    rest.split('/').next().unwrap_or(rest).trim_start_matches("www.").to_string()
}

impl HeftApp {
    pub fn ai_groups(&mut self, p: &Pal, cx: &mut Context<Self>) -> Div {
        let st = self.ai.st.clone();
        let mut el = v_flex().px(px(10.)).pt(px(4.)).pb(px(14.)).gap(px(8.));
        for v in [Verdict::Safe, Verdict::ProbablySafe, Verdict::Review, Verdict::Keep] {
            let mut list: Vec<&Suggestion> = st.suggestions.iter().filter(|s| !s.dismissed && s.verdict == v).collect();
            if list.is_empty() {
                continue;
            }
            list.sort_by(|a, b| b.bytes.cmp(&a.bytes));
            let sum: u64 = list.iter().map(|s| s.bytes).sum();
            let keep = v == Verdict::Keep;
            let open = !keep || self.ai.keep_open;
            let title = if keep { t("ai-group-keep") } else { verdict_label(v) };
            let hover = p.hover;
            el = el.child(
                h_flex()
                    .id(("ai-group", v as usize))
                    .pt(px(10.))
                    .px(px(4.))
                    .gap_2()
                    .child(dot(Tone::of(v).color(p), 7.))
                    .child(section_title(title, p))
                    .child(div().text_size(px(11.)).text_color(p.text3).child(format!("{}", list.len())))
                    .child(div().flex_1())
                    .child(div().text_size(px(11.)).text_color(p.text3).child(size_text(sum)))
                    .when(keep, |d| {
                        d.cursor_pointer()
                            .rounded(px(4.))
                            .hover(move |s| s.bg(hover))
                            .child(Icon::new(if open { Ico::ChevronDown } else { Ico::ChevronRight }).size_3().text_color(p.text3))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.ai.keep_open = !this.ai.keep_open;
                                this.touch(P_AI, cx);
                            }))
                    }),
            );
            if open {
                for s in list {
                    el = el.child(self.ai_card(s, p, cx));
                }
            }
        }
        el
    }

    fn ai_card(&mut self, s: &Suggestion, p: &Pal, cx: &mut Context<Self>) -> Stateful<Div> {
        let id = s.id;
        let tone = Tone::of(s.verdict);
        let c = tone.color(p);
        let on = self.ai.checked.contains(&id);
        let shown = self.ai.show == Some(id);
        let reason_open = self.ai.open_reason.contains(&id);
        let paths_open = self.ai.open_paths.contains(&id);
        let removable = s.verdict != Verdict::Keep;
        let mut top = h_flex().gap(px(9.)).items_start();
        if removable {
            top = top.child(checkbox(id, on, p).on_click(cx.listener(move |this, _, _, cx| {
                if !this.ai.checked.remove(&id) {
                    this.ai.checked.insert(id);
                }
                this.touch(P_AI, cx);
            })));
        }
        top = top
            .child(div().flex_1().min_w_0().font_weight(FontWeight::MEDIUM).child(s.title.clone()))
            .child(div().flex_none().text_size(px(15.)).font_weight(FontWeight::SEMIBOLD).child(size_text(s.bytes)));
        let pill = div()
            .px(px(7.))
            .h(px(18.))
            .flex()
            .items_center()
            .rounded_full()
            .bg(c.opacity(0.14))
            .text_color(c)
            .text_size(px(11.))
            .font_weight(FontWeight::MEDIUM)
            .child(verdict_label(s.verdict));
        let n = s.paths.len();
        let folders = if n == 1 {
            let name = s.paths[0].file_name().map(|x| x.to_string_lossy().into_owned()).unwrap_or_else(|| s.paths[0].display().to_string());
            let path = s.paths[0].clone();
            text_btn(("ai-one", id), &name, p).truncate().on_click(cx.listener(move |this, _, _, cx| this.ai_reveal(&path, cx)))
        } else {
            text_btn(("ai-n", id), &format!("{} {}", crate::i18n::tf("ai-card-folders", &[("n", n.into())]), if paths_open { "▴" } else { "▾" }), p).on_click(cx.listener(
                move |this, _, _, cx| {
                    if !this.ai.open_paths.remove(&id) {
                        this.ai.open_paths.insert(id);
                    }
                    this.touch(P_AI, cx);
                },
            ))
        };
        let meta = h_flex()
            .gap_2()
            .pl(px(if removable { 25. } else { 0. }))
            .text_size(px(11.))
            .child(pill)
            .child(div().min_w_0().flex_1().overflow_hidden().child(folders));
        let indent = if removable { 25. } else { 0. };
        let mut body = v_flex().pl(px(indent)).gap(px(5.));
        if !s.reason.is_empty() {
            body = body.child(
                div()
                    .id(("ai-reason", id))
                    .text_size(px(12.))
                    .line_height(px(17.))
                    .text_color(p.text2)
                    .cursor_pointer()
                    .when(!reason_open, |d| d.line_clamp(2))
                    .when(crate::i18n::rtl(), |d| d.text_right())
                    .child(s.reason.clone())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if !this.ai.open_reason.remove(&id) {
                            this.ai.open_reason.insert(id);
                        }
                        this.touch(P_AI, cx);
                    })),
            );
        }
        if !s.consequence.is_empty() {
            body = body.child(
                div()
                    .text_size(px(12.))
                    .line_height(px(17.))
                    .text_color(p.text2)
                    .when(crate::i18n::rtl(), |d| d.text_right())
                    .child(div().text_size(px(11.)).text_color(p.text3).child(t("ai-card-after")))
                    .child(s.consequence.clone()),
            );
        }
        if paths_open && n > 1 {
            let mut list = v_flex().py(px(2.)).gap(px(1.));
            // The biggest ones (the hub keeps them sorted by size); the rest is a count.
            const SHOWN: usize = 30;
            let marks = self.ai.marks.clone();
            let (root, sizes) = self
                .try_tree(|t| {
                    let sizes: Vec<u64> = s.paths.iter().take(SHOWN).map(|p| marks.node_of.get(p).map_or(0, |&id| t.get(id).allocated)).collect();
                    (t.root_path().to_path_buf(), sizes)
                })
                .unwrap_or_default();
            for (i, path) in s.paths.iter().take(SHOWN).enumerate() {
                let path = path.clone();
                let text = path.strip_prefix(&root).unwrap_or(&path).display().to_string();
                // The end of a path tells more than its start.
                let len = text.chars().count();
                let text = if len > 44 { format!("…{}", text.chars().skip(len - 43).collect::<String>()) } else { text };
                let accent = p.accent;
                let size = sizes.get(i).copied().unwrap_or(0);
                list = list.child(
                    h_flex()
                        .id(("ai-path", (id as usize) << 16 | i))
                        .gap_2()
                        .text_size(px(11.5))
                        .text_color(p.text2)
                        .cursor_pointer()
                        .hover(move |s| s.text_color(accent))
                        .child(div().flex_1().min_w_0().truncate().child(text))
                        .when(size > 0, |d| d.child(div().flex_none().text_color(p.text3).child(size_text(size))))
                        .on_click(cx.listener(move |this, _, _, cx| this.ai_reveal(&path, cx))),
                );
            }
            if n > SHOWN {
                list = list.child(div().text_size(px(11.)).text_color(p.text3).child(crate::i18n::tf("ai-card-more", &[("n", (n - SHOWN).into())])));
            }
            body = body.child(list);
        }
        if let Some(url) = s.source_url.clone() {
            let accent = p.accent;
            body = body.child(
                h_flex()
                    .id(("ai-src", id))
                    .gap_1()
                    .text_size(px(11.))
                    .text_color(p.text3)
                    .cursor_pointer()
                    .hover(move |s| s.text_color(accent))
                    .child(Icon::new(Ico::ExternalLink).size_3())
                    .child(domain(&url))
                    .on_click(move |_, _, cx| cx.open_url(&url)),
            );
        }
        let first = s.paths.first().cloned();
        let title = s.title.clone();
        let ask_path = first.clone();
        let actions = h_flex()
            .pl(px(indent))
            .pt(px(2.))
            .gap(px(14.))
            .child(text_btn(("ai-show", id), t("ai-card-show"), p).when(shown, |d| d.text_color(p.accent)).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.ai.show = if this.ai.show == Some(id) { None } else { Some(id) };
                    if let (Some(path), Some(_)) = (&first, this.ai.show) {
                        this.ai_reveal(path, cx);
                    }
                    this.touch(P_AI | P_HOVER, cx);
                },
            )))
            .child(text_btn(("ai-ask", id), t("ai-card-ask"), p).on_click(cx.listener(move |this, _, window, cx| {
                let q = crate::i18n::tf("ask-group", &[("title", crate::i18n::Arg::Str(&title))]);
                this.ai_ask(&q, ask_path.clone(), window, cx);
            })))
            .child(text_btn(("ai-hide", id), t("ai-card-hide"), p).on_click(cx.listener(move |this, _, _, cx| this.ai_dismiss(id, cx))));
        let hover_bg = p.hover;
        v_flex()
            .id(("ai-card", id))
            .p(px(11.))
            .gap(px(7.))
            .rounded(px(8.))
            .border_1()
            .map(|d| {
                if on || shown {
                    d.border_color(p.accent.opacity(0.55)).bg(p.selected.opacity(0.5))
                } else {
                    d.border_color(p.border).hover(move |s| s.bg(hover_bg))
                }
            })
            .child(top)
            .child(meta)
            .child(body)
            .child(actions)
    }
}
