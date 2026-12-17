//! Rasterises a treemap layout into one image on the background thread.
//! The window then paints a single sprite instead of thousands of quads, so
//! a frame costs the same however detailed the map is. Assistant marks are
//! baked in here too (tint, hatch, outline, spotlight), at no cost per frame.

use crate::ai::MarkSet;
use crate::filetype::Cat;
use crate::theme::Pal;
use crate::tm_layout::{AI_OWN, Kind, TmLayout, TmRect};
use gpui_kit::{Hsla, RenderImage, Rgba};
use image::{Frame, RgbaImage};
use std::sync::Arc;

fn rect_color(r: &TmRect, p: &Pal) -> Hsla {
    match r.kind {
        Kind::Dir if r.count > 0 => {
            let mut c = p.tm_frame;
            let d = r.depth.min(6) as f32 * 0.012;
            c.l += if p.dark { d } else { -d };
            c
        }
        Kind::Dir => {
            let mut c = Cat::from_u8(r.cat).color();
            c.l -= 0.05;
            c.s *= 0.85;
            c
        }
        Kind::File => {
            // A little lightness jitter tells neighbours of one type apart.
            let mut c = Cat::from_u8(r.cat).color();
            c.l += ((r.id.0.wrapping_mul(2_654_435_761) >> 24) as f32 / 255. - 0.5) * 0.07;
            c
        }
        Kind::Rest => {
            let mut c = Cat::Other.color();
            c.l += if p.dark { -0.1 } else { 0.12 };
            c
        }
    }
}

/// The renderer wants BGRA bytes.
fn bgra(c: Hsla) -> [u8; 4] {
    let c = Rgba::from(c);
    let b = |v: f32| (v.clamp(0., 1.) * 255.).round() as u8;
    [b(c.b), b(c.g), b(c.r), 255]
}

fn mix(a: [u8; 4], b: [u8; 4], t: f32) -> [u8; 4] {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    [m(a[0], b[0]), m(a[1], b[1]), m(a[2], b[2]), 255]
}

/// Which mark each rect carries: its own, else the one of the marked directory around it.
pub fn mark_rects(l: &TmLayout, marks: &MarkSet) -> Vec<u16> {
    let mut out = vec![0u16; l.rects.len()];
    if marks.by_node.is_empty() {
        return out;
    }
    for (i, r) in l.rects.iter().enumerate() {
        if let Some(&m) = marks.by_node.get(&r.id) {
            out[i] = (m + 1) | AI_OWN;
        }
    }
    // Children always come after their parent rect.
    for i in 0..l.rects.len() {
        let m = out[i] & !AI_OWN;
        let r = &l.rects[i];
        if m == 0 || r.count == 0 {
            continue;
        }
        for j in r.first as usize..(r.first + r.count) as usize {
            if j < out.len() && out[j] & !AI_OWN == 0 {
                out[j] = m;
            }
        }
    }
    out
}

/// Paint the layout at `scale` device pixels per logical pixel: (width, height, BGRA bytes).
pub fn pixels(l: &TmLayout, scale: f32, p: &Pal, spotlight: bool) -> Option<(usize, usize, Vec<u8>)> {
    let (pw, ph) = ((l.w * scale).round() as usize, (l.h * scale).round() as usize);
    if pw == 0 || ph == 0 || pw > 16_384 || ph > 16_384 {
        return None;
    }
    let bg = bgra(p.tm_bg);
    let mut buf: Vec<u8> = bg.repeat(pw * ph);
    let mut line: Vec<u8> = Vec::new();
    let marks = l.ai_marks.as_deref().filter(|_| l.ai.len() == l.rects.len());
    let tone = |i: usize| {
        let m = marks?;
        let k = (l.ai[i] & !AI_OWN) as usize;
        (k > 0).then(|| m.list[k - 1].tone)
    };
    let spot = spotlight && marks.is_some_and(|m| !m.list.is_empty());
    let hatch = (6. * scale).round().max(4.) as usize;
    let bounds = |r: &TmRect| {
        let x0 = ((r.x * scale).round() as usize).min(pw);
        let x1 = (((r.x + r.w) * scale).round() as usize).min(pw);
        let y0 = ((r.y * scale).round() as usize).min(ph);
        let y1 = (((r.y + r.h) * scale).round() as usize).min(ph);
        (x0, x1, y0, y1)
    };
    for (i, r) in l.rects.iter().enumerate() {
        let (x0, x1, y0, y1) = bounds(r);
        if x1 <= x0 || y1 <= y0 {
            continue;
        }
        let mut px = bgra(rect_color(r, p));
        let t = tone(i);
        if spot && !t.is_some_and(|t| t.freeable()) {
            px = mix(px, bg, 0.72);
        }
        match t {
            Some(t) if !spot || t.freeable() => {
                let c = bgra(t.color(p));
                let (tint, stripe) = (mix(px, c, 0.22), mix(px, c, 0.5));
                for y in y0..y1 {
                    let at = (y * pw + x0) * 4;
                    for (k, out) in buf[at..at + (x1 - x0) * 4].chunks_exact_mut(4).enumerate() {
                        let d = (x0 + k + y) % (hatch * 2);
                        out.copy_from_slice(if d < hatch / 3 + 1 { &stripe } else { &tint });
                    }
                }
            }
            _ => {
                line.clear();
                for _ in x0..x1 {
                    line.extend_from_slice(&px);
                }
                for y in y0..y1 {
                    let at = (y * pw + x0) * 4;
                    buf[at..at + line.len()].copy_from_slice(&line);
                }
            }
        }
    }
    // Outlines of the marked blocks themselves, on top of their children.
    if let Some(m) = marks {
        let w = (2. * scale).round().max(1.) as usize;
        for (i, r) in l.rects.iter().enumerate() {
            if l.ai[i] & AI_OWN == 0 {
                continue;
            }
            let tone = m.list[((l.ai[i] & !AI_OWN) - 1) as usize].tone;
            if spot && !tone.freeable() {
                continue;
            }
            let c = bgra(tone.color(p));
            let (x0, x1, y0, y1) = bounds(r);
            if x1 <= x0 + 2 * w || y1 <= y0 + 2 * w {
                continue;
            }
            for y in y0..y1 {
                let edge = y < y0 + w || y >= y1 - w;
                for x in x0..x1 {
                    if edge || x < x0 + w || x >= x1 - w {
                        let at = (y * pw + x) * 4;
                        buf[at..at + 4].copy_from_slice(&c);
                    }
                }
            }
        }
    }
    Some((pw, ph, buf))
}

pub fn raster(l: &TmLayout, scale: f32, p: &Pal, spotlight: bool) -> Option<Arc<RenderImage>> {
    let (pw, ph, buf) = pixels(l, scale, p, spotlight)?;
    let img = RgbaImage::from_raw(pw as u32, ph as u32, buf)?;
    Some(Arc::new(RenderImage::new(vec![Frame::new(img)])))
}
