//! Transcript rows: what one entry of the chat's virtual list shows.
//!
//! `build_rows` folds chat items into rows (a user bubble, an assistant
//! message, a block of quiet action lines, a picture, an error card, a note);
//! each row has a signature so the list re-measures only rows that changed.
//! `render_row` is called by the list for the rows on screen.

use crate::ai_chat::{ChatUi, Sheet};
use crate::ai_labels::{self, State};
use crate::app::{HeftApp, P_AI};
use crate::i18n::t;
use crate::theme::{Pal, pal};
use gpui_kit::assets::IconName as Ico;
use gpui_kit::component::button::{Button, ButtonVariants as _};
use gpui_kit::component::text::{TextView, TextViewState};
use gpui_kit::component::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;
use heft_ai::{ChatItem, ChatState, ErrorKind, ItemKind, Note};
use std::hash::{Hash, Hasher};
use std::sync::Arc;

#[derive(Clone)]
pub enum Row {
    User { id: u64, text: SharedString },
    Text { id: u64, state: Entity<TextViewState>, streaming: bool, copy: Option<SharedString> },
    /// Thinking and tool calls between two texts.
    Block { id: u64, items: Vec<Arc<ChatItem>>, live: bool, open: bool, details: bool, open_lines: Vec<u64> },
    Image { id: u64, png: Arc<Vec<u8>> },
    Error { id: u64, kind: ErrorKind, text: SharedString, last: bool, open: bool },
    Note { id: u64, note: Note },
}

impl Row {
    pub fn sig(&self) -> u64 {
        let mut h = std::collections::hash_map::DefaultHasher::new();
        match self {
            Row::User { id, .. } => (0u8, id).hash(&mut h),
            Row::Text { id, copy, .. } => (1u8, id, copy.is_some()).hash(&mut h),
            Row::Block { id, items, live, open, details, open_lines } => {
                (2u8, id, live, open, details, open_lines).hash(&mut h);
                for i in items {
                    (Arc::as_ptr(i) as usize).hash(&mut h);
                }
            }
            Row::Image { id, .. } => (3u8, id).hash(&mut h),
            Row::Error { id, last, open, .. } => (4u8, id, last, open).hash(&mut h),
            Row::Note { id, note } => (5u8, id, *note as u8).hash(&mut h),
        }
        h.finish()
    }
}

/// How the person's message is shown: the standard analysis under its button label.
pub fn shown_prompt(text: &str) -> String {
    if text == heft_ai::ANALYZE_PROMPT { t("ai-analyze").to_string() } else { text.to_string() }
}

pub fn build_rows(c: &ChatState, ui: &ChatUi) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    let last_turn = c.items.last().map(|i| i.turn);
    let mut block: Vec<Arc<ChatItem>> = Vec::new();
    let flush = |rows: &mut Vec<Row>, block: &mut Vec<Arc<ChatItem>>| {
        if block.is_empty() {
            return;
        }
        let id = block[0].id;
        let live = c.working && Some(block[0].turn) == last_turn;
        let open_lines = block.iter().map(|i| i.id).filter(|i| ui.open_lines.contains(i)).collect();
        let images: Vec<(u64, Arc<Vec<u8>>)> =
            block.iter().filter_map(|i| if let ItemKind::Tool(t) = &i.kind { t.image.clone().map(|p| (i.id, p)) } else { None }).collect();
        rows.push(Row::Block { id, items: std::mem::take(block), live, open: ui.open_blocks.contains(&id), details: c.details, open_lines });
        for (id, png) in images {
            rows.push(Row::Image { id, png });
        }
    };
    for (ix, it) in c.items.iter().enumerate() {
        match &it.kind {
            ItemKind::Thinking { .. } | ItemKind::Tool(_) => block.push(it.clone()),
            ItemKind::User(text) => {
                flush(&mut rows, &mut block);
                rows.push(Row::User { id: it.id, text: shown_prompt(text).into() });
            }
            ItemKind::Text { text, streaming } => {
                flush(&mut rows, &mut block);
                let Some((state, _)) = ui.texts.get(&it.id) else { continue };
                // Copy under the last message of a finished turn.
                let ends_turn = c.items.get(ix + 1).is_none_or(|n| n.turn != it.turn);
                let done = !*streaming && !(c.working && Some(it.turn) == last_turn);
                rows.push(Row::Text { id: it.id, state: state.clone(), streaming: *streaming, copy: (ends_turn && done).then(|| text.clone().into()) });
            }
            ItemKind::Error { kind, text } => {
                flush(&mut rows, &mut block);
                let last = ix + 1 == c.items.len();
                rows.push(Row::Error { id: it.id, kind: *kind, text: text.clone().into(), last, open: ui.open_errors.contains(&it.id) });
            }
            ItemKind::Note(n) => {
                flush(&mut rows, &mut block);
                rows.push(Row::Note { id: it.id, note: *n });
            }
        }
    }
    flush(&mut rows, &mut block);
    rows
}

/// One line of a block: a thinking item or calls of one tool in one step.
struct Line {
    key: u64,
    items: Vec<Arc<ChatItem>>,
}

fn lines(items: &[Arc<ChatItem>]) -> Vec<Line> {
    let mut out: Vec<Line> = Vec::new();
    for it in items {
        if let (ItemKind::Tool(t), Some(last)) = (&it.kind, out.last_mut()) {
            if let ItemKind::Tool(p) = &last.items[0].kind {
                if p.name == t.name && p.step == t.step {
                    last.items.push(it.clone());
                    continue;
                }
            }
        }
        out.push(Line { key: it.id, items: vec![it.clone()] });
    }
    out
}

fn tool_icon(name: &str) -> Ico {
    match name {
        "overview" => Ico::ChartPie,
        "list" | "top" => Ico::FolderOpen,
        "describe" => Ico::Info,
        "find" => Ico::Search,
        "detect" => Ico::Sparkles,
        "query" => Ico::Database,
        "look" | "read_image" => Ico::Image,
        "installed_apps" => Ico::Package,
        "web_search" | "web_read" => Ico::Globe,
        "flag" | "unflag" => Ico::Flag,
        "highlight" => Ico::Highlighter,
        "summary" => Ico::FileText,
        "tip" => Ico::Lightbulb,
        "clear" => Ico::Eraser,
        "skill" | "Skill" | "load_skill" => Ico::BookOpen,
        _ => Ico::Layers,
    }
}

fn item_ms(i: &ChatItem) -> u64 {
    match &i.kind {
        ItemKind::Tool(t) => t.ms.unwrap_or(0),
        ItemKind::Thinking { ms, .. } => ms.unwrap_or(0),
        _ => 0,
    }
}

fn mono_box(text: String, p: &Pal) -> Div {
    div()
        .w_full()
        .max_h(px(220.))
        .overflow_hidden()
        .px(px(8.))
        .py(px(6.))
        .rounded(px(6.))
        .bg(p.bg)
        .border_1()
        .border_color(p.border)
        .font_family(if cfg!(windows) { "Cascadia Mono" } else { "Menlo" })
        .text_size(px(11.))
        .text_color(p.text2)
        .child(text)
}

fn clip(s: &str, n: usize) -> String {
    if s.len() <= n {
        return s.to_string();
    }
    let mut cut = n;
    while !s.is_char_boundary(cut) {
        cut -= 1;
    }
    format!("{}…", &s[..cut])
}

fn pretty(v: &serde_json::Value) -> String {
    serde_json::to_string_pretty(v).unwrap_or_default()
}

/// Rendered by the virtual list for the rows in view.
pub fn render_row(app: &WeakEntity<HeftApp>, ix: usize, _window: &mut Window, cx: &mut App) -> AnyElement {
    let Some(entity) = app.upgrade() else { return div().into_any_element() };
    let (row, pulse, width) = {
        let a = entity.read(cx);
        (a.ai.cu.rows.get(ix).cloned(), a.ai.pulse, a.settings.ai_width)
    };
    let Some(row) = row else { return div().into_any_element() };
    let p = pal(cx);
    let el = match row {
        Row::User { text, .. } => h_flex().justify_end().child(
            div()
                .max_w(px(width * 0.82))
                .px(px(12.))
                .py(px(8.))
                .rounded(px(12.))
                .bg(p.control)
                .text_size(px(13.))
                .when(crate::i18n::rtl(), |d| d.text_right())
                .child(text),
        ),
        Row::Text { state, streaming, copy, id } => {
            let mut el = v_flex().gap(px(4.)).child(div().text_size(px(13.)).when(crate::i18n::rtl(), |d| d.text_right()).child(TextView::new(&state).selectable(true).stream_fade(streaming)));
            if let Some(text) = copy {
                let hover = p.hover;
                el = el.child(
                    h_flex().child(
                        div()
                            .id(("copy", id as usize))
                            .p(px(4.))
                            .rounded(px(5.))
                            .cursor_pointer()
                            .hover(move |s| s.bg(hover))
                            .child(Icon::new(Ico::Copy).size_3p5().text_color(p.text3))
                            .on_click(move |_, window, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(text.to_string()));
                                window.push_notification(t("chat-copied"), cx);
                            }),
                    ),
                );
            }
            el
        }
        Row::Block { id, items, live, open, details, open_lines } => render_block(app, &p, id, &items, live, open || details, details, &open_lines, pulse),
        Row::Image { id, png } => {
            let image = entity.update(cx, |a, _| a.ai.cu.image(&png));
            let w = app.clone();
            div().child(
                div()
                    .id(("img", id as usize))
                    .max_w(px(width - 40.))
                    .h(px(((width - 40.) * 2. / 3.).min(240.)))
                    .rounded(px(8.))
                    .overflow_hidden()
                    .border_1()
                    .border_color(p.border)
                    .cursor_pointer()
                    .child(img(image).size_full().object_fit(ObjectFit::Contain))
                    .on_click(move |_, window, cx| {
                        let png = png.clone();
                        let _ = w.update(cx, |this, cx| this.chat_lightbox(png, window, cx));
                    }),
            )
        }
        Row::Error { id, kind, text, last, open } => render_error(app, &p, id, kind, text, last, open),
        Row::Note { note, .. } => h_flex().justify_center().gap(px(6.)).text_size(px(11.5)).text_color(p.text3).child(
            Icon::new(match note {
                Note::Stopped => Ico::Square,
                _ => Ico::Layers,
            })
            .size_3(),
        )
        .child(t(match note {
            Note::Stopped => "chat-stopped",
            Note::Compacting => "chat-compacting",
            Note::Compacted => "chat-compacted",
            Note::CompactFailed => "chat-compact-failed",
        })),
    };
    div().w_full().px(px(14.)).py(px(5.)).child(el).into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn render_block(app: &WeakEntity<HeftApp>, p: &Pal, id: u64, items: &[Arc<ChatItem>], live: bool, open: bool, details: bool, open_lines: &[u64], pulse: u8) -> Div {
    let hover = p.hover;
    let ls = lines(items);
    let mut el = v_flex().gap(px(1.));
    if !live {
        // A finished turn: one quiet line, the steps under it on demand.
        let n: usize = items.len();
        let ms: u64 = items.iter().map(|i| item_ms(i)).sum();
        let w = app.clone();
        el = el.child(
            h_flex()
                .id(("blk", id as usize))
                .h(px(24.))
                .gap(px(6.))
                .rounded(px(5.))
                .text_size(px(12.))
                .text_color(p.text2)
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .child(Icon::new(Ico::ListTree).size_3p5().text_color(p.text3))
                .child(div().flex_1().child(ai_labels::actions_summary(n, ms)))
                .child(Icon::new(if open { Ico::ChevronDown } else { Ico::ChevronRight }).size_3p5().text_color(p.text3))
                .on_click(move |_, _, cx| {
                    let _ = w.update(cx, |this, cx| this.chat_toggle(1, id, cx));
                }),
        );
        if !open {
            return el;
        }
    }
    let alpha = [1., 0.55, 0.3, 0.55][(pulse % 4) as usize];
    for line in ls {
        let first = &line.items[0];
        let n = line.items.len();
        let (icon, label, running, failed, ms) = match &first.kind {
            ItemKind::Thinking { streaming, ms, .. } => (Ico::Brain, ai_labels::thinking_line(*streaming).to_string(), *streaming, false, ms.unwrap_or(0)),
            ItemKind::Tool(tc) => {
                let running = line.items.iter().any(|i| matches!(&i.kind, ItemKind::Tool(t) if t.result.is_none()));
                let failed = line.items.iter().any(|i| matches!(&i.kind, ItemKind::Tool(t) if t.failed));
                let st = if running { State::Running } else if failed { State::Failed } else { State::Done };
                let ms = line.items.iter().map(|i| item_ms(i)).max().unwrap_or(0);
                (tool_icon(&tc.name), ai_labels::tool_line(&tc.name, &tc.args, st), running, failed, ms)
            }
            _ => continue,
        };
        let key = line.key;
        let expanded = details || open_lines.contains(&key);
        let w = app.clone();
        let color = if failed { p.warn } else if running { p.text } else { p.text2 };
        el = el.child(
            h_flex()
                .id(("line", key as usize))
                .min_h(px(24.))
                .gap(px(6.))
                .pl(px(if live { 0. } else { 12. }))
                .rounded(px(5.))
                .text_size(px(12.))
                .text_color(color)
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .child(Icon::new(if running { Ico::LoaderCircle } else { icon }).size_3p5().flex_none().text_color(if running { p.accent.opacity(alpha) } else { p.text3 }))
                .child(div().flex_1().min_w_0().truncate().child(label))
                .when(n > 1, |d| d.child(div().flex_none().px(px(5.)).rounded_full().border_1().border_color(p.border).text_size(px(10.5)).text_color(p.text3).child(format!("×{n}"))))
                .when(ms > 0 && !running, |d| d.child(div().flex_none().text_color(p.text3).child(ai_labels::duration(ms))))
                .child(Icon::new(if expanded { Ico::ChevronDown } else { Ico::ChevronRight }).size_3().flex_none().text_color(p.text3))
                .on_click(move |_, _, cx| {
                    let _ = w.update(cx, |this, cx| this.chat_toggle(0, key, cx));
                }),
        );
        if expanded {
            let mut d = v_flex().pl(px(20.)).pb(px(6.)).gap(px(4.)).text_size(px(11.)).text_color(p.text3);
            for it in &line.items {
                match &it.kind {
                    ItemKind::Thinking { text, .. } => d = d.child(mono_box(clip(text, 3000), p)),
                    ItemKind::Tool(tc) => {
                        let full = if tc.name.contains("__") || matches!(tc.name.as_str(), "read_image" | "skill" | "read") { tc.name.clone() } else { format!("mcp__heft__{}", tc.name) };
                        d = d
                            .child(h_flex().child(div().flex_1().child(t("chat-tool"))).child(div().text_color(p.text2).child(full)))
                            .child(div().child(t("chat-request")))
                            .child(mono_box(clip(&pretty(&tc.args), 2000), p))
                            .child(div().child(t("chat-result")))
                            .child(mono_box(match &tc.result {
                                Some(r) if r.is_empty() => t("chat-no-result").to_string(),
                                Some(r) => clip(r, 3000),
                                None => t("chat-running").to_string(),
                            }, p));
                    }
                    _ => {}
                }
            }
            el = el.child(d);
        }
    }
    el
}

fn render_error(app: &WeakEntity<HeftApp>, p: &Pal, id: u64, kind: ErrorKind, text: SharedString, last: bool, open: bool) -> Div {
    let (title, body, action) = match kind {
        ErrorKind::NoKey => ("err-nokey-title", "err-nokey-body", "err-nokey-action"),
        ErrorKind::Network => ("err-network-title", "err-network-body", "err-retry"),
        ErrorKind::Other => ("err-other-title", "err-other-body", "err-retry"),
    };
    let w = app.clone();
    let w2 = app.clone();
    v_flex()
        .gap(px(6.))
        .px(px(12.))
        .py(px(10.))
        .rounded(px(10.))
        .bg(p.warn_bg)
        .border_1()
        .border_color(p.warn.opacity(0.35))
        .child(
            h_flex()
                .gap_2()
                .text_size(px(13.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(Icon::new(if kind == ErrorKind::NoKey { Ico::KeyRound } else { Ico::CircleAlert }).size_4().text_color(p.warn))
                .child(t(title)),
        )
        .child(div().text_size(px(12.5)).text_color(p.text2).child(t(body)))
        .when(kind == ErrorKind::NoKey, |d| d.child(div().text_size(px(12.5)).text_color(p.text2).child(t("err-nokey-agents"))))
        .child(
            h_flex()
                .gap_3()
                .when(kind == ErrorKind::NoKey || last, |d| {
                    d.child(Button::new(("err-act", id as usize)).small().primary().label(t(action)).on_click(move |_, _, cx| {
                        let _ = w.update(cx, |this, cx| {
                            if kind == ErrorKind::NoKey {
                                this.chat_sheet(Sheet::Settings, cx);
                            } else {
                                this.ai.hub.retry();
                            }
                            this.touch(P_AI, cx);
                        });
                    }))
                })
                .child(
                    div()
                        .id(("err-more", id as usize))
                        .text_size(px(11.5))
                        .text_color(p.text3)
                        .cursor_pointer()
                        .child(t(if open { "err-hide-details" } else { "err-details" }))
                        .on_click(move |_, _, cx| {
                            let _ = w2.update(cx, |this, cx| this.chat_toggle(2, id, cx));
                        }),
                ),
        )
        .when(open, |d| d.child(mono_box(text.to_string(), p)))
}
