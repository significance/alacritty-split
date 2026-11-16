# Native splits: Phase 10 proportional resize

## Status: cause NOT confirmed

The user reported that on window resize the divider keeps its pixel position and only
the pane nearest the dragged edge changes. Code reading in the Linux sandbox did not
find a path that rewrites a split ratio on resize, and a new headless test proves the
layout plumbing keeps a dragged 1/4 divider at 1/4 (within 1 px) across grow, shrink,
both axes and message bar lines. The changes below remove the two plausible runtime
causes and add tracing; the Mac run decides whether the report is fixed.

## Changes

- `Display::handle_update` queues a GL surface resize whenever the window size changes.
  Before, the surface was only resized when some pane's `size_info` changed, so a
  resize that left every pane's grid and size unchanged could keep a stale surface that
  macOS scales and anchors to the old frame (card suspect 3).
- A divider drag is cancelled on `Resized` and `Focused(false)`, so a drag whose mouse-up
  was never seen cannot pin the divider to the pointer (card suspect 5). `CursorLeft`
  does not cancel, because dragging a divider past the window edge is normal.
- `trace!` in `WindowContext::update_geometry` logs window size, layout bounds, the
  tree (with every `SplitRatio`), pane rects and divider rects. Run with `-vvv`.

## Tests

- `display::pane_size_tests::dragged_quarter_divider_keeps_its_fraction_across_window_resizes`
  builds `LayoutParams` through `display::layout_params` for five window sizes.
- Not done: the card's "two `Resized` in one batch" test. `PendingUpdate::set_dimensions`
  overwrites, and `handle_update` takes the update once per batch, so the last size wins
  by construction; no event-level harness exists to test it headlessly.

## Mac checklist

`private/issues/10-proportional-resize.md`. With `-vvv`, the `Pane geometry` trace lines
show whether the ratio stays fixed while the divider rect moves.
