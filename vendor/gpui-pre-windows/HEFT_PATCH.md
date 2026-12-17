# gpui-pre-windows 0.3.12, changed for Heft

Copy of the crates.io package `gpui-pre-windows` 0.3.12 (Zed's `gpui_windows`, snapshot of zed@d2a4fb6),
Apache-2.0 (`LICENSE-APACHE`). Plugged in by `[patch.crates-io]` in the root `Cargo.toml`.
Every change is marked `heft: rtl`; all of them are in `src/direct_write.rs`.

## What and why

Right-to-left text (Arabic, Persian, Urdu, Hebrew) came out with its letters in reverse order.
DirectWrite does the bidirectional analysis and the shaping itself, but the renderer callback
(`DrawGlyphRun`) ignored `DWRITE_GLYPH_RUN.bidiLevel` and put every run's glyphs left to right after the
previous run. Runs come in logical order, and the glyphs of a right-to-left run (odd level) go leftwards
from its baseline origin, which is the run's right edge.

- `layout_line_without_separators`: a line whose first strong letter is right-to-left (UAX #9 P2/P3,
  `gpui::text_starts_rtl`) gets `DWRITE_READING_DIRECTION_RIGHT_TO_LEFT`, no wrapping and a layout box 0 wide
  (an infinite width is refused with that direction; the text, aligned to the box's right edge, runs left
  of it). A line with any right-to-left letter (`gpui::text_has_rtl`) is drawn in "bidi" mode: runs placed
  from their baseline origins, then shifted so the line starts at 0, sorted left to right, width from
  `GetMetrics`. Same cost as before (one layout pass, measured 11 µs per short Arabic line either way).
  Lines without right-to-left letters take the old code path unchanged (same pixels, same speed).
- `DrawGlyphRun`: in bidi mode `glyph_xs` places the glyphs (a pure function, tested), and the glyphs of a
  right-to-left run are reversed so each run reads left to right as gpui expects. Tabs take DirectWrite's
  own position there.
- `StringIndexConverter::advance_to_utf16_ix` seeks again from the start when asked for an earlier index
  (in a bidirectional line runs may come out of text order).
- Test `tabs_preserve_native_advances_and_cursor`: the three Hebrew inputs are left out (their caret model
  assumed x grows with the byte index); test `glyph_xs_of_right_to_left_runs_go_left_from_the_origin` added.
- `Cargo.lock` of the package dropped (unused for a dependency).

Paragraph wrapping and the markdown flow are fixed in `vendor/gpui-pre` and `vendor/gpui-base`.

## Upstream

- zed-industries/zed PR #57237 "gpui_windows: Fix DirectWrite RTL glyph runs" (open, not merged as of
  2026-11-17) does the same with sorting and a utf16→utf8 table. Issue #31102 (RTL, open).
- PR #65344 (closed without merge, 2026-10-08) touched only the wgpu/cosmic-text backend and line_layout.

## Removing

When a gpui-kit release brings a gpui-pre whose `direct_write.rs` reads `bidiLevel` in `DrawGlyphRun`:
delete this folder and its line under `[patch.crates-io]`, then look at `tools\shots-lang.ps1 ar` (and he).
To move the patch to a newer gpui-pre instead: copy the new package here and apply the `heft: rtl` hunks
(`git diff --no-index <registry copy> vendor/gpui-pre-windows` shows them).
