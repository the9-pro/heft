//! The treemap picture for the assistant (`look`), set-of-marks style: the
//! largest blocks carry number badges (with name and size when they fit),
//! folder header bands carry folder names, and a numbered legend in text
//! matches the badges. Text is drawn into the bitmap with an embedded font
//! (Inter, OFL, assets/fonts), so no system fonts are needed. Runs on the
//! tool thread, never the UI thread.

use crate::filetype::Cat;
use crate::tm_layout::{Kind, TmLayout};
use ab_glyph::{Font, FontRef, PxScale, ScaleFont, point};
use heft_core::fmt::{Unit, format_size};
use heft_core::{NodeId, Tree};
use std::path::Path;
use std::sync::OnceLock;

static FONT_DATA: &[u8] = include_bytes!("../../../assets/fonts/Inter-Regular.ttf");

fn font() -> &'static FontRef<'static> {
    static F: OnceLock<FontRef<'static>> = OnceLock::new();
    F.get_or_init(|| FontRef::try_from_slice(FONT_DATA).expect("embedded font"))
}

/// At most this many numbered blocks: enough to talk about, few enough to read.
const MAX_MARKS: usize = 18;
/// Digits of a badge, px of the picture as sent (1200 wide; the provider keeps it under 2048).
const BADGE_PX: f32 = 22.;
const NAME_PX: f32 = 14.;
const HEADER_PX: f32 = 12.5;

/// RGBA canvas.
struct Canvas<'a> {
    buf: &'a mut [u8],
    w: usize,
    h: usize,
}

impl Canvas<'_> {
    fn blend(&mut self, x: i32, y: i32, c: [u8; 3], a: f32) {
        if x < 0 || y < 0 || x as usize >= self.w || y as usize >= self.h || a <= 0. {
            return;
        }
        let i = (y as usize * self.w + x as usize) * 4;
        for k in 0..3 {
            let d = self.buf[i + k] as f32;
            self.buf[i + k] = (d + (c[k] as f32 - d) * a.min(1.)).round() as u8;
        }
    }

    fn fill(&mut self, x0: f32, y0: f32, x1: f32, y1: f32, r: f32, c: [u8; 3], a: f32) {
        let r = r.min((x1 - x0) / 2.).min((y1 - y0) / 2.).max(0.);
        for y in y0.floor() as i32..y1.ceil() as i32 {
            for x in x0.floor() as i32..x1.ceil() as i32 {
                // Rounded corners: skip what is outside the corner circles.
                let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
                let cx = fx.clamp(x0 + r, x1 - r);
                let cy = fy.clamp(y0 + r, y1 - r);
                let d = ((fx - cx).powi(2) + (fy - cy).powi(2)).sqrt();
                let cover = (r + 0.5 - d).clamp(0., 1.);
                self.blend(x, y, c, a * if d <= r - 0.5 { 1. } else { cover });
            }
        }
    }

    fn text(&mut self, s: &str, size: f32, x: f32, top: f32, c: [u8; 3], bold: bool) {
        let f = font();
        let sf = f.as_scaled(PxScale::from(size));
        let base = top + sf.ascent();
        let mut caret = x;
        let mut prev = None;
        for ch in s.chars() {
            let id = sf.glyph_id(ch);
            if let Some(p) = prev {
                caret += sf.kern(p, id);
            }
            for dx in if bold { &[0., 0.6][..] } else { &[0.][..] } {
                let g = id.with_scale_and_position(PxScale::from(size), point(caret + dx, base));
                if let Some(o) = f.outline_glyph(g) {
                    let b = o.px_bounds();
                    o.draw(|gx, gy, cov| self.blend(b.min.x as i32 + gx as i32, b.min.y as i32 + gy as i32, c, cov));
                }
            }
            caret += sf.h_advance(id);
            prev = Some(id);
        }
    }
}

fn width(s: &str, size: f32) -> f32 {
    let sf = font().as_scaled(PxScale::from(size));
    let mut w = 0.;
    let mut prev = None;
    for ch in s.chars() {
        let id = sf.glyph_id(ch);
        if let Some(p) = prev {
            w += sf.kern(p, id);
        }
        w += sf.h_advance(id);
        prev = Some(id);
    }
    w
}

/// `s` cut with "…" to fit `max` px; None when not even one letter fits.
fn fit(s: &str, size: f32, max: f32) -> Option<String> {
    if width(s, size) <= max {
        return Some(s.to_string());
    }
    let chars: Vec<char> = s.chars().collect();
    for n in (1..chars.len()).rev() {
        let t: String = chars[..n].iter().collect::<String>() + "…";
        if width(&t, size) <= max {
            return Some(t);
        }
    }
    None
}

/// Plain colour words for the model, by file-type group.
fn colour_word(c: Cat) -> &'static str {
    match c {
        Cat::Video => "blue",
        Cat::Audio => "violet",
        Cat::Image => "green",
        Cat::Archive => "tan",
        Cat::Doc => "orange",
        Cat::Code => "teal",
        Cat::Exec => "pink",
        Cat::Data => "olive",
        Cat::Model => "yellow",
        Cat::System => "slate grey",
        Cat::Other => "dark grey",
    }
}

fn group_en(c: Cat) -> &'static str {
    match c {
        Cat::Video => "video",
        Cat::Audio => "audio",
        Cat::Image => "images",
        Cat::Archive => "archives",
        Cat::Doc => "documents",
        Cat::Code => "code and text",
        Cat::Exec => "programs",
        Cat::Data => "databases and disk images",
        Cat::Model => "ML models",
        Cat::System => "system files",
        Cat::Other => "other files",
    }
}

/// Draw badges, names and folder headers on `buf` (RGBA, `pw` x `ph`, layout at scale 1)
/// and return the text legend for the model.
pub fn annotate(buf: &mut [u8], pw: usize, ph: usize, l: &TmLayout, t: &Tree, dir: &Path, root: NodeId) -> String {
    let mut cv = Canvas { buf, w: pw, h: ph };
    let total = t.get(root).allocated.max(1);
    // Folder names on their header bands (light frames: dark text).
    for lb in &l.labels {
        let r = &l.rects[lb.rect as usize];
        if !r.header || r.w < 40. {
            continue;
        }
        if let Some(s) = fit(&lb.text, HEADER_PX, r.w - 8.) {
            cv.text(&s, HEADER_PX, r.x + 4., r.y + 1.5, [0x22, 0x25, 0x2b], false);
        }
    }
    // The largest leaves big enough for a badge, numbered by size.
    let badge_h = BADGE_PX + 6.;
    let mut leaves: Vec<usize> = (0..l.rects.len())
        .filter(|&i| {
            let r = &l.rects[i];
            !(r.kind == Kind::Dir && r.count > 0) && r.w >= 48. && r.h >= badge_h + 4.
        })
        .collect();
    leaves.sort_by(|&a, &b| l.rects[b].value.cmp(&l.rects[a].value));
    leaves.truncate(MAX_MARKS);
    let mut legend = String::new();
    let mut cats: Vec<Cat> = Vec::new();
    let mut rest = false;
    for (n, &i) in leaves.iter().enumerate() {
        let r = &l.rects[i];
        let num = (n + 1).to_string();
        let pill_w = width(&num, BADGE_PX) + 14.;
        if r.w < pill_w + 6. {
            continue;
        }
        let (x0, y0) = (r.x + 3., r.y + 3.);
        cv.fill(x0, y0, x0 + pill_w, y0 + badge_h, badge_h / 2., [0x12, 0x14, 0x18], 0.9);
        cv.text(&num, BADGE_PX, x0 + 7., y0 + 2., [0xff, 0xff, 0xff], true);
        let name = match r.kind {
            Kind::Rest => format!("{} small items", r.n),
            _ => t.get(r.id).name.to_string(),
        };
        let size = format_size(r.value, Unit::Auto);
        // Name and size beside the badge when the block is wide enough.
        let room = r.w - pill_w - 14.;
        if room >= 60. {
            if let Some(s) = fit(&name, NAME_PX, room) {
                let tw = width(&s, NAME_PX).max(width(&size, NAME_PX - 1.));
                let (lx, ly) = (x0 + pill_w + 4., y0);
                let lines = if r.h >= badge_h + NAME_PX + 10. { 2. } else { 1. };
                cv.fill(lx, ly, lx + tw + 10., ly + 6. + NAME_PX * 1.25 * lines, 4., [0x12, 0x14, 0x18], 0.72);
                cv.text(&s, NAME_PX, lx + 5., ly + 2., [0xff, 0xff, 0xff], false);
                if lines > 1. {
                    cv.text(&size, NAME_PX - 1., lx + 5., ly + 3. + NAME_PX * 1.25, [0xd8, 0xdc, 0xe2], false);
                }
            }
        }
        let rel = match r.kind {
            Kind::Rest => {
                let p = t.path(r.owner);
                let rel = p.strip_prefix(dir).map(|p| p.display().to_string()).unwrap_or_default();
                if rel.is_empty() { format!("{name} directly in this folder") } else { format!("{name} in {rel}") }
            }
            _ => {
                let p = t.path(r.id);
                p.strip_prefix(dir).map(|p| p.display().to_string()).unwrap_or_else(|_| p.display().to_string())
            }
        };
        let cat = Cat::from_u8(r.cat);
        let kind = match r.kind {
            Kind::File => format!("file, {}", group_en(cat)),
            // The colour of a folder is the type of its largest file, "other" also when it only has folders.
            Kind::Dir if cat == Cat::Other => "folder".to_string(),
            Kind::Dir => format!("folder, has {} in it", group_en(cat)),
            Kind::Rest => "many small items of any type".to_string(),
        };
        if r.kind == Kind::Rest {
            rest = true;
        } else if !cats.contains(&cat) {
            cats.push(cat);
        }
        let pct = r.value as f64 * 100. / total as f64;
        legend.push_str(&format!("{num} = {rel}, {size}, {pct:.1}%, {kind}\n"));
    }
    let mut colours: Vec<String> = cats.iter().map(|&c| format!("{} = {}", colour_word(c), group_en(c))).collect();
    if rest {
        colours.push("lighter grey = many small items grouped into one block".into());
    }
    format!("Numbered blocks:\n{legend}Colours: {}; light grey bands are folder frames with the folder name.", colours.join(", "))
}
