---
question: "What keyboard shortcuts does gpui-starter have?"
description: "Cmd+K or Ctrl+K opens the command launcher, Cmd/Ctrl+B toggles the sidebar and Cmd/Ctrl+1 to 9 switch pages. Alt+Space is global on macOS and Windows."
category: "Features"
order: 11
---

Press **Cmd+K** on macOS or **Ctrl+K** on Linux and Windows to open the command launcher, **Cmd+B** or **Ctrl+B** to toggle the sidebar, and **Cmd+1** to **Cmd+9** or **Ctrl+1** to **Ctrl+9** to switch pages. On macOS and Windows, **Alt+Space** opens the launcher from any application. To change a shortcut, edit `src/services/keys.rs` or `src/app/init.rs` and rebuild. The app has no shortcut editor.

## Shortcuts inside the app

| Action | macOS | Linux and Windows |
|--------|-------|-------------------|
| Open or close the command launcher | Cmd+K | Ctrl+K |
| Open the command launcher, outside text fields | / | / |
| Toggle the sidebar | Cmd+B | Ctrl+B |
| Go to page 1 to 9 | Cmd+1 to Cmd+9 | Ctrl+1 to Ctrl+9 |
| Toggle the dictation demo window (`gallery` feature) | Option+Shift+D | Alt+Shift+D |
| Restart the app | Ctrl+R | Ctrl+R |
| Quit | Cmd+Q | Alt+F4 |
| Close the launcher or a focused floating window | Escape | Escape |

Page numbers follow the sidebar order. In the default build they are Home, Form, Settings, Notifications, Diagnostics, Query Playground, Error Playground, About and Sign In.

Undo and Redo for theme mode changes are in the Edit menu and the launcher. They have no shortcut. See [undo and redo](/faq/undo-redo-support/).

## System-wide hotkeys

These work while another application has focus. They are registered on macOS and Windows, not on Linux.

| Hotkey | Action |
|--------|--------|
| Alt+Space (Option+Space on macOS) | Open or close the command launcher |
| Alt+Shift+D (Option+Shift+D on macOS) | Toggle the dictation demo window |

Alt+Shift+D is registered in every build, but only the `gallery` feature gives it a handler. In the default build it writes a warning to the log and does nothing else.

The switch under Settings > Shortcuts turns both hotkeys on or off, although its label mentions only the launcher. The value is saved as `global_shortcut_enabled` in `state.json`. If the OS refuses either hotkey, for example because another app owns it, neither is active. The [Diagnostics page](/faq/diagnostics/) shows the error.

## Where each shortcut is defined

- `src/services/keys.rs`: the keys for the launcher, the sidebar, page numbers and Alt+Shift+D.
- `src/app/init.rs`: bindings for the launcher, `/`, Alt+Shift+D, restart and quit.
- `src/shell/root/app_root/state.rs`: bindings for page numbers and the sidebar.
- `src/platform/input/shortcuts.rs`: the `ACCELERATORS` table of system-wide hotkeys.

## Add a shortcut

Declare the action, bind it in `app::init` (`src/app/init.rs`), and handle it with `cx.on_action`:

```rust
use gpui_kit::App;

gpui_kit::actions!(my_feature, [MyAction]);

fn init(cx: &mut App) {
    cx.bind_keys([
        crate::services::keys::binding("secondary-shift-n", MyAction, None, cx),
    ]);

    cx.on_action(|_: &MyAction, _cx| {
        tracing::info!("my action");
    });
}
```

In a key string, `secondary-` means Cmd on macOS and Ctrl on Linux and Windows. Avoid `cmd-`, which binds the Windows key outside macOS.

## Limit a shortcut to one view

Pass a context as the third argument, for example `Some("MyView")`, and set `.key_context("MyView")` on the view's element. `Some("!Input")` skips text fields.

When two bindings match the same keys, GPUI prefers the one whose context is deepest in the focused element tree. A binding with no context counts as deepest, and ties go to the binding added last. So a view's binding overrides a global one only if its context is the innermost one in focus and it was added later. Use a different key if you cannot guarantee both.

## Related

- [Command launcher](/docs/command-launcher/): how the launcher works and how to add a command.
