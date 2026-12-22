//! Bottom status bar: scan state, counters, privileged access, volume space.

use crate::app::{Elev, HeftApp};
use crate::i18n::{Arg, count, seconds, size_auto, t, tf};
use crate::theme::{pal, tabular};
use gpui_kit::assets::IconName as Ico;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

impl HeftApp {
    pub fn render_status_bar(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = pal(cx);
        let mut bar = h_flex().size_full().px(px(12.)).gap(px(10.)).text_size(px(12.)).text_color(p.text2).font_features(tabular());
        let Some(scan) = &self.scan else { return bar };
        let pr = &self.progress;
        let (state, dot) = if !pr.finished {
            (t("status-scanning"), p.accent.opacity([1., 0.6, 0.3, 0.6][(self.pulse % 4) as usize]))
        } else if pr.cancelled {
            (t("status-stopped"), p.warn)
        } else {
            (t("status-done"), p.text3)
        };
        let backend = scan.backend();
        let secs = pr.elapsed.as_secs_f64();
        let rate = if secs > 0. { (pr.files as f64 / secs) as u64 } else { 0 };
        let sep = || div().w(px(1.)).h(px(12.)).flex_none().bg(p.border);
        let item = |label: &'static str, value: String| {
            h_flex().flex_none().gap_1p5().child(div().text_color(p.text3).child(t(label))).child(value)
        };
        bar = match self.render_snap_state(&p) {
            Some(snap) => bar.child(snap),
            None => bar.child(
                h_flex()
                    .id("state")
                    .flex_none()
                    .gap_2()
                    .child(div().size(px(7.)).rounded_full().bg(dot))
                    .child(div().text_color(p.text).child(state))
                    .tooltip(move |window, cx| Tooltip::new(backend).build(window, cx)),
            ),
        };
        let system = pr.system_volumes;
        bar = bar
            .child(sep())
            .child(item("status-files", count(pr.files)))
            .child(item("status-folders", count(pr.dirs)))
            .child(sep())
            .child(item("status-size", size_auto(pr.bytes)))
            .child(item("status-allocated", size_auto(pr.allocated)).id("status-allocated").when(system > 0, |el| {
                let hint = tf("status-system-volumes", &[("size", Arg::Str(&size_auto(system)))]);
                el.tooltip(move |window, cx| Tooltip::new(hint.clone()).build(window, cx))
            }))
            .child(sep())
            .child(item("status-time", seconds(secs)))
            .child(tf("status-rate", &[("n", rate.into())]));
        let elev = match self.elev {
            Elev::Idle => None,
            Elev::Waiting => Some(t("elev-waiting")),
            Elev::Queued => Some(t("elev-queued")),
            Elev::Reading => Some(t("elev-reading")),
            Elev::Done if pr.errors > 0 => Some(t("elev-partial")),
            Elev::Done => Some(t("elev-done")),
            Elev::Declined => Some(t("elev-declined")),
            Elev::Failed => Some(t("elev-failed")),
            Elev::Restart => Some(t("elev-restart")),
        };
        if let Some(text) = elev {
            bar = bar.child(sep()).child(
                h_flex().flex_none().gap_1p5().child(Icon::new(Ico::Shield).size_3().text_color(p.accent)).child(text),
            );
        }
        // Rights do not help when the folder or its drive is not there.
        if pr.errors > 0 && !self.root_missing {
            let hint = if cfg!(target_os = "macos") {
                t("denied-hint-mac")
            } else if heft_core::elevate::active() {
                t("denied-hint-reread")
            } else {
                t("denied-hint-admin")
            };
            bar = bar.child(
                h_flex()
                    .id("errors")
                    .flex_none()
                    .h(px(20.))
                    .px(px(8.))
                    .gap_1p5()
                    .rounded_full()
                    .bg(p.warn_bg)
                    .text_color(p.warn)
                    .cursor_pointer()
                    .child(Icon::new(Ico::TriangleAlert).size_3())
                    .child(tf("denied-count", &[("n", pr.errors.into())]))
                    .tooltip(move |window, cx| Tooltip::new(hint).build(window, cx))
                    .on_click(cx.listener(|this, _, _, cx| this.elevate(cx))),
            );
        }
        if let Some(text) = self.opening_text() {
            bar = bar.child(sep()).child(div().min_w_0().truncate().child(text));
        }
        bar = bar.child(div().flex_1());
        if let Some((total, free)) = self.disk {
            bar = bar.child(
                h_flex()
                    .flex_none()
                    .gap_1p5()
                    .child(Icon::new(Ico::HardDrive).size_3().text_color(p.text3))
                    .child(free_of(free, total)),
            );
        }
        bar
    }
}

/// "120 GB free of 1 TB".
pub fn free_of(free: u64, total: u64) -> String {
    let (f, t) = (size_auto(free), size_auto(total));
    tf("free-of", &[("free", Arg::Str(&f)), ("total", Arg::Str(&t))])
}
