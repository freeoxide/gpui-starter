---
title: "Build a command palette in Rust with GPUI"
description: "Build a Cmd+K / Ctrl+K command palette in Rust with GPUI: a command registry, fuzzy search, a popup window, shortcuts and disabled commands."
date: 2026-06-05
updated: 2026-12-22
tags: [GPUI, launcher, tutorial]
draft: false
---

A command palette needs four parts: a list of commands, a filter, a window to show them in, and a shortcut to open it. This tutorial builds each one with GPUI and `gpui-kit`, using trimmed code from [gpui-starter](https://github.com/freeoxide/gpui-starter). There, `Cmd+K` on macOS or `Ctrl+K` on Linux and Windows opens the palette.

| File | Contents |
|---|---|
| `src/services/commands.rs` | Command registry, availability and execution |
| `src/features/palette/filter.rs` | Fuzzy filter |
| `src/features/command_palette.rs` | Popup window and list |
| `src/app/init.rs`, `src/services/keys.rs` | Shortcuts |

To add a command to the existing palette, use the [command launcher reference](/docs/command-launcher/) instead.

## Define the commands

Give each command an enum variant, and keep its display data in a constant list:

```rust
pub struct CommandSpec {
    pub id: CommandId,
    pub title_key: &'static str,
    pub subtitle_key: &'static str,
    pub icon: IconName,
}

pub const REGISTRY: &[CommandSpec] = &[
    command(
        CommandId::OpenHome,
        "command_home",
        "command_home_subtitle",
        IconName::Inbox,
    ),
    command(
        CommandId::ThemeDark,
        "command_dark_mode",
        "command_dark_mode_subtitle",
        IconName::Moon,
    ),
    // ...
];
```

The registry stores locale keys, so titles follow the current language. `execute` maps each ID to behavior:

```rust
pub fn execute(id: CommandId, cx: &mut App) {
    if !availability(id, cx).enabled {
        return;
    }
    match id {
        CommandId::OpenHome => navigate(Page::Home, cx),
        CommandId::ThemeDark => crate::services::theme::set_theme_mode(ThemeMode::Dark, cx),
        CommandId::Undo => {
            let _ = crate::undo_stack::undo(cx);
        }
        // ...
    }
}
```

App menus call the same function, so a command has one implementation.

## Disable commands with a reason

`availability` returns whether a command can run now, and why not:

```rust
CommandId::Undo => {
    let undo = crate::undo_stack::can_undo(cx);
    CommandAvailability {
        enabled: undo.is_some(),
        disabled_reason: disabled_reason("command_reason_no_undo", undo.is_none()),
    }
}
```

The palette keeps disabled commands in the list and adds the reason to the subtitle. Users can then find the command and see why it is off.

## Filter with fuzzy matching

`ItemFilter` uses `SkimMatcherV2` from the `fuzzy-matcher` crate:

```rust
SkimMatcherV2::default().ignore_case()
```

`ignore_case()` matters because the matcher uses smart case by default, so a query with a capital letter would miss lowercase names.

Raw fuzzy scores can put surprising results first. The starter adjusts them:

| Match | Adjustment |
|---|---|
| Name equals the query | +1000 |
| Name starts with the query | +500 |
| A word in the name starts with the query | +250 |
| Matched characters are adjacent | Up to +100 |
| Match is in the description only | Score multiplied by 0.6 |

Equal scores keep registry order. The filter returns indices into the item list, so filtering does not copy items.

## Render the list

`gpui-kit` has a `Command` component with the search input, list, selection and keyboard handling. Turn off its built-in filter and supply your own results:

```rust
Command::new(&self.state)
    .items(rows)
    .placeholder(crate::i18n::localize("palette_placeholder"))
    .filterable(false)
    .on_query({
        let entity = entity.clone();
        move |query, _window, cx| {
            entity.update(cx, |launcher, cx| launcher.refilter(query, cx));
        }
    })
    .on_confirm({
        let entity = entity.clone();
        move |path, _window, cx| {
            entity.update(cx, |launcher, cx| launcher.confirm(path, cx));
        }
    })
    .on_cancel(move |_window, cx| {
        entity.update(cx, |_, cx| cx.emit(LauncherEvent::Dismiss));
    })
```

`self.state` is an `Entity<CommandState>`, created with `cx.new(|cx| CommandState::new(window, cx))`. `refilter` stores the new indices and calls `cx.notify()`.

## Open it in a popup window

`WindowKind::PopUp` creates a window above the others:

```rust
let options = WindowOptions {
    window_bounds: Some(WindowBounds::Windowed(bounds)),
    titlebar: None,
    focus: true,
    show: true,
    kind: WindowKind::PopUp,
    is_movable: true,
    is_resizable: false,
    window_background: WindowBackgroundAppearance::Blurred,
    ..Default::default()
};
```

The starter uses 620 by 460 pixels, centered horizontally and 12% down the primary display. A separate window can open while the main window is hidden, which an overlay inside the main window cannot do. If you do not need that, an in-window dialog is simpler.

`cx.open_window` is asynchronous, so a second key press can arrive before the window exists. `open_launcher` sets a `LauncherOpen` global first. Pressing the shortcut again while the palette is open closes it.

## Close it when it loses focus

```rust
cx.observe_window_activation(window, |_, window, cx| {
    if !window.is_window_active() {
        forget_launcher(cx);
        window.remove_window();
    }
})
.detach();
```

`forget_launcher` resets the globals. Close the window right away here, because macOS changes the blur of an inactive window and a delayed close flashes.

## Bind the shortcuts

```rust
// src/services/keys.rs
pub const TOGGLE_SEARCH: &str = "secondary-k";

// src/app/init.rs
cx.bind_keys([
    crate::services::keys::binding(
        crate::services::keys::TOGGLE_SEARCH,
        ToggleSearch,
        None,
        cx,
    ),
    KeyBinding::new("/", ToggleSearch, Some("!Input")),
]);
```

`secondary` means Cmd on macOS and Ctrl elsewhere. The `!Input` context stops `/` from opening the palette while the user types in a text field.

These bindings work only while the app has focus. On macOS and Windows, the starter also registers the system-wide shortcut `Alt+Space` with the `global-hotkey` crate. It has no global shortcut on Linux.

## Navigate the main window

The palette has no reference to the main view, so a navigation command emits an event:

```rust
fn navigate(page: Page, cx: &mut App) {
    events::emit(AppEventKind::Navigate(AppRoute::page(page)), cx);
}
```

`AppRoot` observes the event queue and calls `set_route`, the method that sidebar clicks use. Theme commands need no event, because the theme is a global that every window reads. The [sidebar navigation tutorial](/blog/sidebar-navigation-gpui/) covers the receiving side.
