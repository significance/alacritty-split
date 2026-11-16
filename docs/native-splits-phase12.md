# Native splits: Phase 12 keyboard divider resize

## Behaviour

- New actions `GrowPaneLeft`, `GrowPaneRight`, `GrowPaneUp`, `GrowPaneDown`, bindable on
  every platform. Each finds the nearest ancestor split of the focused pane with the
  matching orientation (vertical for Left/Right, horizontal for Up/Down) and moves its
  divider one cell (the shared cell width or height, rounded, at least 1 px) towards
  that side's opposite, so the named side grows.
- macOS defaults: Option+Shift+Left/Right/Up/Down. Trade-off chosen by the user: these
  keys no longer reach the shell or editors.
- Silent no-ops (nothing logged, nothing redrawn): one pane, zoomed (zoom is kept), no
  matching ancestor split, divider already at a minimum.

## Implementation

- `Layout::enclosing_split(pane, orientation)` and `Layout::nudge_split(path, delta,
  params)` in `pane/layout.rs`. `nudge_split` reads the divider's current position from
  the geometry and calls `drag_split`, so clamping is identical to a pointer drag; it
  returns `Ok(None)` and leaves the tree untouched when the geometry would not change.
- `PaneCommand::Grow(FocusDirection)` is queued from `input/mod.rs` and handled by
  `WindowContext::grow_pane`, which calls `refresh_pane_sizes()` only on a change.

## Verification

- Linux: `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test` (new layout
  tests: nearest matching ancestor in a nested tree, both orientations, other ratios
  untouched, clamping at both minima with `None` and an unchanged tree).
- macOS type-check: `cargo check --target aarch64-apple-darwin -p alacritty` clean.
- Mac checklist: `private/issues/12-divider-keys.md`.
