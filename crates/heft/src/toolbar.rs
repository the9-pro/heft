//! Title bar with the scanned path, and the toolbar: navigation, view, panels, tabs, search.

use crate::app::{Elev, HeftApp, P_ALL, P_TABLE, P_TOOLBAR, Tab};
use crate::i18n::t;
use crate::state::{Mode, UNITS};
use crate::theme::{Pal, pal};
use gpui_kit::assets::IconName as Ico;
use gpui_kit::component::input::Input;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::path::PathBuf;

/// A 32 px bordered square with an icon, Argus style.
pub fn icon_btn(id: &'static str, icon: Ico, tip: String, active: bool, p: &Pal) -> Stateful<Div> {
    let (control, accent) = (p.control, p.accent);
    div()
        .id(id)
        .size(px(32.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(6.))
        .border_1()
        .border_color(p.border)
        .cursor_pointer()
        .when(active, |d| d.bg(p.seg_active))
        .hover(move |s| s.bg(control))
        .child(Icon::new(icon).size_4().text_color(if active { accent } else { p.text2 }))
        .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
}

/// Container of a segmented control: slightly lighter than the window.
fn segmented(p: &Pal) -> Div {
    h_flex().h(px(32.)).flex_none().p(px(2.)).gap(px(2.)).rounded(px(6.)).bg(p.control)
}

/// Width of a 12 px toolbar label as the window's text system lays it out.
fn label_w(window: &mut Window, s: &str, bold: bool) -> f32 {
    let mut style = window.text_style();
    if bold {
        style.font_weight = FontWeight::SEMIBOLD;
    }
    let run = style.to_run(s.len());
    f32::from(window.text_system().layout_line(s, px(12.), &[run], None).width)
}

/// The widest a label may be so that all of them, each `widths[i]` wide, take at most `budget`:
/// only the longest ones are cut, each to the same width (no cut: infinity).
fn label_cap(widths: &[f32], budget: f32) -> f32 {
    if widths.iter().sum::<f32>() <= budget {
        return f32::INFINITY;
    }
    let mut sorted = widths.to_vec();
    sorted.sort_by(|a, b| b.total_cmp(a));
    // Lower the cap past the longest labels one by one until the rest fits.
    let mut rest: f32 = sorted.iter().sum();
    for (k, w) in sorted.iter().enumerate() {
        rest -= w;
        let cap = (budget - rest) / (k + 1) as f32;
        if sorted.get(k + 1).is_none_or(|next| cap >= *next) {
            return cap.max(24.);
        }
    }
    24.
}

fn segment(id: impl Into<ElementId>, label: &str, active: bool, strong: bool, max_w: f32, p: &Pal) -> Stateful<Div> {
    let text = p.text;
    div()
        .id(id.into())
        .h_full()
        .px(px(7.))
        .flex()
        .flex_none()
        .items_center()
        .rounded(px(4.))
        .text_size(px(12.))
        .cursor_pointer()
        .map(|d| {
            if active {
                d.bg(p.seg_active).text_color(p.text).when(strong, |d| d.font_weight(FontWeight::SEMIBOLD))
            } else {
                d.text_color(p.text2).hover(move |s| s.text_color(text))
            }
        })
        .child(div().max_w(px(max_w.min(150.))).truncate().child(label.to_string()))
}

fn key(mac: &'static str, other: &'static str) -> &'static str {
    if cfg!(target_os = "macos") { mac } else { other }
}

impl HeftApp {
    pub fn render_title_bar(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = pal(cx);
        let mut crumbs = h_flex().gap_0p5().min_w_0().overflow_hidden().text_size(px(12.));
        if let Some(root) = &self.root_path {
            let mut acc = PathBuf::new();
            for (i, comp) in root.components().enumerate() {
                acc.push(comp.as_os_str());
                if matches!(comp, std::path::Component::Prefix(_)) {
                    // "C:" alone means the current directory on C; the crumb must point at the drive root.
                    acc.push(std::path::MAIN_SEPARATOR_STR);
                }
                let target = acc.clone();
                let text = comp.as_os_str().to_string_lossy().trim_end_matches(['\\', '/']).to_string();
                if text.is_empty() {
                    continue;
                }
                if i > 0 {
                    crumbs = crumbs.child(div().text_color(p.text3).child("›"));
                }
                crumbs = crumbs.child(
                    div()
                        .id(("crumb", i))
                        .px_1()
                        .rounded(px(4.))
                        .cursor_pointer()
                        .text_color(p.text2)
                        .hover(|s| s.bg(p.hover).text_color(p.text))
                        .child(text)
                        .on_click(cx.listener(move |this, _, _, cx| this.start_scan(target.clone(), cx))),
                );
            }
        }
        TitleBar::new().child(
            h_flex()
                .gap_3()
                .min_w_0()
                .child(
                    h_flex()
                        .id("logo")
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

    pub fn render_toolbar(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = pal(cx);
        let running = self.running();
        // What gives way when the window is narrow, in this order: the search box shrinks to the width of
        // its hint, the administrator button keeps only its icon (its label goes to the tooltip), then the
        // longest segment labels end in "…". Labels are measured in the current language; each segment
        // takes 14 px besides its label; icons, gaps and the assistant chip about 430.
        let mut widths: Vec<f32> = Mode::ALL.iter().map(|m| label_w(window, m.label(), false)).collect();
        widths.extend(UNITS.iter().map(|u| label_w(window, t(u.1), false)));
        widths.extend(["tab-tree", "tab-top-files", "tab-extensions"].iter().map(|k| label_w(window, t(k), true)));
        let segs = widths.len() as f32 * 14.;
        let fixed = 428. + if self.ai.marks.by_node.is_empty() && !self.settings.findings_only { 0. } else { 38. };
        let search_min = (label_w(window, t("search-placeholder"), false) + 52.).clamp(110., 240.);
        let room = self.win_size.0 - fixed - segs - search_min;
        let admin_full = label_w(window, t("toolbar-admin"), false) + 46.;
        let compact = widths.iter().sum::<f32>() + admin_full > room;
        let room = room - if compact { 40. } else { admin_full };
        let seg_max = label_cap(&widths, room);
        // Narrower than that even with the shortest labels: the search box gives way too, down to 110 px.
        let search_w = (search_min + room - widths.iter().map(|w| w.min(seg_max)).sum::<f32>()).clamp(110., 240.);
        let mut modes = segmented(&p);
        for (i, m) in Mode::ALL.into_iter().enumerate() {
            modes = modes.child(
                segment(("mode", i), m.label(), self.settings.mode == m, false, seg_max, &p)
                    .on_click(cx.listener(move |this, _, _, cx| this.set_mode(m, cx))),
            );
        }
        let mut units = segmented(&p);
        for (i, (u, name)) in UNITS.into_iter().enumerate() {
            units = units.child(segment(("unit", i), t(name), self.settings.unit == u, false, seg_max, &p).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.settings.unit = u;
                    this.settings.save();
                    this.request_map(cx);
                    this.touch(P_ALL, cx);
                },
            )));
        }
        let mut tabs = segmented(&p);
        for (i, (tab, name)) in [(Tab::Tree, "tab-tree"), (Tab::TopFiles, "tab-top-files"), (Tab::Extensions, "tab-extensions")]
            .into_iter()
            .enumerate()
        {
            tabs = tabs.child(
                segment(("tab", i), t(name), self.tab == tab, true, seg_max, &p).on_click(cx.listener(move |this, _, _, cx| this.set_tab(tab, cx))),
            );
        }
        let sep = || div().w(px(1.)).h(px(20.)).mx(px(2.)).flex_none().bg(p.border);
        let scan_btn = if running {
            icon_btn("stop", Ico::Square, format!("{} (Esc)", t("toolbar-stop")), false, &p).on_click(cx.listener(|this, _, _, cx| this.stop(cx)))
        } else {
            icon_btn("rescan", Ico::RefreshCw, format!("{} (F5)", t("toolbar-rescan")), false, &p)
                .on_click(cx.listener(|this, _, _, cx| this.rescan(cx)))
        };
        let admin = (heft_core::elevate::available() || self.elev == Elev::Waiting).then(|| {
            let waiting = self.elev == Elev::Waiting;
            let admin_tip = if compact { format!("{}: {}", t("toolbar-admin"), t("toolbar-admin-tip")) } else { t("toolbar-admin-tip").to_string() };
            let control = p.control;
            h_flex()
                .id("admin")
                .h(px(32.))
                .flex_none()
                .px(px(10.))
                .gap_2()
                .rounded(px(6.))
                .border_1()
                .border_color(p.border)
                .text_size(px(12.))
                .text_color(if waiting { p.text3 } else { p.text })
                .cursor_pointer()
                .hover(move |s| s.bg(control))
                .child(Icon::new(Ico::Shield).size_4().text_color(if waiting { p.text3 } else { p.accent }))
                .when(!compact, |d| d.child(if waiting { t("toolbar-admin-waiting") } else { t("toolbar-admin") }))
                .tooltip(move |window, cx| Tooltip::new(admin_tip.clone()).build(window, cx))

                .on_click(cx.listener(|this, _, _, cx| this.elevate(cx)))
        });
        h_flex()
            .size_full()
            .px(px(8.))
            .gap(px(6.))
            .child(
                icon_btn("home", Ico::HardDrive, t("toolbar-drives").to_string(), false, &p)
                    .on_click(cx.listener(|this, _, _, cx| this.go_home(cx))),
            )
            .child(
                icon_btn("choose", Ico::FolderOpen, format!("{} ({})", t("toolbar-choose-folder"), key("Cmd+O", "Ctrl+O")), false, &p)
                    .on_click(cx.listener(|this, _, _, cx| this.choose_folder(cx))),
            )
            .child(icon_btn("up", Ico::ArrowUp, t("toolbar-scan-parent").to_string(), false, &p).on_click(cx.listener(
                |this, _, _, cx| {
                    if let Some(parent) = this.root_path.as_ref().and_then(|p| p.parent().map(|x| x.to_path_buf())) {
                        this.start_scan(parent, cx);
                    }
                },
            )))
            .child(scan_btn)
            .child(sep())
            .child(modes)
            .child(units)
            .child(sep())
            .child(
                icon_btn("show-files", Ico::Files, t("toolbar-show-files").to_string(), self.settings.show_files, &p).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.settings.show_files = !this.settings.show_files;
                        this.settings.save();
                        this.request_rows(cx);
                        this.touch(P_TOOLBAR | P_TABLE, cx);
                    }),
                ),
            )
            .child(icon_btn("treemap", Ico::LayoutGrid, t("toolbar-treemap").to_string(), self.settings.treemap, &p).on_click(cx.listener(
                |this, _, _, cx| {
                    this.settings.treemap = !this.settings.treemap;
                    this.settings.save();
                    this.request_map(cx);
                    this.touch(P_ALL, cx);
                },
            )))
            .when(!self.ai.marks.by_node.is_empty() || self.settings.findings_only, |el| {
                el.child(
                    icon_btn("ai-only", Ico::Sparkles, t("toolbar-findings-only").to_string(), self.settings.findings_only, &p).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.settings.findings_only = !this.settings.findings_only;
                            this.request_rows(cx);
                            this.touch(P_TOOLBAR | P_TABLE, cx);
                        }),
                    ),
                )
            })
            .child(sep())
            .child(tabs)
            .child(div().flex_1().min_w_0())
            .children(admin)
            .child(self.render_ai_chip(&p, cx))
            .child(
                div().w(px(search_w)).min_w(px(110.)).flex_shrink(1.).child(
                    Input::new(&self.filter).prefix(Icon::new(Ico::Search).size_4().text_color(p.text3)).cleanable(true),
                ),
            )
    }
}
