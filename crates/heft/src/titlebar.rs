//! Title bar: the logo (back to the start screen), the version, the scanned path as crumbs.

use crate::app::HeftApp;
use crate::fit::{hidden_middle, text_w};
use crate::i18n::{shown, t};
use crate::theme::pal;
use gpui_kit::assets::IconName as Ico;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::path::PathBuf;

/// What a crumb takes besides its text: its padding, the separator and the gaps.
const CRUMB: f32 = 18.;

impl HeftApp {
    pub fn render_title_bar(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = pal(cx);
        // The library's bar takes the width of its content and would push the window's buttons
        // out, so the row is limited here: padding, the buttons, some bar left to drag by.
        let row = (self.win_size.0 - if cfg!(target_os = "macos") { 80. } else { 12. + 3. * 34. } - 40.).max(100.);
        let normal = FontWeight::NORMAL;
        let mut head = text_w(window, "Heft", 13., FontWeight::SEMIBOLD) + text_w(window, &crate::version::label(), 11., normal) + 80.;
        if self.ver.ready {
            head += text_w(window, t("version-restart"), 11., normal) + 44.;
        }
        let room = (row - head).max(60.);
        // (index, folder, text, width)
        let mut comps: Vec<(usize, PathBuf, String, f32)> = Vec::new();
        let mut acc = PathBuf::new();
        for (i, comp) in self.root_path.iter().flat_map(|r| r.components()).enumerate() {
            acc.push(comp.as_os_str());
            if matches!(comp, std::path::Component::Prefix(_)) {
                // "C:" alone means the current directory on C; the crumb must point at the drive root.
                acc.push(std::path::MAIN_SEPARATOR_STR);
            }
            let text = comp.as_os_str().to_string_lossy();
            let text = shown(text.trim_end_matches(['\\', '/'])).into_owned();
            if !text.is_empty() {
                let w = text_w(window, &text, 12., normal) + CRUMB;
                comps.push((i, acc.clone(), text, w));
            }
        }
        let widths: Vec<f32> = comps.iter().map(|c| c.3).collect();
        let hidden = hidden_middle(&widths, 30., room);
        let others: f32 = widths.iter().enumerate().filter(|(i, _)| !hidden.contains(i) && i + 1 < widths.len()).map(|x| x.1).sum();
        let last_w = (room - others - if hidden.is_empty() { 0. } else { 30. }).max(40.);
        let sep = || div().flex_none().text_color(p.text3).child("›");
        let mut crumbs = h_flex().gap_0p5().flex_1().min_w_0().overflow_hidden().whitespace_nowrap().text_size(px(12.));
        for (n, (i, target, text, _)) in comps.into_iter().enumerate() {
            if hidden.contains(&n) {
                if n == hidden.start {
                    let full = self.root_path.as_ref().map(|r| shown(&r.display().to_string()).into_owned()).unwrap_or_default();
                    crumbs = crumbs.child(sep()).child(
                        div()
                            .id("crumb-more")
                            .flex_none()
                            .px_1()
                            .text_color(p.text3)
                            .child("…")
                            .tooltip(move |window, cx| Tooltip::new(full.clone()).build(window, cx)),
                    );
                }
                continue;
            }
            crumbs = crumbs.when(n > 0, |d| d.child(sep())).child(
                div()
                    .id(("crumb", i))
                    .flex_none()
                    .px_1()
                    .rounded(px(4.))
                    .cursor_pointer()
                    .text_color(p.text2)
                    .when(n + 1 == widths.len(), |d| d.max_w(px(last_w)).truncate())
                    .hover(|s| s.bg(p.hover).text_color(p.text))
                    .child(text)
                    .on_click(cx.listener(move |this, _, _, cx| this.start_scan(target.clone(), cx))),
            );
        }
        TitleBar::new().child(
            h_flex()
                .gap_3()
                .min_w_0()
                .max_w(px(row))
                .child(
                    h_flex()
                        .id("logo")
                        .flex_none()
                        .gap_2()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| this.go_home(cx)))
                        .child(Icon::new(Ico::ChartPie).size_4().text_color(p.accent))
                        .child(div().font_weight(FontWeight::SEMIBOLD).child("Heft")),
                )
                .child(self.render_version(&p, cx))
                .child(crumbs),
        )
    }
}
