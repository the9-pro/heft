//! Transitions between two treemap images. The map is one raster per
//! layout, so a transition paints slices of the old and the new image:
//! the top-level blocks (matched by NodeId) slide and resize from their old
//! to their new rectangle while the new image fades in over the old one;
//! zooming moves a "camera" from a block to the whole map or back.
//! The plan is made on the background job; a frame only maps a few dozen
//! rectangles, and nothing animates (or re-renders) once it has settled.

use crate::tm_layout::{Kind, NONE, TmLayout, TmRect};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, Instant};

const DURATION: Duration = Duration::from_millis(200);
/// Top-level blocks that slide on their own; smaller ones just fade.
const MAX_PAIRS: usize = 48;

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Rf {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rf {
    fn of(r: &TmRect) -> Rf {
        Rf { x: r.x, y: r.y, w: r.w, h: r.h }
    }
    fn lerp(a: Rf, b: Rf, t: f32) -> Rf {
        let l = |a: f32, b: f32| a + (b - a) * t;
        Rf { x: l(a.x, b.x), y: l(a.y, b.y), w: l(a.w, b.w), h: l(a.h, b.h) }
    }
    fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
}

/// Maps image coordinates to map coordinates: `p * s + t`.
#[derive(Copy, Clone, Debug)]
pub struct Tf {
    sx: f32,
    sy: f32,
    tx: f32,
    ty: f32,
}

impl Tf {
    const ID: Tf = Tf { sx: 1., sy: 1., tx: 0., ty: 0. };
    /// The transform that moves `from` onto `to`.
    fn fit(from: Rf, to: Rf) -> Tf {
        let sx = if from.w > 0. { to.w / from.w } else { 1. };
        let sy = if from.h > 0. { to.h / from.h } else { 1. };
        Tf { sx, sy, tx: to.x - from.x * sx, ty: to.y - from.y * sy }
    }
    pub fn apply(&self, r: Rf) -> Rf {
        Rf { x: r.x * self.sx + self.tx, y: r.y * self.sy + self.ty, w: r.w * self.sx, h: r.h * self.sy }
    }
}

pub enum Plan {
    /// Same map root: (old, new) rectangles of matching top-level blocks.
    Morph(Vec<(Rf, Rf)>),
    /// The block of the old map that becomes the whole new map.
    ZoomIn(Rf),
    /// The block of the new map the whole old map shrinks into.
    ZoomOut(Rf),
}

/// How to get from `old` to `new`; `None`: swap at once (the map was resized).
pub fn plan(old: &TmLayout, new: &TmLayout) -> Option<Plan> {
    if old.w != new.w || old.h != new.h || old.image.is_none() || new.image.is_none() {
        return None;
    }
    let (old_root, new_root) = (old.crumbs.last()?.0, new.crumbs.last()?.0);
    if old_root == new_root {
        return Some(Plan::Morph(pairs(old, new)));
    }
    let find = |l: &TmLayout, id| l.rects.iter().find(|r| r.id == id && r.kind == Kind::Dir).map(Rf::of);
    // Zoom in: the deepest folder on the way down that the old map shows.
    if let Some(k) = new.crumbs.iter().position(|c| c.0 == old_root) {
        return Some(new.crumbs[k + 1..].iter().rev().find_map(|c| find(old, c.0)).map_or(Plan::Morph(Vec::new()), Plan::ZoomIn));
    }
    if let Some(k) = old.crumbs.iter().position(|c| c.0 == new_root) {
        return Some(old.crumbs[k + 1..].iter().rev().find_map(|c| find(new, c.0)).map_or(Plan::Morph(Vec::new()), Plan::ZoomOut));
    }
    Some(Plan::Morph(Vec::new()))
}

fn pairs(old: &TmLayout, new: &TmLayout) -> Vec<(Rf, Rf)> {
    let top = |l: &TmLayout| l.top.0 as usize..(l.top.0 + l.top.1) as usize;
    let key = |r: &TmRect| (r.id, r.kind == Kind::Rest && r.id == NONE);
    let olds: HashMap<_, Rf> = old.rects[top(old)].iter().map(|r| (key(r), Rf::of(r))).collect();
    let mut out: Vec<(Rf, Rf)> =
        new.rects[top(new)].iter().filter_map(|r| olds.get(&key(r)).map(|o| (*o, Rf::of(r)))).collect();
    out.sort_unstable_by(|a, b| (b.1.w * b.1.h).total_cmp(&(a.1.w * a.1.h)));
    out.truncate(MAX_PAIRS);
    out
}

pub struct TmAnim {
    pub old: Arc<TmLayout>,
    pub plan: Plan,
    pub start: Instant,
}

/// One slice to paint: the image (old or new) under `tf`, clipped to `clip`.
pub struct Draw {
    pub old: bool,
    pub tf: Tf,
    pub clip: Rf,
}

pub struct Frame {
    /// Painted opaque, then `top` over it at `alpha`.
    pub bottom: Vec<Draw>,
    pub top: Vec<Draw>,
    pub alpha: f32,
    /// Where the new layout's content is now: per new top-level area.
    places: Vec<(Rf, Tf)>,
    camera: Tf,
    /// Labels outside `places` follow `camera` and fade with the new image.
    label_alpha: f32,
}

impl TmAnim {
    /// Eased progress, 1 when done.
    pub fn progress(&self) -> f32 {
        let t = (self.start.elapsed().as_secs_f32() / DURATION.as_secs_f32()).min(1.);
        1. - (1. - t).powi(3)
    }

    pub fn frame(&self, new: &TmLayout, e: f32) -> Frame {
        let full = Rf { x: 0., y: 0., w: new.w, h: new.h };
        let draw = |old, tf, clip| Draw { old, tf, clip };
        match &self.plan {
            Plan::Morph(pairs) => {
                let mut bottom = vec![draw(true, Tf::ID, full)];
                let mut top = vec![draw(false, Tf::ID, full)];
                let mut places = Vec::with_capacity(pairs.len());
                for (o, n) in pairs {
                    let a = Rf::lerp(*o, *n, e);
                    // A block that stays put is already in place in both full images.
                    if o != n {
                        bottom.push(draw(true, Tf::fit(*o, a), a));
                        top.push(draw(false, Tf::fit(*n, a), a));
                    }
                    places.push((*n, Tf::fit(*n, a)));
                }
                Frame { bottom, top, alpha: e, places, camera: Tf::ID, label_alpha: e }
            }
            Plan::ZoomIn(r) => {
                let a = Rf::lerp(*r, full, e);
                let cam = Tf::fit(full, a);
                Frame {
                    bottom: vec![draw(true, Tf::fit(*r, a), full)],
                    top: vec![draw(false, cam, a)],
                    alpha: e,
                    places: Vec::new(),
                    camera: cam,
                    label_alpha: e,
                }
            }
            Plan::ZoomOut(r) => {
                let a = Rf::lerp(full, *r, e);
                let cam = Tf::fit(*r, a);
                Frame {
                    bottom: vec![draw(false, cam, full)],
                    top: vec![draw(true, Tf::fit(full, a), a)],
                    alpha: 1. - e,
                    places: Vec::new(),
                    camera: cam,
                    label_alpha: e,
                }
            }
        }
    }
}

impl Frame {
    /// Where a block of the new layout is drawn now, and the opacity of its label.
    pub fn place(&self, r: &TmRect) -> (Rf, f32) {
        let r = Rf::of(r);
        match self.places.iter().find(|(n, _)| n.contains(r.x, r.y)) {
            Some((_, tf)) => (tf.apply(r), 1.),
            None => (self.camera.apply(r), self.label_alpha),
        }
    }
}
