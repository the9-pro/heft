//! The toolbar: navigation, view, panels, tabs, search.

use crate::app::{Elev, HeftApp, P_ALL, P_TABLE, P_TOOLBAR, Tab};
use crate::fit::{label_cap, text_w};
use crate::i18n::t;
use crate::state::{Mode, UNITS};
use crate::theme::{Pal, pal};
use gpui_kit::assets::IconName as Ico;
use gpui_kit::component::button::Button;
use gpui_kit::component::input::Input;
use gpui_kit::component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use heft_core::fmt::Unit;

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

/// Tabs above the table and their catalog keys.
const TABS: [(Tab, &str); 3] = [(Tab::Tree, "tab-tree"), (Tab::TopFiles, "tab-top-files"), (Tab::Extensions, "tab-extensions")];
/// No label of a segment is wider.
const LABEL_MAX: f32 = 150.;

/// `w`: the width of the label; cut to `cap` it goes to the tooltip.
fn segment(id: impl Into<ElementId>, label: &str, w: f32, active: bool, strong: bool, cap: f32, p: &Pal) -> Stateful<Div> {
    let text = p.text;
    let full = SharedString::from(label.to_string());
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
        .when(w > cap || w >= LABEL_MAX, |d| {
            let full = full.clone();
            d.tooltip(move |window, cx| Tooltip::new(full.clone()).build(window, cx))
        })
        .child(div().max_w(px(cap.min(LABEL_MAX))).truncate().child(full))
}

fn key(mac: &'static str, other: &'static str) -> &'static str {
    if cfg!(target_os = "macos") { mac } else { other }
}

impl HeftApp {
    fn set_unit(&mut self, u: Unit, cx: &mut Context<Self>) {
        self.settings.unit = u;
        self.settings.save();
        self.request_map(cx);
        self.touch(P_ALL, cx);
    }

    pub fn render_toolbar(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = pal(cx);
        let running = self.running();
        // What gives way when the window is narrow, in this order: the search box shrinks to the width of
        // its hint, the administrator button keeps only its icon (its label goes to the tooltip), the units
        // become one button with a menu, the assistant's chip keeps only its icon, then the longest segment
        // labels end in "…". Labels are measured in the current language; each segment takes 14 px besides
        // its label; what is always there takes 324: 6 icons, 14 gaps of 6, 3 separators, the paddings of
        // the bar and of two segmented controls.
        let mut label_w = |s: &str, bold: bool| text_w(window, s, 12., if bold { FontWeight::SEMIBOLD } else { FontWeight::NORMAL });
        let search_min = (label_w(t("search-placeholder"), false) + 52.).clamp(110., 240.);
        let findings = !self.ai.marks.by_node.is_empty() || self.settings.findings_only;
        let budget = self.win_size.0 - 324. - if findings { 38. } else { 0. } - search_min;
        let mode_w = Mode::ALL.map(|m| label_w(m.label(), false).min(LABEL_MAX));
        let tab_w = TABS.map(|(_, k)| label_w(t(k), true).min(LABEL_MAX));
        let unit_w = UNITS.map(|(_, k)| label_w(t(k), false).min(LABEL_MAX));
        let unit_btn = unit_w.iter().fold(0f32, |a, w| a.max(*w)) + 42.;
        let has_admin = heft_core::elevate::available() || self.elev == Elev::Waiting;
        let admin_label = if self.elev == Elev::Waiting { t("toolbar-admin-waiting") } else { t("toolbar-admin") };
        let admin_w = label_w(admin_label, false) + 46.;
        let working = self.ai.working();
        // While the assistant works the chip shows a live text: a fixed room, so the bar does not jump.
        let chip_dot = if working || self.snap.offer && !self.settings.ai_panel { 13. } else { 0. };
        let chip_w = if working { 200. } else { label_w(&self.ai_chip_label(), true) + 46. + chip_dot };
        let seg = |w: &[f32]| w.iter().map(|w| w + 14.).sum::<f32>();
        let need = |fold: &[bool; 3]| {
            seg(&mode_w)
                + seg(&tab_w)
                + if fold[1] { unit_btn } else { seg(&unit_w) + 10. }
                + if !has_admin { 0. } else if fold[0] { 44. } else { admin_w + 6. }
                + if fold[2] { 38. + chip_dot } else { chip_w }
        };
        let mut fold = [false; 3];
        for i in 0..fold.len() {
            if need(&fold) > budget {
                fold[i] = true;
            }
        }
        let [admin_short, one_unit, chip_short] = fold;
        let mut widths = [mode_w, tab_w].concat();
        if !one_unit {
            widths.extend(unit_w);
        }
        let room = budget - need(&fold) + widths.iter().sum::<f32>();
        let cap = label_cap(&widths, room);
        // Narrower than that even with the shortest labels: the search box gives way too, down to 110 px.
        let search_w = (search_min + room - widths.iter().map(|w| w.min(cap)).sum::<f32>()).clamp(110., 240.);
        let mut modes = segmented(&p);
        for (i, m) in Mode::ALL.into_iter().enumerate() {
            modes = modes.child(
                segment(("mode", i), m.label(), mode_w[i], self.settings.mode == m, false, cap, &p)
                    .on_click(cx.listener(move |this, _, _, cx| this.set_mode(m, cx))),
            );
        }
        let now = self.settings.unit;
        let units = if one_unit {
            let this = cx.weak_entity();
            Button::new("unit-menu")
                .outline()
                .h(px(32.))
                .w(px(unit_btn))
                .flex_none()
                .text_size(px(12.))
                .label(UNITS.iter().find(|u| u.0 == now).map_or("", |u| t(u.1)))
                .dropdown_caret(true)
                .dropdown_menu(move |mut menu, _, _| {
                    for (u, name) in UNITS {
                        let this = this.clone();
                        menu = menu.item(PopupMenuItem::new(t(name)).checked(u == now).on_click(move |_, _, cx| {
                            let _ = this.update(cx, |this, cx| this.set_unit(u, cx));
                        }));
                    }
                    menu
                })
                .into_any_element()
        } else {
            let mut units = segmented(&p);
            for (i, (u, name)) in UNITS.into_iter().enumerate() {
                units = units.child(
                    segment(("unit", i), t(name), unit_w[i], now == u, false, cap, &p)
                        .on_click(cx.listener(move |this, _, _, cx| this.set_unit(u, cx))),
                );
            }
            units.into_any_element()
        };
        let mut tabs = segmented(&p);
        for (i, (tab, name)) in TABS.into_iter().enumerate() {
            tabs = tabs.child(
                segment(("tab", i), t(name), tab_w[i], self.tab == tab, true, cap, &p)
                    .on_click(cx.listener(move |this, _, _, cx| this.set_tab(tab, cx))),
            );
        }
        let sep = || div().w(px(1.)).h(px(20.)).mx(px(2.)).flex_none().bg(p.border);
        // The scan that brings a snapshot up to date can be stopped as well.
        let scan_btn = if running || self.snap.refresh.is_some() {
            icon_btn("stop", Ico::Square, format!("{} (Esc)", t("toolbar-stop")), false, &p).on_click(cx.listener(|this, _, _, cx| this.stop(cx)))
        } else {
            icon_btn("rescan", Ico::RefreshCw, format!("{} (F5)", t("toolbar-rescan")), false, &p)
                .on_click(cx.listener(|this, _, _, cx| this.rescan(cx)))
        };
        let admin = has_admin.then(|| {
            let waiting = self.elev == Elev::Waiting;
            let admin_tip = if admin_short { format!("{}: {}", t("toolbar-admin"), t("toolbar-admin-tip")) } else { t("toolbar-admin-tip").to_string() };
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
                .when(!admin_short, |d| d.child(admin_label))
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
            .when(findings, |el| {
                el.child(
                    icon_btn("ai-only", Ico::Sparkles, t("toolbar-findings-only").to_string(), self.settings.findings_only, &p).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.settings.findings_only = !this.settings.findings_only;
                            this.refilter(cx);
                            this.touch(P_TOOLBAR | P_TABLE, cx);
                        }),
                    ),
                )
            })
            .child(sep())
            .child(tabs)
            .child(div().flex_1().min_w_0())
            .children(admin)
            .child(self.render_ai_chip(chip_short, &p, cx).when(working, |d| d.max_w(px(chip_w))))
            .child(
                div().w(px(search_w)).min_w(px(110.)).flex_shrink(1.).child(
                    Input::new(&self.filter).prefix(Icon::new(Ico::Search).size_4().text_color(p.text3)).cleanable(true),
                ),
            )
    }
}
