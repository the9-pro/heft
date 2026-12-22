//! What the person sees of snapshots: the age of the shown snapshot in the
//! status bar while the refresh runs, and the offer to analyse again in the
//! Insights panel when the disk changed under the findings.

use crate::app::HeftApp;
use crate::i18n::{Arg, t, tf};
use crate::theme::Pal;
use gpui_kit::assets::IconName as Ico;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::*;
use gpui_kit::*;

/// "5 min ago", "3 h ago", "2 days ago".
pub fn age(taken: u64) -> String {
    crate::i18n::ago(crate::snapshot::now().saturating_sub(taken))
}

impl HeftApp {
    /// Status bar, in place of "Done" while a snapshot is shown.
    pub fn render_snap_state(&self, p: &Pal) -> Option<Stateful<Div>> {
        let taken = self.snap.shown?;
        let refreshing = self.snap.refresh.is_some();
        let lost = self.snap.lost && !refreshing;
        let dot = if refreshing { p.accent } else if lost { p.warn } else { p.text3 };
        let when = crate::i18n::datetime(taken as i64);
        let tip = format!(
            "{} {}",
            tf("snapshot-shown", &[("when", Arg::Str(&when))]),
            if refreshing {
                t("snapshot-refreshing")
            } else if lost {
                t("snapshot-lost-tip")
            } else {
                t("snapshot-rescan")
            }
        );
        Some(
            h_flex()
                .id("snap-state")
                .flex_none()
                .h(px(20.))
                .px(px(8.))
                .gap_2()
                .rounded_full()
                .bg(p.hover)
                .child(div().size(px(7.)).rounded_full().bg(dot))
                .child(div().text_color(p.text).child(tf("snapshot-age", &[("age", Arg::Str(&age(taken)))])))
                .children(refreshing.then(|| div().text_color(p.text3).child(t("snapshot-updating"))))
                .children(lost.then(|| div().text_color(p.warn).child(t("snapshot-lost"))))
                .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx)),
        )
    }

    /// Insights panel, on top: the disk changed in folders the analysis is about.
    pub fn render_offer(&mut self, p: &Pal, cx: &mut Context<Self>) -> Option<Div> {
        if !self.snap.offer {
            return None;
        }
        Some(
            h_flex()
                .mx(px(12.))
                .mt(px(12.))
                .px(px(10.))
                .py(px(8.))
                .gap_2()
                .rounded(px(6.))
                .bg(p.hover)
                .text_size(px(12.))
                .child(Icon::new(Ico::RefreshCw).size_3p5().flex_none().text_color(p.accent))
                .child(div().flex_1().min_w_0().text_color(p.text2).child(t("snapshot-offer")))
                .child(
                    Button::new("reanalyze")
                        .xsmall()
                        .primary()
                        .label(t("snapshot-offer-update"))
                        .on_click(cx.listener(|this, _, _, cx| this.reanalyze(cx))),
                )
                .child(
                    div()
                        .id("offer-close")
                        .flex_none()
                        .cursor_pointer()
                        .child(Icon::new(Ico::X).size_3().text_color(p.text3))
                        .on_click(cx.listener(|this, _, _, cx| this.dismiss_offer(cx))),
                ),
        )
    }
}
