---
question: "How do I use the command launcher (Cmd+K or Ctrl+K)?"
description: "Press Cmd+K on macOS or Ctrl+K on Linux and Windows, type to filter the commands, then press Enter. To add a command, edit src/services/commands.rs."
category: "Features"
order: 9
---

Press **Cmd+K** (macOS) or **Ctrl+K** (Linux, Windows) to open the command launcher. Type to filter the list, then press **Enter** to run the selected command. Press **/** to open it too, unless a text field has focus. Press the shortcut again to close it. On macOS and Windows, **Alt+Space** opens it from any application.

## Built-in commands

Every entry in `REGISTRY` in `src/services/commands.rs` appears in the launcher:

- **Pages:** Home, Settings, and About. The standard build enables Form, Notifications, Diagnostics and Sign In. Open system controls and Open desktop widgets need the `system-controls` and `desktop-widgets` features.
- **Theme:** Light Mode and Dark Mode switch the mode. To pick one of the 40 theme variants (from 24 bundled themes), use the Theme submenu in the app menu.
- **Tools:** Start Demo Task, Check Connectivity, Copy Diagnostics, Open Logs Folder, Open Config Folder, Undo, Redo, and Restart. Open system charts needs `menubar-charts`, and the guided tour needs `tutorial`.
- **Account:** Sign Out, enabled while you are signed in.

A command whose feature is off or whose condition is not met stays in the list, disabled, with a reason. Undo is disabled when the undo stack is empty, and Copy Diagnostics when no clipboard backend is available.

| Key | Action |
|-----|--------|
| Up / Down | Move through the list |
| Enter | Run the selected command and close the launcher |
| Escape | Close without running anything |

Clicking outside the launcher closes it.

## Search

The filter is fuzzy. It scores the localized title, and tries the subtitle at a reduced score only when the title does not match. Typing `light` matches Light Mode. An empty query lists every command in `REGISTRY` order.

## Adding a command

1. Add a variant to `CommandId` in `src/services/commands.rs`.
2. Add a `CommandSpec` to `REGISTRY` with title and subtitle keys and an icon. Its position sets the display order. Add the keys to `locales/en.yml` and `locales/zh-CN.yml`:

```rust
command(CommandId::ExportData, "command_export_data", "command_export_data_subtitle", IconName::Info),
```

3. Add the variant to `ALL_COMMAND_IDS` in `src/services/commands.test.rs`. The test fails if that list and `REGISTRY` differ.
4. Add an arm to `availability()`. The match has no wildcard, so the build fails until you add one. Use `feature_availability(cfg!(feature = "..."), "<reason key>")` for feature-gated commands and `disabled_reason("<key>", !condition)` for runtime checks.
5. Add an arm to `execute()`. `services` cannot import `features`. To run feature code, register a handler with `commands::set_handler` in `src/app/init.rs`, as `OpenMenubarCharts` and `StartTour` do.

You never edit `src/features/command_palette.rs`. The launcher reads `REGISTRY`.

## Popup window

The launcher is a 620 x 460 px popup window. Only one can be open: pressing the shortcut again closes it. For placement, the window flow, and the registry internals, see the [command launcher docs](/docs/command-launcher/).

## Related

- [Command launcher documentation](/docs/command-launcher/)
- [Keyboard shortcuts FAQ](/faq/keyboard-shortcuts/)
- [Building a command palette in Rust with GPUI](/blog/command-palette-rust-tutorial/)
