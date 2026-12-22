---
title: "GPUI themes: JSON format, switching and hot reload"
label: Themes
description: "Add and switch themes in a GPUI app with gpui-starter: the theme JSON format, 40 built-in variants in 24 files, SwitchTheme actions, and hot reload."
---

## How themes work

To add a theme to gpui-starter, put a JSON file in `themes/`. It appears in the app menu's Theme submenu under its `name`. Themes load through `ThemeRegistry` from `gpui-kit`. At startup, `src/app/init.rs`:

1. Registers the themes embedded in the binary.
2. Applies the theme whose name is saved in the config file.
3. In dev checkouts only, watches `themes/` and reloads files when they change.

Shipped and wasm builds use only the embedded set, so theme edits need a rebuild there.

## Built-in theme families

The `themes/` directory ships 24 JSON files. They hold 40 variants, because some files define more than one. `gpui-kit` adds two more, Default Light and Default Dark. Default Light is active until the user picks another theme.

To switch theme from code, use the exact variant name. The four Catppuccin variants have the prefix `Catppuccin`, as in `Catppuccin Mocha`.

| Family | Variants | Mode |
|--------|----------|------|
| Adventure | Adventure, Adventure Time | Dark |
| Alduin | Alduin | Dark |
| Asciinema | Asciinema | Dark |
| Ayu | Ayu Light, Ayu Dark | Both |
| Catppuccin | Latte, Frappe, Macchiato, Mocha | Light + Dark |
| Crush | Crush Light, Crush Dark | Both |
| Everforest | Everforest Light, Everforest Dark | Both |
| Fahrenheit | Fahrenheit | Dark |
| Flexoki | Flexoki Light, Flexoki Dark | Both |
| Gruvbox | Gruvbox Light, Gruvbox Dark | Both |
| Harper | Harper | Dark |
| High Contrast | High Contrast Light, High Contrast Dark | Both |
| Hybrid | Hybrid Light, Hybrid Dark | Both |
| Jellybeans | Jellybeans | Dark |
| Kibble | Kibble | Dark |
| macOS Classic | macOS Classic Light, macOS Classic Dark | Both |
| Matrix | Matrix | Dark |
| Mellifluous | Mellifluous Light, Mellifluous Dark | Both |
| Molokai | Molokai Light, Molokai Dark | Both |
| Solarized | Solarized Light, Solarized Dark | Both |
| Spaceduck | Spaceduck | Dark |
| Tokyo Night | Tokyo Night, Tokyo Storm, Tokyo Moon | Dark |
| Twilight | Twilight | Dark |

Pick a theme from the app menu (Theme submenu), or dispatch the `SwitchTheme` action described below.

## Theme JSON structure

Each file defines a theme set. The `themes` array holds its variants.

```json
{
  "name": "My Theme Family",
  "author": "Your Name",
  "url": "https://github.com/you/my-theme",
  "$schema": "https://github.com/longbridge/gpui-kit/raw/refs/heads/main/.theme-schema.json",
  "themes": [
    {
      "name": "My Theme Dark",
      "mode": "dark",
      "colors": {
        "background": "#1a1b26",
        "foreground": "#c0caf5",
        "primary.background": "#7aa2f7",
        "primary.foreground": "#1a1b26",
        "border": "#292e42",
        "popover.background": "#292e42",
        "title_bar.background": "#161720",
        "title_bar.border": "#292e42",
        "muted.foreground": "#565f89",
        "base.red": "#f7768e",
        "base.green": "#9ece6a",
        "base.yellow": "#e0af68",
        "base.blue": "#7aa2f7",
        "base.cyan": "#7dcfff"
      },
      "highlight": {
        "editor.foreground": "#c0caf5",
        "editor.background": "#1a1b26",
        "syntax": {
          "keyword": { "color": "#f7768e" },
          "string": { "color": "#9ece6a" },
          "function": { "color": "#7aa2f7" },
          "comment": { "color": "#565f89", "font_style": "italic" }
        }
      }
    }
  ]
}
```

The `colors` block sets the component palette: backgrounds, borders, accents, and status colors. The `highlight` block sets syntax highlighting and editor colors. The `$schema` line gives autocomplete and validation in editors that read JSON schemas, such as VS Code.

For a complete example, read `themes/tokyonight.json`. It defines three variants: Tokyo Night, Tokyo Storm, and Tokyo Moon.

## Adding a custom theme

1. Copy an existing file into `themes/`:

```bash
cp themes/tokyonight.json themes/my-theme.json
```

2. Change `name`, `author`, and `url`. Give each variant a new `name`, and set its `mode`, colors and highlight tokens.
3. Save the file. In a dev checkout the app reloads it. In a shipped build, rebuild to include it.

Variant names must be unique across all files. The registry looks themes up by name and ignores a second theme with the same name.

## Hot reload

Hot reload works only in dev checkouts. The watcher starts only when `themes/` exists under `CARGO_MANIFEST_DIR`, because the watcher creates missing directories. This is the setup in `src/app/init.rs`:

```rust
#[cfg(not(target_family = "wasm"))]
{
    let themes_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("themes");
    if themes_dir.exists() {
        let _ = gpui_kit::component::ThemeRegistry::watch_dir(
            themes_dir,
            cx,
            crate::services::theme::register_embedded_themes,
        );

        cx.observe_global::<gpui_kit::component::ThemeRegistry>(|cx| {
            crate::services::theme::ensure_embedded_themes(cx);
        })
        .detach();
    }
}
```

When a file changes, the registry reloads from `themes/`. It skips a file with invalid JSON and logs an error. If the active theme's file changed, the registry applies the new colors to the running app. The observer above restores any embedded theme that the reload dropped.

## Runtime theme switching

### Switch to a named theme

Dispatch `SwitchTheme` with the exact `name` from the JSON file:

```rust
use crate::services::actions::SwitchTheme;
use gpui_kit::SharedString;

cx.dispatch_action(&SwitchTheme(SharedString::from("Tokyo Night")));
```

Inside a window handler, use `window.dispatch_action(Box::new(SwitchTheme("Tokyo Night".into())), cx)`. `src/features/pages/render_error.rs` does the same and notes that `App::dispatch_action` fails on Windows.

The handler in `src/app/init.rs` looks the name up in the registry and applies it. An unknown name does nothing:

```rust
cx.on_action(|switch: &SwitchTheme, cx| {
    if let Some(config) = gpui_kit::component::ThemeRegistry::global(cx)
        .themes()
        .get(&switch.0)
        .cloned()
    {
        gpui_kit::component::Theme::update(cx, |theme| theme.apply_config(&config));
    }
});
```

### Light and dark mode

Dispatch `SwitchThemeMode` with `ThemeMode::Light` or `ThemeMode::Dark`:

```rust
use crate::services::actions::SwitchThemeMode;
use gpui_kit::component::ThemeMode;

cx.dispatch_action(&SwitchThemeMode(ThemeMode::Dark));
```

Mode changes go through `set_theme_mode` in `src/services/theme.rs`, which records them in the [undo stack](/docs/undo-redo/). `SwitchTheme` is not recorded. The Appearance submenu offers the same two choices. Theme names are in the Theme submenu. Both menus are built in `src/shell/menus.rs`.

## Theme persistence

On every theme or scrollbar change, the app writes the theme name and scrollbar mode to `state.json` in the config directory. Writes are debounced by 300 ms. The file holds other settings too. The theme entry stores the theme's `name`, for example `"theme": "Tokyo Night"`.

At startup the saved name is looked up in the registry and applied. If no theme has that name, the app keeps its default theme.

## Theme-aware UI code

Read colors from `cx.theme()` instead of hardcoding them. Token names such as `background`, `foreground`, and `border` are fields on the theme. Components that read them update when the user switches themes.

```rust
use gpui_kit::component::ActiveTheme;

fn render_my_panel(cx: &mut Context<MyView>) -> impl IntoElement {
    div()
        .bg(cx.theme().background)
        .text_color(cx.theme().foreground)
        .border_1()
        .border_color(cx.theme().border)
        .p_4()
        .child("Theme-aware content")
}
```

## Related topics

- [Command launcher](/docs/command-launcher/): the light and dark mode commands.
- [Theme system tutorial](/blog/theme-system-gpui-tutorial/): how the registry loads, applies and reloads themes.
