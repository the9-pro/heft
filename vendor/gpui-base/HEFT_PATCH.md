# gpui-base 0.9.1, changed for Heft

Copy of the crates.io package `gpui-base` 0.9.1 (Longbridge gpui-kit), Apache-2.0 (`LICENSE-APACHE`).
Plugged in by `[patch.crates-io]` in the root `Cargo.toml`. Every change is marked `heft: rtl` or
`heft: wheel` (the wheel step in `src/input/base/state.rs`, see `vendor/gpui-pre/HEFT_PATCH.md`); the `heft: rtl` ones are
in `src/text/inline_flow.rs` (markdown paragraphs with inline code, images or custom inline nodes,
such as the assistant's answers in the chat).

## What and why

- `spans_width` measured a range as `x_for_index(end) - x_for_index(start)`. In right-to-left text that
  difference is meaningless, so every check said the line overflowed and paragraphs broke after each word.
  It now uses `LineLayout::range_width` (from `vendor/gpui-pre`), the same number for left-to-right text.
- `layout_measured_flow`: in a paragraph whose first strong letter is right-to-left the runs of each line
  are laid out from the right (their order reversed); when the text style asks for `TextAlign::Right` and
  there is a wrap width, lines are aligned to its right edge and the flow takes the whole width.
  Each run is still shaped in its own direction (its first strong letter).
- `Cargo.lock` of the package dropped.

## Upstream

No matching change found in longbridge/gpui-kit as of 2026-11-17. Remove together with `vendor/gpui-pre`:
delete this folder and its line under `[patch.crates-io]`, check `tools\shots-lang.ps1 ar` with a chat
answer that has inline code (script step `say:`).
