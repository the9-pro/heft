# gpui-pre-windows 0.3.12, changed for Heft

Copy of the crates.io package `gpui-pre-windows` 0.3.12 (Zed's `gpui_windows`, snapshot of zed@d2a4fb6),
Apache-2.0 (`LICENSE-APACHE`). Plugged in by `[patch.crates-io]` in the root `Cargo.toml`.
Every change is marked `heft: rtl` (all in `src/direct_write.rs`), `heft: min size` (in `src/events.rs`,
`handle_get_min_max_info_msg`: the minimum window size is limited to the work area of the monitor, so that the
caption buttons stay on small or strongly scaled screens), `heft: device`, `heft: size`, `heft: wheel`,
`heft: idle` or `heft: vsync` (see "Window and graphics").

## Right-to-left text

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
- `is_line_separator` also takes VT, FF, CR and NEL, at which DirectWrite breaks the line too, and
  the segments between them go right to left in a right-to-left paragraph;
  `GetLineMetrics` is asked again with a larger buffer when a line has more than four rows; when shaping
  fails, the empty layout keeps the text's length (`rtl_rows` in `gpui-pre` read past its end).
- Test `tabs_preserve_native_advances_and_cursor`: the three Hebrew inputs are left out (their caret model
  assumed x grows with the byte index); test `glyph_xs_of_right_to_left_runs_go_left_from_the_origin` added.
- `Cargo.lock` of the package dropped (unused for a dependency).

Paragraph wrapping and the markdown flow are fixed in `vendor/gpui-pre` and `vendor/gpui-base`.

## Window and graphics

- `heft: device`: when the graphics device was lost and could not be made again within half a second,
  upstream panicked on the vsync thread (the only source of repaints) or on the UI thread. Now
  `begin_vsync_thread` tries again every second; a renderer that could not take the new devices draws
  nothing meanwhile (`handle_device_lost`, `mark_drawable`) and asks for another try through
  `invalidate_devices`. `DirectXRenderer::disable_direct_composition` is a field, because after a failed
  try `direct_composition` is empty and the next one would have switched composition off. Upstream
  PR #63500 does something similar.
- `heft: size`: `handle_size_msg` resizes the renderer also on the first `WM_SIZE` after a minimise
  (it kept the old size, so a window restored to another size was black outside its old area).
- `heft: wheel`: "One screen at a time" (`WHEEL_PAGESCROLL`) scrolls by most of the window instead of
  to the end (the scrolled element limits it to its own size, see `vendor/gpui-pre/HEFT_PATCH.md`), and a changed wheel setting is picked up while running (`SPI_SET...` codes).
- `heft: idle`: the vsync thread invalidates only windows that are visible and not minimised.
- `heft: vsync`: the fallback interval in `get_dwm_interval` no longer divides by zero.

## Upstream

- zed-industries/zed PR #57237 "gpui_windows: Fix DirectWrite RTL glyph runs" (open, not merged as of
  2026-11-17) does the same with sorting and a utf16→utf8 table. Issue #31102 (RTL, open).
- PR #65344 (closed without merge, 2026-10-08) touched only the wgpu/cosmic-text backend and line_layout.

## Removing

When a gpui-kit release brings a gpui-pre whose `direct_write.rs` reads `bidiLevel` in `DrawGlyphRun`:
the `heft: rtl` hunks can go (then look at `tools\shots-lang.ps1 ar` and he). Delete this folder and its line
under `[patch.crates-io]` only when "Window and graphics" and `heft: min size` are fixed there as well.
To move the patch to a newer gpui-pre instead: copy the new package here and apply the `heft:` hunks
(`git diff --no-index <registry copy> vendor/gpui-pre-windows` shows them).
