//! "Top files" and "Extensions" tabs, filled on a background thread after the scan.

use crate::app::HeftApp;
use crate::filetype;
use crate::i18n::t;
use crate::state::share;
use crate::table::{ROW_H, state_view};
use crate::theme::{Pal, card, pal, tabular};
use gpui_kit::assets::IconName as Ico;
use gpui_kit::component::*;
use gpui_kit::*;
use crate::i18n::{count as format_count, percent_value, size as format_size};

fn waiting(running: bool, cx: &App) -> AnyElement {
    let p = pal(cx);
    let title = if running { t("panel-after-scan") } else { t("panel-empty") };
    card(&p).size_full().child(state_view(Ico::Search, title, "", &p)).into_any_element()
}

fn bar(frac: f32, p: &Pal) -> Div {
    div()
        .w(px(140.))
        .flex_none()
        .h(px(4.))
        .rounded_full()
        .bg(p.track)
        .child(div().h_full().w(relative(frac.clamp(0., 1.))).rounded_full().bg(p.accent.opacity(0.8)))
}

fn header(cols: Vec<(&'static str, Option<f32>)>, p: &Pal) -> Div {
    let mut h = h_flex()
        .h(px(32.))
        .flex_none()
        .px(px(16.))
        .gap_3()
        .text_color(p.text2)
        .text_size(px(12.))
        .border_b_1()
        .border_color(p.divider);
    for (name, w) in cols {
        h = h.child(match w {
            Some(w) => div().w(px(w)).flex_none().text_right().child(if name.is_empty() { "" } else { t(name) }),
            None => div().flex_1().child(if name.is_empty() { "" } else { t(name) }),
        });
    }
    h
}

impl HeftApp {
    pub fn render_top_files(&mut self, cx: &mut Context<Self>) -> AnyElement {
        if self.top_files.is_empty() {
            return waiting(self.running(), cx);
        }
        let p = pal(cx);
        let count = self.top_files.len();
        card(&p)
            .size_full()
            .flex()
            .flex_col()
            .font_features(tabular())
            .child(header(vec![("col-size", Some(90.)), ("", Some(140.)), ("col-path", None)], &p))
            .child(
                uniform_list(
                    "top-files",
                    count,
                    cx.processor(|this, range: std::ops::Range<usize>, _, cx| {
                        let p = pal(cx);
                        let hover = p.hover;
                        let max = this.top_files.first().map_or(1, |f| f.1.max(1));
                        range
                            .map(|ix| {
                                let (id, size, path) = this.top_files[ix].clone();
                                h_flex()
                                    .id(("top", ix))
                                    .h(px(ROW_H))
                                    .px(px(16.))
                                    .gap_3()
                                    .hover(move |s| s.bg(hover))
                                    .cursor_pointer()
                                    .child(div().w(px(90.)).flex_none().text_right().child(format_size(size, this.settings.unit)))
                                    .child(bar(share(size, max), &p))
                                    .child(div().flex_1().min_w_0().truncate().text_color(p.text2).child(path))
                                    .on_click(cx.listener(move |this, _, _, cx| this.reveal_in_tree(id, cx)))
                            })
                            .collect::<Vec<_>>()
                    }),
                )
                .flex_1(),
            )
            .into_any_element()
    }

    pub fn render_extensions(&mut self, cx: &mut Context<Self>) -> AnyElement {
        if self.exts.is_empty() {
            return waiting(self.running(), cx);
        }
        let p = pal(cx);
        let count = self.exts.len();
        card(&p)
            .size_full()
            .flex()
            .flex_col()
            .font_features(tabular())
            .child(header(
                vec![("col-extension", None), ("col-size", Some(90.)), ("col-allocated", Some(90.)), ("col-files", Some(90.)), ("", Some(200.))],
                &p,
            ))
            .child(
                uniform_list(
                    "exts",
                    count,
                    cx.processor(|this, range: std::ops::Range<usize>, _, cx| {
                        let p = pal(cx);
                        let hover = p.hover;
                        let total: u64 = this.exts.iter().map(|e| e.size).sum::<u64>().max(1);
                        let unit = this.settings.unit;
                        range
                            .map(|ix| {
                                let e = &this.exts[ix];
                                let name = if e.ext.is_empty() { "—".to_string() } else { format!(".{}", e.ext) };
                                let cat = filetype::of(&format!("x.{}", e.ext));
                                let num = |s: String| div().w(px(90.)).flex_none().text_right().child(s);
                                let frac = share(e.size, total);
                                h_flex()
                                    .id(("ext", ix))
                                    .h(px(ROW_H))
                                    .px(px(16.))
                                    .gap_3()
                                    .hover(move |s| s.bg(hover))
                                    .child(
                                        h_flex()
                                            .flex_1()
                                            .min_w_0()
                                            .gap_2()
                                            .child(div().size(px(8.)).flex_none().rounded(px(2.)).bg(cat.color()))
                                            .child(div().truncate().child(name))
                                            .child(div().text_size(px(12.)).text_color(p.text3).child(cat.label())),
                                    )
                                    .child(num(format_size(e.size, unit)))
                                    .child(num(format_size(e.allocated, unit)).text_color(p.text2))
                                    .child(num(format_count(e.files)).text_color(p.text2))
                                    .child(
                                        h_flex()
                                            .w(px(200.))
                                            .flex_none()
                                            .gap_2()
                                            .child(bar(frac, &p))
                                            .child(div().flex_1().text_right().text_size(px(12.)).text_color(p.text2).child(percent_value(frac as f64 * 100., 1))),
                                    )
                            })
                            .collect::<Vec<_>>()
                    }),
                )
                .flex_1(),
            )
            .into_any_element()
    }
}
