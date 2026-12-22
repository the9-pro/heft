//! How the parts share the window: what gives way when it is narrow or low. Sizes the person set
//! stay in the settings as they are; here they are only limited for the window as it is now.

use crate::app::{HeftApp, Tab};
use crate::state::Col;
use gpui_kit::component::TITLE_BAR_HEIGHT;
use gpui_kit::*;
use std::ops::Range;

pub const TOOLBAR_H: f32 = 48.;
pub const STATUS_H: f32 = 30.;
/// Splitters between the table, the map and the assistant's panel.
pub const SPLIT: f32 = 8.;
const TABLE_MIN_H: f32 = 150.;
pub const MAP_MIN_H: f32 = 120.;
const MAIN_MIN_W: f32 = 420.;
pub const AI_MIN_W: f32 = 300.;
/// Below this a file name cannot be told from another.
pub const NAME_MIN_W: f32 = 180.;

/// Table columns as they fit the window.
pub struct Columns {
    pub name: f32,
    /// Widths in the order of `Col::ALL`; 0: hidden, there is no room.
    pub w: [f32; 6],
}

impl HeftApp {
    pub fn ai_w_max(&self) -> f32 {
        (self.win_size.0 - 16. - SPLIT - MAIN_MIN_W).clamp(AI_MIN_W, 680.)
    }

    /// Width of the assistant's panel.
    pub fn ai_w(&self) -> f32 {
        self.settings.ai_width.min(self.ai_w_max())
    }

    /// Width of the table and the map.
    pub fn main_w(&self) -> f32 {
        self.win_size.0 - 16. - if self.settings.ai_panel { self.ai_w() + SPLIT } else { 0. }
    }

    pub fn map_h_max(&self) -> f32 {
        let content = self.win_size.1 - f32::from(TITLE_BAR_HEIGHT) - TOOLBAR_H - STATUS_H;
        (content - SPLIT - TABLE_MIN_H).clamp(MAP_MIN_H, 900.)
    }

    pub fn map_h(&self) -> f32 {
        self.settings.treemap_height.min(self.map_h_max())
    }

    pub fn map_shown(&self) -> bool {
        self.settings.treemap && self.tab == Tab::Tree
    }

    /// The names keep at least `NAME_MIN_W`; for that columns are hidden, the least needed first,
    /// the one the table is sorted by after all others.
    pub fn columns(&self) -> Columns {
        let s = &self.settings;
        // Borders of the card and padding of the rows.
        let room = self.main_w() - 18.;
        let mut w = s.widths;
        let name = |w: &[f32; 6]| room - w.iter().sum::<f32>();
        let sorted = Col::ALL.iter().position(|c| *c != Col::Percent && c.sort_key(s.mode) == s.sort);
        for last in [false, true] {
            for c in [Col::Folders, Col::Files, Col::Modified, Col::Percent, Col::Allocated] {
                let i = c as usize;
                if name(&w) < NAME_MIN_W && (sorted == Some(i)) == last {
                    w[i] = 0.;
                }
            }
        }
        w[0] = w[0].min((w[0] + name(&w) - NAME_MIN_W).max(48.));
        Columns { name: name(&w).max(0.), w }
    }
}

/// Width of a line of text as the window's text system lays it out.
pub fn text_w(window: &mut Window, s: &str, size: f32, weight: FontWeight) -> f32 {
    let mut style = window.text_style();
    style.font_weight = weight;
    let run = style.to_run(s.len());
    f32::from(window.text_system().layout_line(s, px(size), &[run], None).width)
}

/// The widest a label may be so that all of them, each `widths[i]` wide, take at most `budget`:
/// only the longest ones are cut, each to the same width (no cut: infinity).
pub fn label_cap(widths: &[f32], budget: f32) -> f32 {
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

/// Which parts of a path to leave out so that the rest and a "…" of width `dots` take at most
/// `room`: from the second on, never the last.
pub fn hidden_middle(widths: &[f32], dots: f32, room: f32) -> Range<usize> {
    let mut total: f32 = widths.iter().sum();
    let mut end = 1;
    while total > room && end + 1 < widths.len() {
        if end == 1 {
            total += dots;
        }
        total -= widths[end];
        end += 1;
    }
    1..end
}

/// How many of the entries, `gap` apart, fit into `room`; when not all do, `more` is kept free for "+N".
pub fn fitting(widths: &[f32], gap: f32, more: f32, room: f32) -> usize {
    let mut used = 0.;
    let mut n = 0;
    for (i, w) in widths.iter().enumerate() {
        used += w + gap;
        if used - gap > room {
            return n;
        }
        if used + more <= room {
            n = i + 1;
        }
    }
    widths.len()
}
