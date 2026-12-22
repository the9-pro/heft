//! Heft's palette (dark and light) and the overrides of the component theme.

use gpui_kit::component::{ActiveTheme as _, Theme, ThemeMode};
use gpui_kit::*;

#[derive(Copy, Clone)]
pub struct Pal {
    pub dark: bool,
    pub bg: Hsla,
    pub card: Hsla,
    /// Container of a segmented control, a search field, an icon button.
    pub control: Hsla,
    pub control_hover: Hsla,
    /// Active segment: a shade lighter than its container.
    pub seg_active: Hsla,
    pub border: Hsla,
    pub divider: Hsla,
    pub text: Hsla,
    pub text2: Hsla,
    pub text3: Hsla,
    pub accent: Hsla,
    pub hover: Hsla,
    pub selected: Hsla,
    /// Size bar behind the name.
    pub bar: Hsla,
    pub track: Hsla,
    pub warn: Hsla,
    pub warn_bg: Hsla,
    pub danger: Hsla,
    /// Amber tint for the heaviest cells.
    pub heat: Hsla,
    pub folder: Hsla,
    /// Treemap: directory frame fill and its border.
    pub tm_frame: Hsla,
    pub tm_bg: Hsla,
    /// Assistant verdicts: safe, probably safe, review, keep.
    pub v_safe: Hsla,
    pub v_prob: Hsla,
    pub v_review: Hsla,
    pub v_keep: Hsla,
    /// Assistant highlight colour "purple".
    pub v_purple: Hsla,
}

fn c(hex: u32) -> Hsla {
    rgb(hex).into()
}

fn a(hex: u32, alpha: f32) -> Hsla {
    let mut h: Hsla = rgb(hex).into();
    h.a = alpha;
    h
}

pub fn pal(cx: &App) -> Pal {
    pal_for(cx.theme().is_dark())
}

pub fn pal_for(dark: bool) -> Pal {
    if dark { DARK() } else { LIGHT() }
}

#[allow(non_snake_case)]
fn DARK() -> Pal {
    let accent = c(0x4cc2ff);
    Pal {
        dark: true,
        bg: c(0x1b1d21),
        card: c(0x23252a),
        control: c(0x2a2d33),
        control_hover: c(0x32363d),
        seg_active: c(0x3a3e46),
        border: a(0xffffff, 0.07),
        divider: a(0xffffff, 0.05),
        text: c(0xe6e8eb),
        text2: c(0x9aa0a8),
        text3: c(0x6b717a),
        accent,
        hover: a(0xffffff, 0.04),
        selected: a(0x4cc2ff, 0.18),
        bar: a(0x4cc2ff, 0.13),
        track: a(0xffffff, 0.07),
        warn: c(0xe0b25a),
        warn_bg: a(0xe0b25a, 0.12),
        danger: c(0xe07a6e),
        heat: c(0xd9a441),
        folder: c(0xcdb37a),
        tm_frame: c(0x2b2e34),
        tm_bg: c(0x1f2125),
        v_safe: c(0x4fb286),
        v_prob: c(0x4aa3c7),
        v_review: c(0xd9a441),
        v_keep: c(0x8a9099),
        v_purple: c(0x9d86d6),
    }
}

#[allow(non_snake_case)]
fn LIGHT() -> Pal {
    let accent = c(0x0067c0);
    Pal {
        dark: false,
        bg: c(0xf3f4f6),
        card: c(0xffffff),
        control: c(0xe9ebee),
        control_hover: c(0xe1e4e8),
        seg_active: c(0xffffff),
        border: a(0x000000, 0.09),
        divider: a(0x000000, 0.06),
        text: c(0x1b1d21),
        text2: c(0x5c636e),
        text3: c(0x8a909a),
        accent,
        hover: a(0x000000, 0.04),
        selected: a(0x0067c0, 0.14),
        bar: a(0x0067c0, 0.11),
        track: a(0x000000, 0.08),
        warn: c(0x9a6700),
        warn_bg: a(0xc98a00, 0.14),
        danger: c(0xc0392b),
        heat: c(0xc98a00),
        folder: c(0xb8923a),
        tm_frame: c(0xe4e6ea),
        tm_bg: c(0xf0f1f3),
        v_safe: c(0x2f9a6c),
        v_prob: c(0x2b8bb3),
        v_review: c(0xb9852a),
        v_keep: c(0x7d838c),
        v_purple: c(0x7d64c4),
    }
}

pub fn font_family() -> &'static str {
    if cfg!(windows) { "Segoe UI Variable Text" } else { ".SystemUIFont" }
}

/// Follow the system appearance (HEFT_THEME=light|dark overrides it), then lay our palette over it.
pub fn sync(window: &mut Window, cx: &mut App) {
    match std::env::var("HEFT_THEME").as_deref() {
        Ok("light") => Theme::change(ThemeMode::Light, Some(window), cx),
        Ok("dark") => Theme::change(ThemeMode::Dark, Some(window), cx),
        _ => Theme::sync_system_appearance(Some(window), cx),
    }
    apply(cx);
}

/// Lay Heft's palette over the component theme so buttons, inputs, menus,
/// dialogs and tooltips match. Call after every theme (mode) change.
pub fn apply(cx: &mut App) {
    let p = pal(cx);
    Theme::update(cx, |t| {
        t.font_family = font_family().into();
        t.font_size = px(13.);
        t.radius = px(6.);
        t.radius_lg = px(8.);
        let k = &mut t.colors;
        k.background = p.bg;
        k.foreground = p.text;
        k.border = p.border;
        k.muted_foreground = p.text2;
        k.primary = p.accent;
        k.primary_hover = p.accent.opacity(0.9);
        k.primary_active = p.accent.opacity(0.8);
        k.primary_foreground = if p.dark { c(0x0b1a24) } else { c(0xffffff) };
        k.ring = p.accent.opacity(0.6);
        k.popover = if p.dark { c(0x2a2d33) } else { c(0xffffff) };
        k.popover_foreground = p.text;
        k.secondary = p.control;
        k.secondary_hover = p.control_hover;
        k.secondary_active = p.seg_active;
        k.secondary_foreground = p.text;
        k.accent = p.control_hover;
        k.accent_foreground = p.text;
        k.input = p.border;
        k.title_bar = p.bg;
        k.title_bar_border = p.bg;
        k.list_hover = p.hover;
        k.list_active = p.selected;
        // Tables in the assistant's answers.
        k.table_head = p.control;
        k.table_head_foreground = p.text2;
        k.table_hover = p.hover;
        k.selection = p.accent.opacity(0.35);
        k.caret = p.text;
        k.warning = p.warn;
        k.danger = p.danger;
        k.scrollbar = p.bg.opacity(0.);
    });
}

/// Tabular figures for number columns.
pub fn tabular() -> FontFeatures {
    FontFeatures(std::sync::Arc::new(vec![("tnum".into(), 1)]))
}

/// A rounded card on the window background.
pub fn card(p: &Pal) -> Div {
    div().bg(p.card).border_1().border_color(p.border).rounded(px(8.)).overflow_hidden()
}
