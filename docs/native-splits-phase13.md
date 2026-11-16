# Native splits: Phase 13 Cmd+Q asks before quitting

## Behaviour

- Cmd+Q, or Alacritty > Quit in the menu bar, shows a warning in the focused window's
  message bar: "Quit Alacritty? Press Cmd+Q again within 3 seconds to confirm, Esc to
  cancel." Nothing exits.
- A second request within 3 seconds quits the application through the normal
  `event_loop.exit()` -> `Processor::exiting` path.
- The timeout, Esc (which pops the message), or the message's close button cancel. A
  request made after the prompt was dismissed arms again rather than quitting.
- `window.confirm_quit = false` quits immediately, as upstream.
- New action `QuitApplication` runs the same confirmation on any platform.
  `Action::Quit` keeps its upstream meaning (close the focused terminal).

## Mechanism

winit 0.30.13 builds the application menu with a Quit item whose action is
`terminate:` and key equivalent Cmd+Q. AppKit dispatches menu key equivalents before
the key reaches a window, and winit does not implement `applicationShouldTerminate:`,
so nothing could veto it. After the first window is created,
`macos::quit_menu::install` walks `NSApp.mainMenu`, finds every `terminate:` item and
retargets it to `AlacrittyQuitTarget confirmQuit:` (an objc2 `define_class!` object
kept alive by `Processor`, since menu items hold targets weakly). That method sends
`EventType::QuitRequested`. The key equivalent is unchanged. If no item is found, a
warning is logged and Cmd+Q quits immediately.

The state machine is the pure type `quit_confirm::QuitConfirm` with unit tests.

## Deviation from the card

"Any other key cancels" is not implemented. With `QuitApplication` bound to a key, the
second press itself is a key event, and telling it apart from "any other key" needs
binding resolution in the processor. Esc, the close button and the 3 second timeout
cancel; typing in the shell does not.

## Verification

- Linux: `cargo fmt --check`, `cargo clippy --all-targets`, `cargo test`.
- macOS type-check from the Linux sandbox:
  `cargo check --target aarch64-apple-darwin -p alacritty` clean (no link, no run).
  `cargo clippy` for that target reports only the pre-existing upstream
  `collapsible_match` lint in `input/mod.rs`.
- Never run: `macos/quit_menu.rs` (menu walk, retargeting, `confirmQuit:`), and the
  `quit_target` field and install call in `event.rs`.
- Mac checklist: `private/issues/13-quit-confirm.md`.
