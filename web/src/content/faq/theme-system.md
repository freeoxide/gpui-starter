---
question: "How do I change themes and dark mode in gpui-starter?"
description: "Pick a theme from the app menu's Theme submenu, or toggle dark mode in Settings. To change colors, edit a JSON file in themes/. The choice is saved."
category: "Features"
order: 5
---

Pick a theme from the Theme submenu of the app menu, or toggle dark mode in Settings. Themes are JSON files in `themes/`. Edit one to change its colors. The choice is saved and restored on the next launch. The full reference is in the [themes documentation](/docs/themes/).

## Built-in themes

`themes/` holds 24 files that define 40 variants. The [themes documentation](/docs/themes/) lists every variant.

## Switching at runtime

- **Theme:** choose a variant from the Theme submenu of the app menu.
- **Light or dark:** use the Dark mode switch in Settings, the Appearance submenu of the app menu, or Light Mode and Dark Mode in the command launcher (Cmd+K on macOS, Ctrl+K on Linux and Windows). Each mode uses the last theme you picked for it in this session.
- **Code:** dispatch `SwitchTheme` with the exact variant name, or `SwitchThemeMode` with `ThemeMode::Light` or `ThemeMode::Dark`. Samples are in the [themes documentation](/docs/themes/#runtime-theme-switching).

## Saved choice

The theme name is written to `state.json` in the config directory after each change. Writes are debounced by 300 ms. At startup the app applies the saved theme if a variant with that name exists. Otherwise it keeps the default theme.

## Adding or editing a theme

1. Copy `themes/tokyonight.json` to a new file in `themes/`, or edit an existing file.
2. Set the family `name`, `author` and `url`, and give each variant a unique `name`. The registry looks themes up by name, so names must not repeat across files.
3. Save. In a dev checkout the app reloads the file and applies the active theme again. Shipped builds embed the themes, so rebuild to include a new file.

Each variant has a `mode`, a `colors` block for the interface palette, and a `highlight` block for syntax colors.

## Hot reload

The watcher starts only in a dev checkout, when `themes/` exists next to `Cargo.toml`. Shipped and wasm builds use only the embedded set.

## Theme-aware component code

Read colors from `cx.theme()` instead of hardcoding hex values. Import the trait from `gpui_kit::component`:

```rust
use gpui_kit::component::ActiveTheme;
use gpui_kit::{prelude::*, *};

fn render_my_panel(cx: &mut Context<MyView>) -> impl IntoElement {
    div()
        .bg(cx.theme().background)
        .text_color(cx.theme().foreground)
        .border_color(cx.theme().border)
        .child("Follows the active theme")
}
```

Components that read these fields update when the user switches themes.

## Further reading

- [Themes documentation](/docs/themes/): the JSON reference and switching code.
- [Architecture overview](/docs/architecture/): where theme setup runs at startup.
- [Theme system tutorial](/blog/theme-system-gpui-tutorial/): how the registry loads, applies and reloads themes.
