//! Treemap card: breadcrumb, the painted map, the legend; and the hover
//! overlay, a separate part so that pointer moves never repaint the map.

use crate::app::{HeftApp, P_HOVER};
use crate::filetype::Cat;
use crate::fit::{fitting, text_w};
use crate::i18n::{shown, t};
use crate::state::{Mode, share};
use crate::table::state_view;
use crate::theme::{card, pal, tabular};
use crate::tm_anim::{Rf, Tf};
use crate::tm_layout::{HEADER_H, Kind, NONE, TmLayout, TmRect};
use gpui_kit::assets::IconName as Ico;
use gpui_kit::component::tooltip::Tooltip;
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use crate::i18n::{count as format_count, size as format_size};
use heft_core::NodeId;
use std::sync::Arc;

/// Paint `img` (the raster of `l`) moved by `tf`, only inside `clip` (map coordinates).
fn paint_slice(window: &mut Window, o: Point<Pixels>, l: &TmLayout, img: Arc<RenderImage>, tf: Tf, clip: Rf) {
    let at = |r: Rf| Bounds::new(point(o.x + px(r.x), o.y + px(r.y)), size(px(r.w), px(r.h)));
    let full = Rf { x: 0., y: 0., w: l.w, h: l.h };
    let image = at(tf.apply(full));
    let clip = at(clip).intersect(&at(full));
    let _ = window.paint_image(clip, image, Corners::default(), img, 0, false);
}

const MAP_HEAD: f32 = 30.;
pub const MAP_FOOT: f32 = 26.;

const LEGEND_GAP: f32 = 14.;

impl HeftApp {
    fn value_text(&self, v: u64) -> String {
        if self.settings.mode == Mode::Files { format_count(v) } else { format_size(v, self.settings.unit) }
    }

    pub fn render_treemap(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = pal(cx);
        let layout = self.tm.clone();
        // A transition in progress: its frame is painted, and the next one asked for.
        let e = self.tm_anim.as_ref().map_or(1., |a| a.progress());
        if e >= 1. {
            if let Some(img) = self.tm_anim.take().and_then(|a| a.old.image.clone()) {
                crate::jobs::release_image(img, cx);
            }
        }
        let anim = self.tm_anim.as_ref().zip(layout.as_ref()).map(|(a, l)| (a.old.clone(), Arc::new(a.frame(l, e))));
        let weak = cx.weak_entity();
        let mut map_layers: Vec<AnyElement> = Vec::new();
        let part = self.parts.map.entity_id();
        match (&anim, &layout) {
            (Some((old, frame)), Some(new)) => {
                for top in [false, true] {
                    let alpha = if top { frame.alpha } else { 1. };
                    let (old, new, frame) = (old.clone(), new.clone(), frame.clone());
                    let layer = canvas(
                        |_, _, _| (),
                        move |bounds, _, window, _| {
                            let draws = if top { &frame.top } else { &frame.bottom };
                            for d in draws {
                                let l = if d.old { &old } else { &new };
                                if let Some(img) = l.image.clone() {
                                    paint_slice(window, bounds.origin, l, img, d.tf, d.clip);
                                }
                            }
                            if top {
                                window.on_next_frame(move |_, cx| cx.notify(part));
                            }
                        },
                    )
                    .size_full();
                    map_layers.push(div().absolute().top_0().left_0().size_full().opacity(alpha).child(layer).into_any_element());
                }
            }
            _ => {
                let paint_layout = layout.clone();
                let el = canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        if let Some(img) = paint_layout.as_ref().and_then(|l| l.image.clone().map(|i| (l, i))) {
                            let (l, img) = img;
                            let b = Bounds::new(bounds.origin, size(px(l.w), px(l.h)));
                            let _ = window.paint_image(b, b, Corners::default(), img, 0, false);
                        }
                    },
                )
                .size_full();
                map_layers.push(div().absolute().top_0().left_0().size_full().child(el).into_any_element());
            }
        }
        // Reports the map's size; paints nothing.
        let canvas_el = canvas(
            move |bounds, _, cx| {
                let _ = weak.update(cx, |app, cx| app.map_bounds(bounds, cx));
            },
            |_, _, _, _| (),
        )
        .size_full();

        let mut head = h_flex().h(px(MAP_HEAD)).flex_none().px(px(10.)).gap_1().text_size(px(12.)).border_b_1().border_color(p.divider);
        let mut foot = h_flex()
            .h(px(MAP_FOOT))
            .flex_none()
            .px(px(10.))
            .gap(px(LEGEND_GAP))
            .whitespace_nowrap()
            .overflow_hidden()
            .text_size(px(11.))
            .border_t_1()
            .border_color(p.divider);
        let mut labels: Vec<AnyElement> = Vec::new();
        let ink: Hsla = rgba(0x0e1013e0).into();
        if let Some(l) = &layout {
            if l.crumbs.len() > 1 {
                let up = l.crumbs[l.crumbs.len() - 2].0;
                head = head.child(
                    div()
                        .id("map-up")
                        .size(px(22.))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(px(4.))
                        .cursor_pointer()
                        .hover(|s| s.bg(p.hover))
                        .child(Icon::new(Ico::ArrowUp).size_3p5().text_color(p.text2))
                        .on_click(cx.listener(move |this, _, _, cx| this.set_map_root(Some(up), cx))),
                );
            }
            let last = l.crumbs.len() - 1;
            for (i, (id, name)) in l.crumbs.iter().enumerate() {
                let id = *id;
                if i > 0 {
                    head = head.child(div().text_color(p.text3).child("›"));
                }
                head = head.child(
                    div()
                        .id(("map-crumb", i))
                        .px_1()
                        .rounded(px(4.))
                        .max_w(px(220.))
                        .truncate()
                        .text_color(if i == last { p.text } else { p.text2 })
                        .when(i != last, |d| {
                            d.cursor_pointer()
                                .hover(|s| s.bg(p.hover))
                                .on_click(cx.listener(move |this, _, _, cx| this.set_map_root(Some(id), cx)))
                        })
                        .child(name.clone()),
                );
            }
            head = head.child(div().flex_1());
            if !self.ai.marks.by_node.is_empty() {
                let on = self.settings.spotlight;
                let (hover, accent) = (p.hover, p.accent);
                head = head.child(
                    h_flex()
                        .id("map-spot")
                        .h(px(22.))
                        .px(px(7.))
                        .mr(px(6.))
                        .gap_1()
                        .rounded(px(4.))
                        .cursor_pointer()
                        .text_color(if on { accent } else { p.text2 })
                        .when(on, |d| d.bg(p.selected))
                        .hover(move |s| s.bg(hover))
                        .child(Icon::new(Ico::Crosshair).size_3p5())
                        .child(t("map-spotlight"))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.settings.spotlight = !this.settings.spotlight;
                            this.settings.save();
                            this.request_map(cx);
                            this.touch(crate::app::P_MAP, cx);
                        })),
                );
            }
            head = head.child(div().text_color(p.text2).child(self.value_text(l.total)));
            // The legend: verdicts first, then the types, the largest first; what does not fit is behind "+N".
            let swatch = || div().size(px(8.)).flex_none().rounded(px(2.));
            let mut entries: Vec<(Div, &'static str, String)> = Vec::new();
            if !self.ai.marks.by_node.is_empty() {
                for v in [heft_ai::Verdict::Safe, heft_ai::Verdict::ProbablySafe, heft_ai::Verdict::Review] {
                    let b = self.ai.st.reclaimable(v);
                    if b > 0 {
                        let c = crate::ai::Tone::of(v).color(&p);
                        entries.push((swatch().border_1().border_color(c).bg(c.opacity(0.35)), crate::ai::verdict_label(v), crate::i18n::size_auto(b)));
                    }
                }
            }
            let verdicts = entries.len();
            let about = if l.legend_exact { "" } else { "~" };
            entries.extend(l.legend.iter().map(|(cat, total)| (swatch().bg(cat.color()), cat.label(), format!("{about}{}", self.value_text(*total)))));
            let normal = FontWeight::NORMAL;
            let mut widths: Vec<f32> = entries.iter().map(|e| 22. + text_w(window, e.1, 11., normal) + text_w(window, &e.2, 11., normal)).collect();
            if let Some(w) = widths.get_mut(verdicts).filter(|_| verdicts > 0) {
                *w += LEGEND_GAP + 1.;
            }
            let fit = fitting(&widths, LEGEND_GAP, 28., self.main_w() - 22.);
            let rest: Vec<String> = entries[fit..].iter().map(|e| format!("{}  {}", e.1, e.2)).collect();
            for (i, (swatch, label, value)) in entries.into_iter().take(fit).enumerate() {
                if i == verdicts && i > 0 {
                    foot = foot.child(div().w(px(1.)).h(px(12.)).flex_none().bg(p.border));
                }
                foot = foot.child(
                    h_flex()
                        .flex_none()
                        .gap(px(6.))
                        .child(swatch)
                        .child(div().text_color(p.text2).child(label))
                        .child(div().text_color(p.text3).child(value)),
                );
            }
            if !rest.is_empty() {
                let list = rest.join("\n");
                foot = foot.child(
                    div()
                        .id("legend-more")
                        .flex_none()
                        .text_color(p.text2)
                        .child(format!("+{}", rest.len()))
                        .tooltip(move |window, cx| Tooltip::new(list.clone()).build(window, cx)),
                );
            }
            for label in &l.labels {
                let r0 = &l.rects[label.rect as usize];
                let (r, alpha) = match &anim {
                    Some((_, frame)) => {
                        let (at, alpha) = frame.place(r0);
                        (TmRect { x: at.x, y: at.y, w: at.w, h: at.h, ..*r0 }, alpha)
                    }
                    None => (*r0, 1.),
                };
                let r = &r;
                let el = if r.kind == Kind::Dir {
                    h_flex()
                        .absolute()
                        .left(px(r.x + 6.))
                        .top(px(r.y + 1.))
                        .w(px(r.w - 12.))
                        .h(px(HEADER_H - 1.))
                        .gap_2()
                        .text_size(px(11.))
                        .child(div().flex_1().min_w_0().truncate().text_color(p.text2).child(label.text.clone()))
                        .when(r.w >= 130., |d| d.child(div().flex_none().text_color(p.text3).child(label.size.clone())))
                } else {
                    v_flex()
                        .absolute()
                        .left(px(r.x + 5.))
                        .top(px(r.y + 2.))
                        .w(px(r.w - 10.))
                        .h(px(r.h - 3.))
                        .overflow_hidden()
                        .text_size(px(11.))
                        .text_color(ink)
                        .child(div().truncate().child(label.text.clone()))
                        .when(r.h >= 34., |d| d.child(div().truncate().opacity(0.75).child(label.size.clone())))
                };
                labels.push(el.when(alpha < 1., |d| d.opacity(alpha)).into_any_element());
            }
        }
        // Without a layout the map is still being drawn.
        let empty = layout.as_ref().map_or(self.running(), |l| l.rects.is_empty());
        let body = div()
            .id("map-body")
            .relative()
            .flex_1()
            .min_h_0()
            .overflow_hidden()
            .bg(p.tm_bg)
            .children(map_layers)
            .child(canvas_el)
            .children(labels)
            .when(empty, |d| {
                let title = if self.running() { t("table-scanning") } else { t("panel-empty") };
                d.child(div().absolute().size_full().top_0().left_0().child(state_view(Ico::LayoutGrid, title, "", &p)))
            })
            .on_mouse_move(cx.listener(|this, ev: &MouseMoveEvent, _, cx| this.map_hover(Some(ev.position), cx)))
            .on_hover(cx.listener(|this, hovered: &bool, _, cx| {
                if !hovered {
                    this.map_hover(None, cx);
                }
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(|this, ev: &MouseDownEvent, _, cx| this.map_click(ev, cx)));
        card(&p).size_full().flex().flex_col().font_features(tabular()).child(head).child(body).child(foot)
    }

    fn map_point(&self, pos: Point<Pixels>) -> Option<(f32, f32)> {
        let b = self.tm_bounds?;
        Some((f32::from(pos.x - b.origin.x), f32::from(pos.y - b.origin.y)))
    }

    /// Pointer moved over the map (or left it): update the overlay only.
    fn map_hover(&mut self, pos: Option<Point<Pixels>>, cx: &mut Context<Self>) {
        let at = pos.and_then(|pos| self.map_point(pos)).map(|(x, y)| point(px(x), px(y)));
        self.hover_at(at, cx);
    }

    /// `at`: the pointer in map coordinates.
    pub fn hover_at(&mut self, at: Option<Point<Pixels>>, cx: &mut Context<Self>) {
        let at = at.filter(|_| !self.snap.map_stale);
        let new = at.and_then(|at| Some((self.tm.as_ref()?.hit(f32::from(at.x), f32::from(at.y))?, at)));
        // The path is empty when the tree was locked at the first try.
        let retry = new.is_some() && self.hover_path.is_empty();
        if new == self.hover && !retry {
            return;
        }
        if retry || new.map(|n| n.0) != self.hover.map(|h| h.0) {
            let rect = new.and_then(|n| self.tm.as_ref().map(|l| l.rects[n.0]));
            self.hover_path = rect
                .and_then(|r| {
                    let id = if r.id == NONE { r.owner } else { r.id };
                    self.try_tree(|t| ((id.0 as usize) < t.len()).then(|| t.path(id))).flatten()
                })
                .map(|path| shown(&path.to_string_lossy()).into_owned())
                .unwrap_or_default();
        }
        self.hover = new;
        self.touch(P_HOVER, cx);
    }

    /// Click selects in the tree; double click zooms the map into the directory.
    fn map_click(&mut self, ev: &MouseDownEvent, cx: &mut Context<Self>) {
        if self.snap.map_stale {
            return;
        }
        let Some((x, y)) = self.map_point(ev.position) else { return };
        let Some(r) = self.tm.as_ref().and_then(|l| l.hit(x, y).map(|ix| l.rects[ix])) else { return };
        if ev.click_count >= 2 {
            self.set_map_root(Some(r.owner), cx);
        } else {
            let target: NodeId = if r.id == NONE { r.owner } else { r.id };
            self.reveal_in_tree(target, cx);
        }
    }

    /// The overlay above the map: outline of the selection, outline of the
    /// hovered block and its tooltip. Has no hitbox of its own.
    pub fn render_map_hover(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = pal(cx);
        let mut root = div().relative().size_full().font_features(tabular());
        let (Some(l), Some(b)) = (&self.tm.as_ref().filter(|_| !self.snap.map_stale), self.tm_bounds) else { return root };
        let (ox, oy) = (1., 1. + MAP_HEAD);
        let outline = |r: &TmRect, c: Hsla| div().absolute().left(px(ox + r.x)).top(px(oy + r.y)).w(px(r.w)).h(px(r.h)).border_1().border_color(c);
        if let Some(r) = self.selected.and_then(|sel| l.rects.iter().find(|r| r.id == sel)) {
            root = root.child(outline(r, p.accent));
        }
        // "Show" on a card: every path of it.
        if let Some(ids) = self.ai.show.and_then(|s| self.ai.marks.by_sugg.get(&s)) {
            for id in ids {
                if let Some(r) = l.rects.iter().find(|r| r.id == *id) {
                    root = root.child(outline(r, p.accent).border_2());
                }
            }
        }
        let Some((ix, pos)) = self.hover else { return root };
        let Some(r) = l.rects.get(ix) else { return root };
        let (w, h) = (f32::from(b.size.width), f32::from(b.size.height));
        let (mx, my) = (f32::from(pos.x), f32::from(pos.y));
        let title = match r.kind {
            Kind::Rest => crate::i18n::tf("map-items", &[("n", r.n.into())]),
            _ => std::path::Path::new(&self.hover_path).file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default(),
        };
        let kind = match r.kind {
            Kind::File => Cat::from_u8(r.cat).label(),
            Kind::Dir => t("map-folder"),
            Kind::Rest => t("map-small-items"),
        };
        let mark = l.ai.get(ix).map(|m| m & !crate::tm_layout::AI_OWN).filter(|m| *m > 0).and_then(|m| {
            let mk = &l.ai_marks.as_ref()?.list[m as usize - 1];
            Some((mk.tone.color(&p), mk.title.clone(), mk.note.clone()))
        });
        let tip_h = if mark.is_some() { 150. } else { 96. };
        let tip_w = 360f32.min(w - 8.);
        let tip = v_flex()
            .absolute()
            .left(px(ox + (mx + 16.).min(w - tip_w - 4.).max(4.)))
            .top(px(oy + if my + tip_h > h { (my - tip_h + 12.).max(-MAP_HEAD) } else { my + 18. }))
            .w(px(tip_w))
            .px(px(10.))
            .py(px(7.))
            .gap(px(2.))
            .rounded(px(6.))
            .bg(if p.dark { rgb(0x2f3239) } else { rgb(0xffffff) })
            .border_1()
            .border_color(p.border)
            .shadow_md()
            .text_size(px(12.))
            .child(div().truncate().text_color(p.text).child(title))
            .child(div().truncate().text_size(px(11.)).text_color(p.text3).child(self.hover_path.clone()))
            .child(
                h_flex()
                    .gap_2()
                    .text_color(p.text2)
                    .child(self.value_text(r.value))
                    .child(div().text_color(p.text3).child("·"))
                    .child(crate::i18n::tf("map-share", &[("share", crate::i18n::Arg::Str(&crate::i18n::percent_value(share(r.value, l.total) as f64 * 100., 1)))]))
                    .child(div().text_color(p.text3).child("·"))
                    .child(kind),
            )
            .when_some(mark, |d, (c, title, note)| {
                d.child(
                    v_flex()
                        .mt(px(5.))
                        .pt(px(5.))
                        .gap(px(2.))
                        .border_t_1()
                        .border_color(p.divider)
                        .child(h_flex().gap_1p5().child(div().size(px(7.)).rounded_full().bg(c)).child(div().text_color(c).child(title)))
                        .when(!note.is_empty(), |d| d.child(div().text_size(px(11.)).text_color(p.text2).line_clamp(3).text_ellipsis().child(note))),
                )
            });
        root.child(outline(r, if p.dark { rgb(0xffffff).into() } else { rgb(0x111111).into() })).child(tip)
    }
}
