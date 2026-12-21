---
title: "Command launcher"
description: "The Cmd+K command palette with fuzzy search, action registry, and popup window management in gpui-starter"
---

The command launcher is a Spotlight-style search overlay activated with `Cmd+K` (macOS) or `Ctrl+K` (Linux/Windows). Pressing `/` also opens it. It provides filtered search across all registered commands and dispatches the selected action.

The launcher is implemented across two modules:

| Module | Responsibility |
|--------|---------------|
| `src/features/command_palette.rs` | Popup window, search input, filtered results list, keyboard navigation |
| `src/services/commands.rs` | Command registry, availability checks, action execution |

If you are setting up the project for the first time, the [getting started guide](/docs/getting-started/) covers the build and run steps. For a broader look at how the pieces fit together, see the [architecture overview](/docs/architecture/).

## How it works

The launcher opens as a `WindowKind::PopUp` window centered on the primary display. A `LauncherOpen` global tracks whether it is already open. The `Launcher` entity manages the search state and result list. When the user selects a command, the `LauncherRoot` parent handles the `LauncherEvent::Act` event, calls `commands::execute()`, and closes the popup window.

```
User presses Cmd+K
  -> ToggleSearch action
  -> open_launcher()
  -> PopUp window with LauncherRoot entity
  -> Launcher entity (search input + result list)
  -> User selects a command
  -> LauncherEvent::Act(LauncherActionKind::Execute(CommandId))
  -> commands::execute(command_id, cx)
  -> Window closes
```

`LauncherRoot` also listens for window deactivation events. When the user clicks outside the popup, macOS changes the blur treatment on the deactivated window, which causes a visible flash. To avoid this, `LauncherRoot` calls `remove_window()` directly on deactivation instead of waiting a frame.

## CommandId enum

Every command has a unique variant in the `CommandId` enum. This is the stable identifier used throughout the system for registry lookups, availability checks, and dispatch.

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CommandId {
    OpenHome,
    OpenForm,
    OpenSettings,
    OpenNotifications,
    OpenDiagnostics,
    OpenAbout,
    OpenSystemControls,
    ThemeLight,
    ThemeDark,
    StartDemoTask,
    CheckConnectivity,
    CopyDiagnostics,
    OpenLogsFolder,
    OpenConfigFolder,
    Undo,
    Redo,
    Restart,
    OpenMenubarCharts,
    StartTour,
    SignIn,
    SignOut,
    OpenDesktopWidgets,
}
```

Navigation commands like `OpenHome` and `OpenForm` emit `AppEventKind::Navigate(AppRoute)` through the app event bus. The routing system picks up the event and changes the active page. See [routing and navigation](/docs/routing/) for how that dispatch works end to end.

## CommandSpec struct

Each command is described by a `CommandSpec`, which provides the data shown in the launcher UI.

```rust
pub struct CommandSpec {
    pub id: CommandId,
    pub title_key: &'static str,
    pub subtitle_key: &'static str,
    pub icon: IconName,
}
```

| Field | Purpose |
|-------|---------|
| `id` | The `CommandId` variant used for dispatch |
| `title_key` | Locale key for the primary label shown in the launcher |
| `subtitle_key` | Locale key for the secondary description below the title |
| `icon` | Icon rendered next to the title |

## Command registry

The `pub const REGISTRY` table in `src/services/commands.rs` is the full list of commands available in the launcher. The order of entries determines the display order when the search query is empty; titles and subtitles are locale keys localized at render time.

```rust
pub const REGISTRY: &[CommandSpec] = &[
    command(CommandId::OpenHome, "command_home", "command_home_subtitle", IconName::Inbox),
    command(CommandId::OpenForm, "command_form", "command_form_subtitle", IconName::File),
    command(CommandId::OpenSettings, "command_settings", "command_settings_subtitle", IconName::Settings2),
    command(CommandId::ThemeLight, "command_light_mode", "command_light_mode_subtitle", IconName::Sun),
    command(CommandId::ThemeDark, "command_dark_mode", "command_dark_mode_subtitle", IconName::Moon),
    // ...
];

fn command(id: CommandId, title_key: &'static str, subtitle_key: &'static str, icon: IconName) -> CommandSpec {
    CommandSpec { id, title_key, subtitle_key, icon }
}
```

### Built-in commands

| CommandId | Title | Description |
|-----------|-------|-------------|
| `OpenHome` | Home | Navigate to the home page |
| `OpenForm` | Form | Navigate to the form page |
| `OpenSettings` | Settings | Navigate to settings |
| `OpenNotifications` | Notifications | Navigate to notifications |
| `OpenDiagnostics` | Diagnostics | Navigate to diagnostics |
| `OpenAbout` | About | Navigate to about page |
| `ThemeLight` | Light Mode | Switch to light theme |
| `ThemeDark` | Dark Mode | Switch to dark theme |
| `StartDemoTask` | Start Demo Task | Start a background task |
| `CheckConnectivity` | Check Connectivity | Run a network probe |
| `CopyDiagnostics` | Copy Diagnostics | Copy diagnostics to clipboard |
| `OpenLogsFolder` | Open Logs Folder | Open logs in file manager |
| `OpenConfigFolder` | Open Config Folder | Open config in file manager |
| `Undo` | Undo | Undo last reversible command |
| `Redo` | Redo | Redo last reversed command |
| `OpenSystemControls` | System Controls | Navigate to system controls |
| `Restart` | Restart | Restart the app |
| `OpenMenubarCharts` | Menubar Charts | Open the menubar charts popover |
| `StartTour` | Start Tour | Start the guided tour |
| `SignIn` | Sign In | Sign in |
| `SignOut` | Sign Out | Sign out |
| `OpenDesktopWidgets` | Desktop Widgets | Navigate to desktop widgets |

The `ThemeLight` and `ThemeDark` commands call `set_theme_mode`, which swaps the active theme at runtime. The [themes guide](/docs/themes/) covers how theme switching works and how to add custom themes.

## Command availability

Some commands depend on runtime conditions. The `availability()` function checks whether a command can run and returns a reason when it cannot.

```rust
pub fn availability(id: CommandId, cx: &App) -> CommandAvailability {
    match id {
        CommandId::OpenHome
        | CommandId::OpenSettings
        | CommandId::OpenAbout
        | CommandId::ThemeLight
        | CommandId::ThemeDark
        | CommandId::StartDemoTask
        | CommandId::CheckConnectivity => CommandAvailability {
            enabled: true,
            disabled_reason: None,
        },
        // Module-gated pages report their feature state with a localized reason:
        CommandId::OpenForm => feature_availability(cfg!(feature = "form"), "command_form"),
        CommandId::CopyDiagnostics => {
            let desktop = crate::desktop_actions::snapshot(cx);
            CommandAvailability {
                enabled: desktop.clipboard_available,
                disabled_reason: disabled_reason(
                    "command_reason_clipboard_unavailable",
                    !desktop.clipboard_available,
                ),
            }
        }
        CommandId::Undo => {
            let undo = crate::undo_stack::can_undo(cx);
            CommandAvailability {
                enabled: undo.is_some(),
                disabled_reason: disabled_reason("command_reason_no_undo", undo.is_none()),
            }
        }
        // ...
    }
}
```

| Condition | Commands affected |
|-----------|------------------|
| Clipboard unavailable | `CopyDiagnostics` |
| System opener unavailable | `OpenLogsFolder`, `OpenConfigFolder` |
| No undo history | `Undo` |
| No redo history | `Redo` |

The `desktop_actions::snapshot` call queries the OS for clipboard and file opener support. On platforms where these backends are missing (some Linux window managers, for example), the commands appear in the list but are grayed out with an explanation.

## Command execution

The `execute()` function dispatches a `CommandId` to its handler. Each arm handles errors through the error surface, which reports them to the user with actionable buttons.

```rust
pub fn execute(id: CommandId, cx: &mut App) {
    // Dispatch surfaces render disabled state, but execute is the one choke
    // point they all funnel through, so availability must hold here too.
    let availability = availability(id, cx);
    if !availability.enabled {
        tracing::warn!(target: "gpui_starter::commands", command = ?id, reason = ?availability.disabled_reason, "command ignored");
        return;
    }
    match id {
        CommandId::OpenHome => navigate(Page::Home, cx),
        CommandId::ThemeLight => crate::app::set_theme_mode(ThemeMode::Light, cx),
        CommandId::StartDemoTask => crate::tasks::start_demo_task(cx),
        CommandId::CopyDiagnostics => {
            if let Err(error) = crate::desktop_actions::copy_diagnostics(cx) {
                tracing::warn!(target: "gpui_starter::commands", %error, "copy diagnostics failed");
            }
        }
        // ...
    }
}
```

Navigation commands emit `AppEventKind::Navigate(AppRoute)` through the app event bus. Failures inside `desktop_actions` are already reported through its own result path (a second report would double every toast), so `execute` only logs them; disabled commands are ignored at the guard above.

## Registering a new command

Adding a command to the launcher requires changes in `src/services/commands.rs`. The launcher picks up new registry entries automatically. No changes to `command_palette.rs` are needed.

### Step 1: Add a CommandId variant

```rust
pub enum CommandId {
    // ... existing variants
    MyNewCommand,
}
```

The `Serialize, Deserialize` derive macros on the enum mean this variant can be persisted in the undo stack or config file. If you change variant names later, add a serde alias to maintain backward compatibility with saved data.

### Step 2: Add a CommandSpec to the registry

```rust
command(CommandId::MyNewCommand, "command_my_new", "command_my_new_subtitle", IconName::Star),
```

The position in the const `REGISTRY` slice determines the display order when no search query is active. Group related commands together so users can find them quickly. Add the `command_my_new` / `command_my_new_subtitle` keys to `locales/en.yml` and `locales/zh-CN.yml`.

### Step 3: Add an availability check

In `availability()`, match the variant in the default enabled arm only if it always works. Module-gated pages use `feature_availability(cfg!(feature = "..."), "<reason key>")`; runtime conditions use a dedicated arm with `disabled_reason("<key>", !condition)`. The disabled reason is a locale key, localized via `crate::i18n::localize`.

### Step 4: Add an execution arm

```rust
CommandId::MyNewCommand => {
    // your logic here
}
```

Report failures through the owning service's own result path (for example `desktop_actions` already reports copy/open failures, so `execute` only logs them — a second report would double every toast). The availability guard at the top of `execute()` returns early for disabled commands; handlers can assume the command is enabled.

## Popup window configuration

The launcher opens as a `WindowKind::PopUp` window. The window bounds and appearance are set in `open_launcher()`:

```rust
let window_w = px(620.);
let window_h = px(460.);

let options = WindowOptions {
    window_bounds: Some(WindowBounds::Windowed(bounds)),
    titlebar: None,
    focus: true,
    show: true,
    kind: WindowKind::PopUp,
    is_movable: true,
    is_resizable: false,
    window_background: WindowBackgroundAppearance::Blurred,
    window_min_size: Some(gpui::Size {
        width: window_w,
        height: window_h,
    }),
    ..Default::default()
};
```

| Property | Value | Notes |
|----------|-------|-------|
| Size | 620 x 460 px | Fixed, non-resizable |
| Position | Centered on primary display, offset 12% from top | Falls back to fixed coordinates if no display is detected |
| Background | Blurred | Uses `WindowBackgroundAppearance::Blurred` for a translucent backdrop |
| Title bar | None | Frameless popup |
| Movable | Yes | User can drag the window |

On macOS, `LauncherRoot::new` also installs a `LiquidGlass` effect, which creates an `NSGlassEffectView` directly in the native view hierarchy. This gives the popup window a system-native translucency effect without patching GPUI source.

## Search and filtering

The launcher is the kit `Command` component with `filterable(false)`; local filtering stays in `crate::features::palette`, whose fuzzy scorer ranks name hits above description hits:

```rust
fn refilter(&mut self, query: &str, cx: &mut Context<Self>) {
    self.matches = self.filter.filter_indices(&self.items, query);
    cx.notify();
}
```

When the query is empty, all commands are shown in registry order. Otherwise items are fuzzy-scored (name hits rank above description hits, ties keep registry order), so "ldm" matches "Light Mode".

## Keyboard navigation

The kit `Command` component handles keyboard navigation natively:

| Key | Behavior |
|-----|----------|
| Up | Move selection up, wrapping to the last item |
| Down | Move selection down, wrapping to the first item |
| Escape | Close the launcher without executing (`on_cancel` emits `LauncherEvent::Dismiss`) |

Enter is handled by the component's `on_confirm` callback, which dispatches the selected command and closes the window; Escape goes through `on_cancel` (emit `LauncherEvent::Dismiss`). The mouse also works: hovering an item updates the selection, and clicking dispatches it immediately.


## Customizing launcher behavior

To change how the launcher appears or behaves, modify these areas.

**Window size and position:** edit the `window_w`, `window_h`, and the `0.12` vertical offset in `open_launcher()`.

**Search behavior:** swap the scorer in `crate::features::palette` (the launcher's `refilter()` delegates to it). You could also add category grouping or recently-used sorting.

**Item rendering:** modify the `Render` implementation for `Launcher` to change how results display. The current layout renders an icon in a rounded square next to the title and subtitle. You could add keyboard shortcut hints, section dividers, or badge indicators.

**Action kinds:** extend `LauncherActionKind` to support action types beyond `Execute`, then handle them in `LauncherRoot`'s subscription callback. For example, you could add a `Preview` variant that shows a tooltip without closing the popup.

## See also

- [Getting started](/docs/getting-started/) for project structure and setup
- [Architecture](/docs/architecture/) for GPUI patterns used throughout the app
- [Routing and navigation](/docs/routing/) for how navigation commands change the active page
- [Themes](/docs/themes/) for theme switching commands and custom theme setup
- [Building a command launcher in GPUI](/blog/building-command-launcher-gpui/) for a tutorial walkthrough
