# gpui-pre 0.3.12, changed for Heft

Copy of the crates.io package `gpui-pre` 0.3.12 (Zed's GPUI, snapshot of zed@d2a4fb6), Apache-2.0
(`LICENSE-APACHE`). Plugged in by `[patch.crates-io]` in the root `Cargo.toml`. Every change is marked
`heft: rtl`, `heft: panic` or `heft: wheel`.

## What and why

GPUI wraps a line by walking its shaped glyphs left to right on screen. For a right-to-left paragraph that
puts the paragraph's end on the first row. Now:

- `src/text_system/rtl.rs` (new): `text_starts_rtl` (first strong character, UAX #9 P2/P3) and
  `text_has_rtl`, used by the Windows backend too; `LineLayout::range_width` (width of a byte range also
  when bidi puts its glyphs in several places; for left-to-right text the old `x_for_index` difference);
  `rtl_rows` breaks a right-to-left paragraph into rows in logical order (at `LineWrapper::break_indices`,
  a too long word between clusters; with `max_lines` the rest after the last row is dropped, so its start
  shows; a line the platform could not shape stays one row); `stack_rtl_rows` shapes each row on its own (a row that starts with a left-to-right word gets a
  RIGHT-TO-LEFT MARK in front, dropped afterwards) and stacks the rows along x with wrap boundaries,
  the shape `paint_line` already understands.
- `src/text_system/line_layout.rs`, `layout_wrapped_line`: a wrapped right-to-left paragraph goes through
  `rtl_rows`/`stack_rtl_rows`; everything else as before.
- `src/text_system.rs`: `mod rtl` and its re-exports.
- Package trimmed: `examples/` (5 MB) and the `[[example]]` entries of `Cargo.toml` removed, `Cargo.lock` not
  copied. The crate's own tests do not build outside the Zed workspace anyway.

Not done: caret position, hit testing and selection (`x_for_index`, `index_for_x`, `closest_index_for_x`)
still assume x grows with the byte index, so in right-to-left text the caret and the selection are off.

## Panics in background tasks (`heft: panic`)

`src/executor.rs`, `BackgroundExecutor::spawn_with_priority`: the future runs inside `catch_unwind`; a panic
leaves the task pending for ever instead of closing it. A closed task makes whoever awaits it panic with
"Task polled after completion", and that is usually a foreground task on the main thread, where a panic
loses the entity being updated and unwinds into the window procedure (abort). Heft's panic hook
(`crates/heft/src/crash.rs`) writes the log and the window reports it. Needs `panic = "unwind"` (root
`Cargo.toml`). Removing: drop the `let future = async move { ... }` block.

## One screen per wheel notch (`heft: wheel`)

With the Windows mouse setting "One screen at a time" `gpui-pre-windows` sends a step the size of the window
and sets `WHEEL_BY_PAGE` (`src/interactive.rs`). `ScrollDelta::page_limited` then limits the step to 90 % of
the scrolled element (`paint_scroll_listener` in `src/elements/div.rs`, `src/elements/list.rs`, the text input
in `gpui-base`), otherwise rows of a list smaller than the window were skipped. With a number of lines set,
nothing changes. Removing: together with the `heft: wheel` hunks of the other two packages.

## Upstream

- zed-industries/zed PR #65344 "Improve Arabic and bidirectional text support across GPUI" (closed without
  merge, 2026-10-08): bidi-aware `x_for_index`/`index_for_x` and wrap ends in `line_layout.rs`, forced LTR
  removed in the wgpu backend. PR #57239 (bidi line mapping and caret, closed). Issue #31102 (open).

## Removing

The `heft: panic` block can stay or go on its own. When gpui-kit moves to a gpui-pre that wraps right-to-left paragraphs: delete this folder and its line under
`[patch.crates-io]`; `gpui-pre-windows` and `gpui-base` patches call `gpui::text_starts_rtl`,
`gpui::text_has_rtl` and `LineLayout::range_width`, so drop or port them in the same step.
`git diff --no-index <registry copy> vendor/gpui-pre` shows every change.
