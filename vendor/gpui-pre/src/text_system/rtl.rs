// heft: rtl. The whole file is Heft's addition (see HEFT_PATCH.md next to Cargo.toml).
//! Right-to-left paragraphs: their direction (first strong character, UAX #9 P2/P3) and their
//! wrapping. The stock wrapper walks the shaped line left to right, which for a right-to-left
//! paragraph puts its end on the first row. Here the paragraph is broken in logical order and
//! every row is shaped again on its own, so the platform orders each row as UAX #9 asks.

use super::{FontRun, LineLayout, LineWrapper, ShapedRun, WrapBoundary};
use crate::{PlatformTextSystem, Pixels, point, px};
use smallvec::SmallVec;
use std::ops::Range;

/// Right-to-left letters and marks: Hebrew, Arabic, Syriac, Thaana, N'Ko and the like, their
/// presentation forms, and the explicit right-to-left controls.
fn strong_rtl(c: char) -> bool {
    matches!(c as u32,
        0x0590..=0x08FF | 0xFB1D..=0xFDFF | 0xFE70..=0xFEFF | 0x10800..=0x10FFF | 0x1E800..=0x1EFFF
        | 0x200F | 0x202B | 0x202E | 0x2067)
}

/// True when `text` holds right-to-left letters anywhere (then it needs the bidirectional algorithm).
pub fn text_has_rtl(text: &str) -> bool {
    !text.is_ascii() && text.chars().any(strong_rtl)
}

/// True when the first strong character of `text` is right-to-left: the paragraph runs from the
/// right. Digits, punctuation and spaces are skipped; any other letter means left to right.
pub fn text_starts_rtl(text: &str) -> bool {
    for c in text.chars() {
        if c.is_ascii() {
            if c.is_ascii_alphabetic() {
                return false;
            }
            continue;
        }
        if strong_rtl(c) {
            return true;
        }
        if c.is_alphabetic() || matches!(c as u32, 0x200E | 0x202A | 0x202D | 0x2066) {
            return false;
        }
    }
    false
}

/// What the glyph cluster starting at each byte of the line takes on screen (0 inside clusters):
/// each glyph spans up to the next one to its right. Holds in any direction.
fn cluster_widths(layout: &LineLayout) -> Vec<f32> {
    let mut glyphs: Vec<(f32, usize)> =
        layout.runs.iter().flat_map(|r| r.glyphs.iter().map(|g| (g.position.x.as_f32(), g.index))).collect();
    glyphs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut width_at = vec![0f32; layout.len + 1];
    for (k, &(x, ix)) in glyphs.iter().enumerate() {
        let next = glyphs.get(k + 1).map_or(layout.width.as_f32(), |g| g.0);
        if ix < layout.len {
            width_at[ix] += (next - x).max(0.);
        }
    }
    width_at
}

impl LineLayout {
    /// The width of the text in a byte range, in logical order: what `x_for_index(end) -
    /// x_for_index(start)` gives for left-to-right text, and right also when bidirectional text puts
    /// the range's glyphs in several places.
    pub fn range_width(&self, range: Range<usize>) -> Pixels {
        if !self.runs.iter().flat_map(|r| &r.glyphs).is_sorted_by_key(|g| g.index) {
            let widths = cluster_widths(self);
            return px(widths[range.start.min(self.len)..range.end.min(self.len)].iter().sum());
        }
        self.x_for_index(range.end) - self.x_for_index(range.start)
    }
}

/// Byte ranges of the rows of a right-to-left paragraph, in logical order, for `wrap_width`.
/// Rows break where `LineWrapper::break_indices` allows; a word wider than a row breaks between
/// glyph clusters. With `max_lines` the last row ends where it is full and the rest is not shown
/// (its start, on the right, is what a reader sees first).
pub(super) fn rtl_rows(layout: &LineLayout, text: &str, wrap_width: Pixels, max_lines: Option<usize>) -> SmallVec<[Range<usize>; 4]> {
    // A line the platform could not shape has no widths to break by.
    if layout.len != text.len() {
        return std::iter::once(0..text.len()).collect();
    }
    let width_at = cluster_widths(layout);
    let mut prefix = vec![0f32; text.len() + 1];
    for i in 0..text.len() {
        prefix[i + 1] = prefix[i] + width_at[i];
    }
    let width = |r: &Range<usize>| prefix[r.end] - prefix[r.start];
    let trimmed = |r: &Range<usize>| r.start..r.start + text[r.clone()].trim_end().len();
    let max = wrap_width.as_f32();
    let last_row = |rows: &SmallVec<[Range<usize>; 4]>| max_lines.is_some_and(|m| rows.len() >= m);

    let mut breaks: Vec<usize> = LineWrapper::break_indices(text).collect();
    breaks.retain(|&b| b > 0 && b < text.len());
    breaks.push(text.len());

    let mut rows: SmallVec<[Range<usize>; 4]> = SmallVec::new();
    let (mut start, mut used) = (0, 0f32);
    let mut seg_start = 0;
    for seg_end in breaks {
        let seg = seg_start..seg_end;
        seg_start = seg_end;
        if start < seg.start && used + width(&trimmed(&seg)) > max {
            rows.push(start..seg.start);
            if last_row(&rows) {
                return rows;
            }
            (start, used) = (seg.start, 0.);
        }
        if width(&trimmed(&seg)) > max {
            // A word longer than the row: cut it between clusters (bytes where a glyph starts).
            for i in seg.filter(|&i| width_at[i] > 0.) {
                if start < i && used + width_at[i] > max {
                    rows.push(start..i);
                    if last_row(&rows) {
                        return rows;
                    }
                    (start, used) = (i, 0.);
                }
                used += width_at[i];
            }
        } else {
            used += width(&seg);
        }
    }
    rows.push(start..text.len());
    rows
}

/// Shapes every row on its own and stacks them into one layout, row after row along x, with a
/// wrap boundary at the first glyph of each row after the first: what `paint_line` expects.
/// A row whose own first strong character is not right-to-left gets a RIGHT-TO-LEFT MARK in
/// front, so it keeps the paragraph's direction; the mark's glyph is dropped.
pub(super) fn stack_rtl_rows(
    platform: &dyn PlatformTextSystem,
    text: &str,
    font_size: Pixels,
    runs: &[FontRun],
    rows: &[Range<usize>],
) -> (LineLayout, SmallVec<[WrapBoundary; 1]>) {
    const RLM: &str = "\u{200F}";
    let mut out = LineLayout { font_size, len: text.len(), ..Default::default() };
    let mut boundaries = SmallVec::new();
    let mut x0 = 0f32;
    for row in rows {
        let row_text = text[row.clone()].trim_end();
        let row_end = row.start + row_text.len();
        let mark = if text_starts_rtl(row_text) { "" } else { RLM };
        let mut row_runs: SmallVec<[FontRun; 4]> = SmallVec::new();
        let mut at = 0;
        for run in runs {
            let (a, b) = (at.max(row.start), (at + run.len).min(row_end));
            at += run.len;
            if a < b {
                row_runs.push(FontRun { len: b - a, font_id: run.font_id });
            }
        }
        let Some(first) = row_runs.first_mut() else { continue };
        first.len += mark.len();
        let shaped = platform.layout_line(&format!("{mark}{row_text}"), font_size, &row_runs);
        out.ascent = out.ascent.max(shaped.ascent);
        out.descent = out.descent.max(shaped.descent);

        let mut glyphs: Vec<_> = shaped
            .runs
            .iter()
            .flat_map(|r| r.glyphs.iter().map(move |g| (r.font_id, g)))
            .filter(|(_, g)| g.index >= mark.len())
            .collect();
        glyphs.sort_by(|a, b| a.1.position.x.as_f32().total_cmp(&b.1.position.x.as_f32()));
        // The row starts at its leftmost glyph (the dropped mark may leave a gap).
        let left = glyphs.first().map_or(0., |g| g.1.position.x.as_f32());
        let mut first_glyph = !out.runs.is_empty();
        for (font_id, g) in glyphs {
            let mut g = g.clone();
            g.position = point(px(x0 + g.position.x.as_f32() - left), g.position.y);
            g.index = g.index - mark.len() + row.start;
            match out.runs.last_mut() {
                Some(r) if r.font_id == font_id => r.glyphs.push(g),
                _ => out.runs.push(ShapedRun { font_id, glyphs: vec![g] }),
            }
            if first_glyph {
                let run_ix = out.runs.len() - 1;
                boundaries.push(WrapBoundary { run_ix, glyph_ix: out.runs[run_ix].glyphs.len() - 1 });
            }
            first_glyph = false;
        }
        x0 += (shaped.width.as_f32() - left).max(0.);
    }
    out.width = px(x0);
    (out, boundaries)
}
