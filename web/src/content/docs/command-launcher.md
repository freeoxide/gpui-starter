---
title: "Command palette for a GPUI app (Cmd+K launcher)"
label: Command launcher
description: "How the gpui-starter command palette works: the Cmd+K or Ctrl+K popup, fuzzy search, availability checks, and how to register a new command."
---

The command launcher is the command palette in gpui-starter. Press `Cmd+K` on macOS or `Ctrl+K` on Linux and Windows to open it. Pressing `/` also opens it, unless a text field has focus. On macOS and Windows, the global shortcut `Alt+Space` opens it from other apps when the `global_shortcut_enabled` setting is on. The launcher filters the command registry as you type and runs the selected command.

| File | Responsibility |
|------|---------------|
| `src/features/command_palette.rs` | Popup window, search input, result list, keyboard handling |
| `src/services/commands.rs` | `CommandId`, the `REGISTRY`, availability checks, `execute()` |

For build and run steps, see the [getting started guide](/docs/getting-started/). For how the parts fit together, see the [architecture overview](/docs/architecture/).

## How it works

The launcher opens a `WindowKind::PopUp` window centered on the primary display. A `LauncherOpen` global stops a second window from opening. A second open request closes the open launcher instead.

```flow
User presses Cmd+K or Ctrl+K
  `ToggleSearch` action
  `open_launcher()`
  PopUp window with `LauncherRoot` entity
  `Launcher` entity  # search input + result list

User selects a command
  `LauncherEvent::Act(LauncherActionKind::Execute(CommandId))`
  `commands::execute(command_id, cx)`
  Window closes
```

`LauncherRoot` removes the window as soon as it loses activation, so clicking outside the popup closes it. A deferred close flashes on macOS.

## CommandId and CommandSpec

Each command has a variant in `CommandId`. The enum derives `Serialize` and `Deserialize`. If you rename a variant, add a serde alias so saved values with the old name still load.

Each entry in `REGISTRY` is a `CommandSpec`:

| Field | Purpose |
|-------|---------|
| `id` | The `CommandId` used for dispatch |
| `title_key` | Locale key for the row title |
| `subtitle_key` | Locale key for the line below the title |
| `icon` | `IconName` shown beside the title |

Navigation commands such as `OpenHome` emit `AppEventKind::Navigate(AppRoute)` on the app event bus. See [routing and navigation](/docs/routing/).

## Built-in commands

`REGISTRY` in `src/services/commands.rs` lists the commands in display order for an empty query. Titles come from `locales/en.yml`.

| CommandId | Title | Available when |
|-----------|-------|----------------|
| `OpenHome` | Home | Always |
| `OpenForm` | Form | `form` feature |
| `OpenSettings` | Settings | Always |
| `OpenNotifications` | Notifications | `notifications` feature |
| `OpenDiagnostics` | Diagnostics | `diagnostics` feature |
| `OpenAbout` | About | Always |
| `OpenSystemControls` | Open system controls | `system-controls` feature |
| `ThemeLight` | Light Mode | Always |
| `ThemeDark` | Dark Mode | Always |
| `StartDemoTask` | Start Demo Task | Always |
| `CheckConnectivity` | Check Connectivity | Always |
| `CopyDiagnostics` | Copy Diagnostics | Clipboard backend present |
| `OpenLogsFolder` | Open Logs Folder | File opener present |
| `OpenConfigFolder` | Open Config Folder | File opener present |
| `Undo` | Undo | Undo history not empty |
| `Redo` | Redo | Redo history not empty |
| `Restart` | Restart | Unix or Windows |
| `OpenMenubarCharts` | Open system charts | `menubar-charts` feature, native builds |
| `StartTour` | Start guided tour | `tutorial` feature |
| `SignIn` | Sign In | `sign-in` feature |
| `SignOut` | Sign Out | `auth-core` feature and a signed-in session |
| `OpenDesktopWidgets` | Open desktop widgets | `desktop-widgets` feature |

The default build (`standard`) enables `form`, `sign-in`, `notifications`, `diagnostics`, and `auth-core`. The `full` feature adds `system-controls`, `tutorial`, `desktop-widgets`, and `menubar-charts`.

## Availability

`availability()` in `src/services/commands.rs` decides whether a row is enabled. A disabled row stays in the list, and its subtitle ends with the reason in parentheses. `execute()` checks availability again, so a command that becomes unavailable while the launcher is open does not run.

`desktop_actions::snapshot` reports whether the clipboard and file opener backends are present. The undo and redo state comes from `undo_stack`.

## Command execution

`execute()` matches on the `CommandId` and runs the handler. Navigation commands emit `AppEventKind::Navigate`. Copy and open failures are reported by `desktop_actions`, and `execute()` only logs them at `warn` level.

## Registering a new command

1. Add a variant to `CommandId` in `src/services/commands.rs`.
2. Add a `CommandSpec` to `REGISTRY`. Add its title and subtitle keys to `locales/en.yml` and `locales/zh-CN.yml`. Position in `REGISTRY` sets the display order for an empty query, so keep related commands together.

   ```rust
   command(CommandId::MyNewCommand, "command_my_new", "command_my_new_subtitle", IconName::Info),
   ```

3. Add the variant to `ALL_COMMAND_IDS` in `src/services/commands.test.rs`. The test fails if the list and `REGISTRY` differ in length, or if a command is missing from either.
4. Add an arm to `availability()`. Put the variant in the always-enabled arm only if it always works. A feature-gated command uses `feature_availability(cfg!(feature = "..."), "<reason key>")`. A runtime check uses `disabled_reason("<key>", !condition)`.
5. Add an arm to `execute()`. Handlers can assume the command is enabled, because `execute()` returns early for disabled commands. Report failures through the owning service, as `desktop_actions` does.

## Popup window

The window settings are set in `open_launcher()`:

| Property | Value |
|----------|-------|
| Size | 620 x 460 px, fixed |
| Position | Horizontally centered on the primary display, 12% of the display height from the top. Falls back to (200, 120) px when no display is found. |
| Background | `Blurred` |
| Title bar | None |
| Movable | Yes |
| Resizable | No |

On macOS, `LauncherRoot::new` calls `LiquidGlass::install`, which attaches an `NSGlassEffectView` to the window. The call does nothing if the OS does not provide that class.

## Search

The kit's `Command` component runs with `filterable(false)`. Filtering happens in `ItemFilter` (`src/features/palette/filter.rs`), which `Launcher::refilter()` calls on every query change.

- Matching is case-insensitive fuzzy matching.
- The description is searched only when the name does not match.
- Exact names, name prefixes and word prefixes get a score bonus, and description scores are multiplied by 0.6. Name matches therefore usually rank first, but a strong description match can outrank a weak name match.
- A query with spaces also matches with the spaces removed, or with hyphens in their place.
- Ties keep registry order.

## Keyboard

| Key | Behavior |
|-----|----------|
| Up, Down | Move the selection |
| Enter | Run the selected command and close. With no matching row, it only closes. |
| Escape | Close without running anything |

## Customizing the launcher

- **Size and position:** change `window_w`, `window_h`, and the `0.12` vertical offset in `open_launcher()`.
- **Search:** replace the scoring in `ItemFilter`. `Launcher::refilter()` calls it.
- **Rows:** `render_row()` in `src/features/command_palette.rs` draws the icon, title, subtitle, and shortcut hint. Rows for the first nine pages already show their navigation shortcut.
- **Action kinds:** add a variant to `LauncherActionKind`, then handle it in the `LauncherRoot` subscription in `LauncherRoot::new`.

## See also

- [Getting started](/docs/getting-started/) for project structure and setup
- [Architecture](/docs/architecture/) for GPUI patterns used throughout the app
- [Routing and navigation](/docs/routing/) for how navigation commands change the active page
- [Themes](/docs/themes/) for theme switching and custom themes
- [Command palette in Rust](/blog/command-palette-rust-tutorial/) for a tutorial walkthrough
