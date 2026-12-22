//! The window shell. The root view only arranges cached parts; each part is
//! a tiny view that renders one region of `HeftApp` and is re-rendered only
//! when that region is notified. A pointer moving over the treemap therefore
//! re-renders the hover overlay alone, and scrolling re-renders the table alone.

use crate::actions::*;
use crate::app::{HeftApp, P_ROOT, Tab};
use crate::fit::{AI_MIN_W, MAP_MIN_H, NAME_MIN_W, SPLIT, STATUS_H, TOOLBAR_H};
use crate::perf;
use crate::theme::{self, pal};
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use std::time::Instant;

#[derive(Copy, Clone)]
pub enum PartKind {
    Toolbar,
    Table,
    Map,
    Hover,
    Status,
    Ai,
}

pub struct Part {
    pub app: WeakEntity<HeftApp>,
    pub kind: PartKind,
}

pub struct Parts {
    pub toolbar: Entity<Part>,
    pub table: Entity<Part>,
    pub map: Entity<Part>,
    pub hover: Entity<Part>,
    pub status: Entity<Part>,
    pub ai: Entity<Part>,
}

impl Render for Part {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t0 = Instant::now();
        let kind = self.kind;
        let el = self
            .app
            .update(cx, |app, cx| match kind {
                PartKind::Toolbar => app.render_toolbar(window, cx).into_any_element(),
                PartKind::Table => match app.tab {
                    Tab::Tree => app.render_table(cx).into_any_element(),
                    Tab::TopFiles => app.render_top_files(cx),
                    Tab::Extensions => app.render_extensions(cx),
                },
                PartKind::Map => app.render_treemap(window, cx).into_any_element(),
                PartKind::Hover => app.render_map_hover(cx).into_any_element(),
                PartKind::Status => app.render_status_bar(cx).into_any_element(),
                PartKind::Ai => app.render_ai_panel(cx).into_any_element(),
            })
            .unwrap_or_else(|_| div().into_any_element());
        perf::render(t0.elapsed());
        el
    }
}

fn sized() -> StyleRefinement {
    StyleRefinement::default()
}

impl HeftApp {
    fn on_drag_move(&mut self, ev: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        // The button was released where no event reached us.
        if !ev.dragging() {
            return self.drag_end();
        }
        if let Some((i, x0, w0)) = self.col_drag {
            // Not wider than the names can spare: another column would go away under the pointer.
            let c = self.columns();
            let most = (c.w[i] + c.name - NAME_MIN_W).clamp(48., 400.);
            self.settings.widths[i] = (w0 - (f32::from(ev.position.x) - x0)).clamp(48., most);
            self.touch(crate::app::P_TABLE, cx);
        } else if let Some((y0, h0)) = self.split_drag {
            self.settings.treemap_height = (h0 - (f32::from(ev.position.y) - y0)).clamp(MAP_MIN_H, self.map_h_max());
            self.touch(P_ROOT, cx);
        } else if let Some((x0, w0)) = self.ai.drag {
            self.settings.ai_width = (w0 - (f32::from(ev.position.x) - x0)).clamp(AI_MIN_W, self.ai_w_max());
            self.touch(P_ROOT, cx);
        }
    }

    fn on_drag_end(&mut self, _: &MouseUpEvent, _: &mut Window, _: &mut Context<Self>) {
        self.drag_end();
    }

    fn drag_end(&mut self) {
        if self.col_drag.take().is_some() || self.split_drag.take().is_some() || self.ai.drag.take().is_some() {
            self.settings.save();
        }
    }
}

impl Render for HeftApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        perf::frame_begin();
        let t0 = Instant::now();
        let b = window.bounds().size;
        self.win_size = (f32::from(b.width), f32::from(b.height));
        if self.scale != window.scale_factor() {
            self.scale = window.scale_factor();
            self.request_map(cx);
        }
        let p = pal(cx);
        let content = if self.scan.is_none() {
            self.render_start(cx).into_any_element()
        } else {
            let show_map = self.map_shown();
            let main = v_flex()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .h_full()
                .child(self.parts.table.clone().cached(sized().flex_1().min_h_0().w_full()))
                .when(show_map, |el| {
                    el.child(
                        div()
                            .id("split")
                            .h(px(SPLIT))
                            .w_full()
                            .flex_none()
                            .cursor_row_resize()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                                    this.split_drag = Some((f32::from(ev.position.y), this.map_h()));
                                    cx.stop_propagation();
                                }),
                            ),
                    )
                    .child(
                        div()
                            .relative()
                            .flex_none()
                            .h(px(self.map_h()))
                            .w_full()
                            .child(self.parts.map.clone().cached(sized().size_full()))
                            .child(self.parts.hover.clone().cached(sized().absolute().top_0().left_0().size_full())),
                    )
                });
            h_flex()
                .flex_1()
                .min_h_0()
                .px(px(8.))
                .child(main)
                .when(self.settings.ai_panel, |el| {
                    el.child(
                        div()
                            .id("ai-split")
                            .w(px(SPLIT))
                            .h_full()
                            .flex_none()
                            .cursor_col_resize()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, ev: &MouseDownEvent, _, cx| {
                                    this.ai.drag = Some((f32::from(ev.position.x), this.ai_w()));
                                    cx.stop_propagation();
                                }),
                            ),
                    )
                    .child(self.parts.ai.clone().cached(sized().h_full().w(px(self.ai_w())).flex_none()))
                })
                .into_any_element()
        };
        self.ai_dev_confirm(window, cx);
        let tip = self.render_ai_tip(cx);
        let root = v_flex()
            .relative()
            .size_full()
            .bg(p.bg)
            .text_color(p.text)
            .text_size(px(13.))
            .font_family(theme::font_family())
            .key_context(APP_CTX)
            .on_action(cx.listener(|this, _: &Rescan, _, cx| this.rescan(cx)))
            .on_action(cx.listener(|this, _: &StopScan, window, cx| this.escape(window, cx)))
            .on_action(cx.listener(|this, _: &ChooseFolder, _, cx| this.choose_folder(cx)))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                if let Some(p) = paths.paths().first() {
                    this.start_scan(p.clone(), cx);
                }
            }))
            .on_mouse_move(cx.listener(Self::on_drag_move))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_drag_end))
            .on_mouse_up_out(MouseButton::Left, cx.listener(Self::on_drag_end))
            .child(self.render_title_bar(window, cx))
            .when(self.scan.is_some(), |el| el.child(self.parts.toolbar.clone().cached(sized().w_full().h(px(TOOLBAR_H)).flex_none())))
            .child(content)
            .child(self.parts.status.clone().cached(sized().w_full().h(px(STATUS_H)).flex_none()))
            .children(tip)
            .children(self.render_about(cx))
            .child(canvas(|_, _, _| (), |_, _, _, _| perf::frame_end()).absolute().size_0());
        perf::render(t0.elapsed());
        root
    }
}
