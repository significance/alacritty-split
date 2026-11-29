# Native splits: Phase 11 native fullscreen by default

## Changes

- `window.startup_mode` defaults to `Fullscreen` on macOS only (upstream, and this fork
  on other platforms: `Windowed`). The default is selected with `cfg_attr(target_os =
  "macos")` on the enum variant. Setting `startup_mode = "Windowed"` restores upstream
  behaviour on macOS.
- On macOS the startup mode is applied to the first window of the process only.
  Cmd+N, Cmd+T and IPC `create-window` windows open windowed, so with the system
  default "Prefer tabs: in full screen" they join the fullscreen window as tabs in the
  same Space rather than each creating a new Space. A window carrying a tabbing
  identifier never requests fullscreen itself.
- Cmd+Enter is bound to `ToggleFullscreen` (AppKit `toggleFullScreen:`, a real Space)
  instead of `ToggleSimpleFullscreen`. Ctrl+Cmd+F keeps its upstream binding.
  `ToggleSimpleFullscreen` remains available as an action without a fork default.

## Why simple fullscreen misbehaved

winit 0.30.13 implements `set_simple_fullscreen(true)` by saving
`NSApp.presentationOptions`, setting `AutoHideDock | AutoHideMenuBar`, and resizing the
window to the screen frame. The window stays a normal window in the current Space:

- the Dock is only auto-hidden. Presentation options are app-global and are restored or
  replaced when another window toggles, which can leave the Dock drawn over a window
  that is still full-screen;
- no Space is created, so Ctrl+Left / Ctrl+Right have nothing to switch to, and new
  windows open on top of the full-screen one in the same Space.

Native fullscreen avoids both.

## Verification

- Linux sandbox: `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test`.
  New test `config::window::tests::default_startup_mode_is_native_fullscreen`; the
  binding enumeration test expects `ToggleFullscreen` for Cmd+Enter.
- Not compiled here (macOS only): the `FIRST_WINDOW` static and the fullscreen
  selection in `display/window.rs`.
- Mac checklist: see `private/issues/11-native-fullscreen.md`.
