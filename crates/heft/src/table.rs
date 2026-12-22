//! The virtualised tree table: sticky header with sort and resizable columns,
//! plain cheap rows built from `RowData` (no tree lock while painting).

use crate::actions::TREE_CTX;
use crate::app::HeftApp;
use crate::fit::Columns;
use crate::i18n::{t, t_os};
use crate::rows::{RowData, Totals};
use crate::state::{Col, Mode, share};
use crate::theme::{Pal, card, pal, tabular};
use gpui_kit::assets::IconName as Ico;
use gpui_kit::component::button::Button;
use gpui_kit::component::menu::ContextMenuExt;
use gpui_kit::component::scroll::ScrollableElement;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use heft_core::SortKey;
use crate::i18n::{count as format_count, date as format_date, percent_value, size as format_size};

pub const ROW_H: f32 = 30.;
const INDENT: f32 = 16.;

/// Centered message for the empty, scanning and error states.
pub fn state_view(icon: Ico, title: &str, hint: &str, p: &Pal) -> Div {
    v_flex()
        .size_full()
        .items_center()
        .justify_center()
        .gap_2()
        .child(Icon::new(icon).size_8().text_color(p.text3))
        .child(div().text_color(p.text2).child(title.to_string()))
        .when(!hint.is_empty(), |d| d.child(div().text_size(px(12.)).text_color(p.text3).child(hint.to_string())))
}

impl HeftApp {
    pub fn render_table(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = pal(cx);
        let count = self.rows.len();
        // A lone root row that can be expanded is a collapsed root, not an empty folder (or an empty result).
        let collapsed = self.rows.first().is_some_and(|r| r.expandable);
        let state = if count > 1 || collapsed {
            None
        } else if self.running() {
            Some(state_view(Ico::Search, t("table-scanning"), "", &p))
        } else if self.vis.first().is_some_and(|d| d.error) {
            Some(if self.root_missing {
                let retry = Button::new("retry-root").small().outline().label(t("err-retry"));
                state_view(Ico::HardDrive, t("table-missing"), t("table-missing-hint"), &p)
                    .child(retry.on_click(cx.listener(|this, _, _, cx| this.rescan(cx))))
            } else {
                state_view(Ico::TriangleAlert, t("table-unreadable"), t_os("table-unreadable-hint", "table-unreadable-hint-mac"), &p)
            })
        } else if !self.rows_done {
            None
        } else if !self.filter_text.is_empty() {
            Some(state_view(Ico::Search, t("table-no-match"), "", &p))
        } else if self.settings.findings_only {
            Some(state_view(Ico::Sparkles, t("table-no-findings"), "", &p))
        } else {
            // With only files in it and files not shown the row of the folder says enough.
            (self.root_totals.files == 0).then(|| state_view(Ico::FolderOpen, t("table-empty"), "", &p))
        };
        let list = uniform_list(
            "rows",
            count,
            cx.processor(|this, range: std::ops::Range<usize>, _window, cx| {
                let p = pal(cx);
                let data = this.row_data(range.clone());
                let cols = this.columns();
                data.into_iter().zip(range).map(|(d, ix)| this.render_row(ix, d, &cols, &p, cx)).collect::<Vec<_>>()
            }),
        )
        .size_full()
        .track_scroll(&self.scroll);
        card(&p).size_full().flex().flex_col().font_features(tabular()).child(self.render_header(&p, cx)).child(
            div()
                .id("tree")
                .key_context(TREE_CTX)
                .track_focus(&self.focus)
                .relative()
                .flex_1()
                .min_h_0()
                .map(|el| self.register_actions(el, cx))
                .child(list)
                .children(state.map(|s| div().absolute().top(px(ROW_H)).left_0().right_0().bottom_0().child(s)))
                .vertical_scrollbar(&self.scroll),
        )
    }

    fn render_header(&mut self, p: &Pal, cx: &mut Context<Self>) -> impl IntoElement {
        let arrow = |active: bool, desc: bool| {
            active.then(|| Icon::new(if desc { Ico::ChevronDown } else { Ico::ChevronUp }).size_3().text_color(p.text2))
        };
        let s = &self.settings;
        let cols = self.columns();
        let mut header = h_flex()
            .h(px(32.))
            .flex_none()
            .px(px(8.))
            .text_color(p.text2)
            .text_size(px(12.))
            .border_b_1()
            .border_color(p.divider)
            .child(
                h_flex()
                    .id("h-name")
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .pl(px(8.))
                    .gap_1()
                    .cursor_pointer()
                    .hover(|s| s.text_color(p.text))
                    .child(t("col-name"))
                    .children(arrow(s.sort == SortKey::Name, s.descending))
                    .on_click(cx.listener(|this, _, _, cx| this.sort_by(SortKey::Name, cx))),
            );
        for (i, c) in Col::ALL.into_iter().enumerate() {
            if cols.w[i] == 0. {
                continue;
            }
            let key = c.sort_key(s.mode);
            let active = s.sort == key && c != Col::Percent;
            let share_of = match s.mode {
                Mode::Size => "col-percent-tip-size",
                Mode::Allocated => "col-percent-tip-allocated",
                Mode::Files => "col-percent-tip-files",
            };
            let accent = p.accent;
            header = header.child(
                h_flex()
                    .id(("h", i))
                    .relative()
                    .w(px(cols.w[i]))
                    .flex_none()
                    .h_full()
                    .when(c != Col::Percent, |d| d.justify_end())
                    .gap_1()
                    .px(px(10.))
                    .cursor_pointer()
                    .hover(|s| s.text_color(p.text))
                    .children(arrow(active, s.descending))
                    .child(div().truncate().child(c.label()))
                    .when(c == Col::Percent, |d| d.tooltip(move |window, cx| Tooltip::new(t(share_of)).build(window, cx)))
                    .on_click(cx.listener(move |this, _, _, cx| this.sort_by(key, cx)))
                    .child(
                        div()
                            .id(("h-resize", i))
                            .absolute()
                            .left_0()
                            .top(px(8.))
                            .bottom(px(8.))
                            .w(px(4.))
                            .cursor_col_resize()
                            .border_l_1()
                            .border_color(p.divider)
                            .hover(move |s| s.border_color(accent))
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(move |this, ev: &MouseDownEvent, _, cx| {
                                    this.col_drag = Some((i, f32::from(ev.position.x), this.columns().w[i]));
                                    cx.stop_propagation();
                                }),
                            ),
                    ),
            );
        }
        header
    }

    fn render_row(&mut self, ix: usize, d: RowData, cols: &Columns, p: &Pal, cx: &mut Context<Self>) -> AnyElement {
        let s = &self.settings;
        let unit = s.unit;
        let (w, mode) = (cols.w, s.mode);
        // Everything a row says about shares follows the mode: the bar, the percent, the tint.
        let metric = mode.pick(Totals { size: d.size, allocated: d.allocated, files: d.files });
        let frac = share(metric, mode.pick(d.parent)).clamp(0., 1.);
        let root_share = share(metric, mode.pick(self.root_totals)).clamp(0., 1.);
        let selected = self.selected == Some(d.row.id);
        let (id, is_dir, row) = (d.row.id, d.is_dir, d.row);
        let (icon, icon_color) = if d.error {
            (Ico::TriangleAlert, p.warn)
        } else if is_dir {
            (if row.expanded { Ico::FolderOpen } else { Ico::Folder }, p.folder)
        } else {
            (Ico::File, p.text3)
        };
        let chevron = div().id(("chev", ix)).w(px(18.)).h_full().flex_none().flex().items_center().when(row.expandable, |el| {
            el.child(Icon::new(if row.expanded { Ico::ChevronDown } else { Ico::ChevronRight }).size_3p5().text_color(p.text3))
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    cx.stop_propagation();
                    this.toggle(row, cx);
                }))
        });
        // Deep rows stop moving right before the indent takes the place of the name.
        let indent = (row.depth as f32 * INDENT).min(cols.name * 0.4);
        let mark_text = cols.name - indent >= 180.;
        let name_cell = h_flex().flex_1().min_w_0().h_full().overflow_hidden().pl(px(4. + indent)).child(
            h_flex()
                .relative()
                .flex_1()
                .min_w_0()
                .h_full()
                .child(div().absolute().left_0().top(px(4.)).bottom(px(4.)).w(relative(frac)).rounded(px(4.)).bg(p.bar))
                .child(chevron)
                .child(Icon::new(icon).size_4().flex_none().text_color(icon_color))
                .child(div().pl(px(7.)).truncate().min_w_0().when(self.deleting.contains(&id), |el| el.text_color(p.text3)).child(d.name.clone()))
                .when(self.deleting.contains(&id), |el| el.child(div().ml_2().flex_none().text_size(px(11.5)).text_color(p.warn).child(t("table-deleting"))))
                .when(d.pending, |el| el.child(div().ml_2().flex_none().size(px(5.)).rounded_full().bg(p.accent.opacity(0.8))))
                .children(self.ai.marks.get(id).map(|m| {
                    let c = m.tone.color(p);
                    let tip: SharedString = if m.note.is_empty() { m.title.clone() } else { format!("{}\n{}", m.title, m.note).into() };
                    h_flex()
                        .id(("ai-mark", ix))
                        .ml(px(8.))
                        .flex_none()
                        .gap(px(5.))
                        .px(px(6.))
                        .h(px(18.))
                        .rounded_full()
                        .bg(c.opacity(0.12))
                        .text_size(px(11.))
                        .text_color(c)
                        .child(div().size(px(6.)).rounded_full().bg(c))
                        .when(mark_text, |d| d.child(m.label.clone()))
                        .tooltip(move |window, cx| Tooltip::new(tip.clone()).build(window, cx))
                })),
        );
        let blank_for_files = |v: u64| if is_dir { format_count(v) } else { String::new() };
        // The heaviest cells of the mode's column get a calm amber tint.
        let heat = (row.depth > 0 && root_share >= 0.08).then(|| p.heat.opacity(0.06 + 0.2 * root_share));
        let measured = [Mode::Size, Mode::Allocated, Mode::Files].iter().position(|m| *m == mode);
        let num = |i: usize, text: String, color: Hsla| {
            (w[i] > 0.).then(|| {
                div().w(px(w[i])).flex_none().h_full().py(px(3.)).child(
                    div()
                        .size_full()
                        .flex()
                        .items_center()
                        .justify_end()
                        .px(px(10.))
                        .rounded(px(4.))
                        .text_color(color)
                        .when_some(heat.filter(|_| measured == Some(i)), |el, c| el.bg(c))
                        .child(div().truncate().child(text)),
                )
            })
        };
        let pct_cell = h_flex()
            .w(px(w[4]))
            .flex_none()
            .px(px(10.))
            .gap_2()
            .child(
                div()
                    .flex_1()
                    .h(px(4.))
                    .rounded_full()
                    .bg(p.track)
                    .child(div().h_full().w(relative(frac)).rounded_full().bg(p.accent.opacity(0.8))),
            )
            .child(div().w(px(52.)).flex_none().text_right().whitespace_nowrap().text_size(px(12.)).text_color(p.text2).child(percent_value(frac as f64 * 100., 1)));
        let hover = p.hover;
        let el = h_flex()
            .id(("row", ix))
            .h(px(ROW_H))
            .w_full()
            .px(px(8.))
            .map(|el| if selected { el.bg(p.selected) } else { el.hover(move |s| s.bg(hover)) })
            .on_mouse_down(
                MouseButton::Right,
                cx.listener(move |this, ev: &MouseDownEvent, window, cx| {
                    this.select_row(ix, cx);
                    if this.native_menu_for(id) {
                        this.native_row_menu(id, is_dir, ev.position, window, cx);
                    }
                }),
            )
            .on_click(cx.listener(move |this, ev: &ClickEvent, window, cx| {
                this.select_row(ix, cx);
                this.focus.focus(window, cx);
                if ev.click_count() == 2 {
                    if row.expandable {
                        this.toggle(row, cx);
                    } else if !is_dir {
                        this.open_node(id, window, cx);
                    }
                }
            }))
            .child(name_cell)
            .children(num(0, format_size(d.size, unit), p.text).map(|cell| {
                cell.id(("size", ix)).when(d.shared, |el| el.tooltip(|window, cx| Tooltip::new(t("table-shared-file")).build(window, cx)))
            }))
            .children(num(1, format_size(d.allocated, unit), p.text))
            .children(num(2, format_count(d.files), p.text2))
            .children(num(3, blank_for_files(d.dirs), p.text2))
            .children((w[4] > 0.).then_some(pct_cell))
            .children(num(5, format_date(d.mtime), p.text2));
        if self.native_menu_for(id) {
            return el.into_any_element();
        }
        let this = cx.entity().downgrade();
        el.context_menu(move |menu, _, cx| crate::menu::row_menu(menu, this.clone(), id, is_dir, cx)).into_any_element()
    }
}
