//! Treemap layout, built on a background thread: squarified, adaptive depth,
//! largest rectangles subdivided first, a cap on the rectangle count.

use crate::filetype::{self, CATS, Cat};
use crate::state::Mode;
use gpui_kit::{RenderImage, SharedString};
use crate::i18n::{count as format_count, shown, size as format_size};
use heft_core::fmt::Unit;
use heft_core::{NodeId, NodeKind, Tree};
use std::collections::{BinaryHeap, HashMap};
use std::sync::Arc;

pub const NONE: NodeId = NodeId(u32::MAX);
const MAX_RECTS: usize = 6000;
/// Every label glyph is a sprite the window re-submits each frame: keep them few.
const MAX_HEADERS: usize = 36;
const MAX_LABELS: usize = 72;
/// Children that would get less than this many square pixels join the "N files" block.
const MIN_AREA: f64 = 12.;
pub const HEADER_H: f32 = 17.;

#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum Kind {
    Dir,
    File,
    /// The tail of small children of one directory, drawn as one block.
    Rest,
}

#[derive(Copy, Clone, Debug)]
pub struct TmRect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub id: NodeId,
    /// Directory the block belongs to (itself for directories).
    pub owner: NodeId,
    pub kind: Kind,
    pub cat: u8,
    pub depth: u8,
    pub header: bool,
    /// Children: `rects[first..first + count]`.
    pub first: u32,
    pub count: u32,
    /// Items inside a `Rest` block.
    pub n: u32,
    pub value: u64,
}

impl TmRect {
    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && y >= self.y && x < self.x + self.w && y < self.y + self.h
    }
}

pub struct TmLabel {
    pub rect: u32,
    pub text: SharedString,
    pub size: SharedString,
}

pub struct TmLayout {
    pub rects: Vec<TmRect>,
    pub labels: Vec<TmLabel>,
    /// (category, total) of the map root, largest first, zero totals dropped.
    pub legend: Vec<(Cat, u64)>,
    pub legend_exact: bool,
    /// The map painted into one image (see `tm_raster`).
    pub image: Option<Arc<RenderImage>>,
    /// Tree root down to the map root, for the breadcrumb.
    pub crumbs: Vec<(NodeId, SharedString)>,
    pub total: u64,
    pub top: (u32, u32),
    pub w: f32,
    pub h: f32,
    /// Assistant mark per rect: 0 none, else mark index + 1 (inherited from
    /// the enclosing marked directory); `AI_OWN` set where the rect itself is marked.
    pub ai: Vec<u16>,
    pub ai_marks: Option<Arc<crate::ai::MarkSet>>,
}

pub const AI_OWN: u16 = 0x8000;

impl TmLayout {
    /// Index of the deepest rectangle under the point.
    pub fn hit(&self, x: f32, y: f32) -> Option<usize> {
        let mut range = self.top;
        let mut best = None;
        loop {
            let (first, count) = (range.0 as usize, range.1 as usize);
            let Some(i) = (first..first + count).find(|i| self.rects[*i].contains(x, y)) else { return best };
            best = Some(i);
            range = (self.rects[i].first, self.rects[i].count);
            if range.1 == 0 {
                return best;
            }
        }
    }
}

#[derive(Copy, Clone)]
struct R {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
}

fn worst(sum: f64, mx: f64, mn: f64, short: f64) -> f64 {
    let s2 = sum * sum;
    let w2 = short * short;
    (w2 * mx / s2).max(s2 / (w2 * mn))
}

/// Bruls et al. squarified layout over `vals` in the given order (positive;
/// best when roughly descending).
fn squarify(vals: &[f64], mut r: R, out: &mut Vec<R>) {
    out.clear();
    let total: f64 = vals.iter().sum();
    if total <= 0. || r.w <= 0. || r.h <= 0. {
        return;
    }
    let scale = (r.w as f64 * r.h as f64) / total;
    let mut i = 0;
    while i < vals.len() {
        let short = r.w.min(r.h) as f64;
        let first = vals[i] * scale;
        let (mut sum, mut mx, mut mn) = (first, first, first);
        let mut best = worst(sum, mx, mn, short);
        let mut j = i + 1;
        while j < vals.len() {
            let a = vals[j] * scale;
            let w = worst(sum + a, a.max(mx), a.min(mn), short);
            if w > best {
                break;
            }
            best = w;
            sum += a;
            mx = mx.max(a);
            mn = mn.min(a);
            j += 1;
        }
        if r.w >= r.h {
            let thick = (sum / r.h as f64) as f32;
            let mut y = r.y;
            for v in &vals[i..j] {
                let h = if thick > 0. { (v * scale / thick as f64) as f32 } else { 0. };
                out.push(R { x: r.x, y, w: thick, h });
                y += h;
            }
            r.x += thick;
            r.w -= thick;
        } else {
            let thick = (sum / r.w as f64) as f32;
            let mut x = r.x;
            for v in &vals[i..j] {
                let w = if thick > 0. { (v * scale / thick as f64) as f32 } else { 0. };
                out.push(R { x, y: r.y, w, h: thick });
                x += w;
            }
            r.y += thick;
            r.h -= thick;
        }
        i = j;
    }
}

struct Builder<'a> {
    tree: &'a Tree,
    mode: Mode,
    rects: Vec<TmRect>,
    heap: BinaryHeap<(u32, u32)>,
    kids: Vec<(u64, NodeId)>,
    vals: Vec<f64>,
    cells: Vec<R>,
    /// While scanning: the child order of every directory laid out so far.
    order: Option<&'a mut Order>,
    rank: HashMap<NodeId, u32>,
}

/// Child order per directory, kept between the layouts of one scan so that
/// blocks keep their places while they grow: new children are appended.
#[derive(Default)]
pub struct Order {
    /// (scan epoch, map root, mode) the order belongs to.
    pub key: Option<(u64, NodeId, Mode)>,
    pub dirs: HashMap<NodeId, Vec<NodeId>>,
}

impl Builder<'_> {
    /// Lay the children of `dir` into `r`; returns their range in `rects`.
    fn subdivide(&mut self, dir: NodeId, r: R, depth: u8) -> (u32, u32) {
        let first = self.rects.len() as u32;
        let tree = self.tree;
        if r.w < 2. || r.h < 2. {
            return (first, 0);
        }
        self.kids.clear();
        let mut sum = 0u64;
        for c in tree.children_iter(dir) {
            let v = self.mode.metric(&tree.get(c));
            if v > 0 {
                sum += v;
                self.kids.push((v, c));
            }
        }
        if sum == 0 {
            return (first, 0);
        }
        // Everything too small to see goes into one block.
        let min_v = (MIN_AREA * sum as f64 / (r.w as f64 * r.h as f64)).ceil() as u64;
        let (mut rest, mut rest_n) = (0u64, 0u32);
        self.kids.retain(|(v, _)| {
            if *v >= min_v {
                return true;
            }
            rest += v;
            rest_n += 1;
            false
        });
        if rest > 0 {
            self.kids.push((rest, NONE));
        }
        // Largest first; ties by id, so equal sizes never swap between builds.
        self.kids.sort_unstable_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        if let Some(order) = self.order.as_deref_mut() {
            // Keep the previous order, append newcomers (largest first), the small rest last.
            let prev = order.dirs.entry(dir).or_default();
            self.rank.clear();
            self.rank.extend(prev.iter().enumerate().map(|(i, id)| (*id, i as u32)));
            for &(_, id) in &self.kids {
                if id != NONE && !self.rank.contains_key(&id) {
                    self.rank.insert(id, prev.len() as u32);
                    prev.push(id);
                }
            }
            let rank = &self.rank;
            self.kids.sort_by_key(|k| if k.1 == NONE { u32::MAX } else { rank[&k.1] });
        }
        self.vals.clear();
        self.vals.extend(self.kids.iter().map(|k| k.0 as f64));
        let mut cells = std::mem::take(&mut self.cells);
        squarify(&self.vals, r, &mut cells);
        for (cell, &(value, id)) in cells.iter().zip(&self.kids) {
            // Snap to whole pixels and leave a one pixel gap towards the right and bottom neighbours.
            let (x0, y0) = (cell.x.round(), cell.y.round());
            let (mut w, mut h) = ((cell.x + cell.w).round() - x0, (cell.y + cell.h).round() - y0);
            if w >= 3. {
                w -= 1.;
            }
            if h >= 3. {
                h -= 1.;
            }
            if w < 1. || h < 1. {
                continue;
            }
            let (kind, cat, n) = if id == NONE {
                (Kind::Rest, Cat::Other as u8, rest_n)
            } else {
                let info = tree.get(id);
                if info.kind == NodeKind::Dir {
                    (Kind::Dir, Cat::Other as u8, 0)
                } else {
                    (Kind::File, filetype::of(info.name) as u8, 0)
                }
            };
            let ix = self.rects.len() as u32;
            self.rects.push(TmRect {
                x: x0,
                y: y0,
                w,
                h,
                id,
                owner: if kind == Kind::Dir { id } else { dir },
                kind,
                cat,
                depth,
                header: false,
                first: 0,
                count: 0,
                n,
                value,
            });
            if kind == Kind::Dir && w >= 4. && h >= 4. {
                self.heap.push(((w * h) as u32, ix));
            }
        }
        self.cells = cells;
        (first, self.rects.len() as u32 - first)
    }

    /// Category of the largest file among the first children: the colour of a folder too small to open.
    fn dominant(&self, dir: NodeId) -> u8 {
        let mut best = (0u64, Cat::Other as u8);
        for c in self.tree.children_iter(dir).take(48) {
            let n = self.tree.get(c);
            if n.kind != NodeKind::Dir && n.size >= best.0 {
                best = (n.size, filetype::of(n.name) as u8);
            }
        }
        best.1
    }
}

fn value_text(mode: Mode, unit: Unit, v: u64) -> SharedString {
    if mode == Mode::Files { format_count(v).into() } else { format_size(v, unit).into() }
}

/// Exact totals per category below `root` for size, allocated and file count; O(subtree).
pub fn legend_exact(tree: &Tree, root: NodeId) -> [[u64; 11]; 3] {
    let mut totals = [[0u64; 11]; 3];
    let mut stack = vec![root];
    while let Some(id) = stack.pop() {
        for c in tree.children_iter(id) {
            let n = tree.get(c);
            if n.kind == NodeKind::Dir {
                if n.child_count > 0 {
                    stack.push(c);
                }
            } else {
                let cat = filetype::of(n.name) as usize;
                totals[0][cat] += n.size;
                totals[1][cat] += n.allocated;
                totals[2][cat] += 1;
            }
        }
    }
    totals
}

/// Build the layout of `root` for a `w` x `h` area. `exact`: legend totals
/// from a walk of the whole subtree; without them the legend is summed from
/// the rectangles (approximate while a big scan runs).
/// `order`: keep the child order from earlier layouts (while scanning);
/// `None` sorts every directory by size.
#[allow(clippy::too_many_arguments)]
pub fn build(
    tree: &Tree,
    root: NodeId,
    w: f32,
    h: f32,
    mode: Mode,
    unit: Unit,
    exact: Option<[u64; 11]>,
    scanning: bool,
    order: Option<&mut Order>,
) -> TmLayout {
    // While the scan runs the map is replaced twice a second: fewer labels to shape each time.
    let (max_headers, max_labels) = if scanning { (MAX_HEADERS * 2 / 3, MAX_LABELS / 2) } else { (MAX_HEADERS, MAX_LABELS) };
    let mut b = Builder {
        tree,
        mode,
        rects: Vec::with_capacity(MAX_RECTS + 512),
        heap: BinaryHeap::new(),
        kids: Vec::new(),
        vals: Vec::new(),
        cells: Vec::new(),
        order,
        rank: HashMap::new(),
    };
    let mut labels = Vec::new();
    let top = b.subdivide(root, R { x: 0., y: 0., w, h }, 0);
    // Largest directories first, so the budget goes where it is visible.
    while let Some((_, ix)) = b.heap.pop() {
        if b.rects.len() >= MAX_RECTS {
            break;
        }
        let r = b.rects[ix as usize];
        let framed = r.w >= 14. && r.h >= 14.;
        let header = r.w >= 64. && r.h >= 44.;
        let mut inner = R { x: r.x, y: r.y, w: r.w, h: r.h };
        if framed {
            inner = R { x: r.x + 1., y: r.y + 1., w: r.w - 1., h: r.h - 1. };
        }
        if header {
            inner.y += HEADER_H - 1.;
            inner.h -= HEADER_H - 1.;
        }
        let (first, count) = b.subdivide(r.id, inner, r.depth.saturating_add(1));
        let rect = &mut b.rects[ix as usize];
        rect.first = first;
        rect.count = count;
        rect.header = header && count > 0;
        if rect.header && labels.len() < max_headers {
            labels.push(TmLabel { rect: ix, text: shown(tree.get(r.id).name).into_owned().into(), size: value_text(mode, unit, r.value) });
        }
    }
    // File labels: the largest blocks that have room for one.
    let mut roomy: Vec<(u32, u32)> = Vec::new();
    for i in 0..b.rects.len() {
        let r = b.rects[i];
        match r.kind {
            Kind::Dir if r.count == 0 => b.rects[i].cat = b.dominant(r.id),
            Kind::File | Kind::Rest if r.w >= 56. && r.h >= 18. => roomy.push(((r.w * r.h) as u32, i as u32)),
            _ => {}
        }
    }
    roomy.sort_unstable_by(|a, b| b.0.cmp(&a.0));
    for (_, i) in roomy.into_iter().take(max_labels.saturating_sub(labels.len())) {
        let r = b.rects[i as usize];
        let text: SharedString = if r.kind == Kind::Rest {
            crate::i18n::tf("map-items", &[("n", r.n.into())]).into()
        } else {
            shown(tree.get(r.id).name).into_owned().into()
        };
        labels.push(TmLabel { rect: i, text, size: value_text(mode, unit, r.value) });
    }
    let exact_legend = exact.is_some();
    let totals = if let Some(t) = exact {
        t
    } else {
        let mut totals = [0u64; 11];
        for r in b.rects.iter().filter(|r| r.count == 0) {
            totals[r.cat as usize] += r.value;
        }
        totals
    };
    let mut legend: Vec<(Cat, u64)> = CATS.iter().map(|c| (*c, totals[*c as usize])).filter(|x| x.1 > 0).collect();
    legend.sort_by(|a, b| b.1.cmp(&a.1));
    let mut crumbs = vec![(root, SharedString::from(shown(tree.get(root).name).into_owned()))];
    let mut cur = tree.get(root).parent;
    while let Some(p) = cur {
        crumbs.push((p, shown(tree.get(p).name).into_owned().into()));
        cur = tree.get(p).parent;
    }
    crumbs.reverse();
    TmLayout {
        rects: b.rects,
        labels,
        legend,
        legend_exact: exact_legend,
        image: None,
        crumbs,
        total: mode.metric(&tree.get(root)),
        top,
        w,
        h,
        ai: Vec::new(),
        ai_marks: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squarify_fills_the_rect() {
        let vals = [6., 6., 4., 3., 2., 2., 1.];
        let mut out = Vec::new();
        squarify(&vals, R { x: 0., y: 0., w: 6., h: 4. }, &mut out);
        assert_eq!(out.len(), vals.len());
        let area: f32 = out.iter().map(|r| r.w * r.h).sum();
        assert!((area - 24.).abs() < 0.01);
        for r in &out {
            assert!(r.x >= -0.01 && r.y >= -0.01 && r.x + r.w <= 6.01 && r.y + r.h <= 4.01);
        }
    }
}
