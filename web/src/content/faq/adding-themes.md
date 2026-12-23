---
question: "How do I add or create a custom theme in gpui-starter?"
description: "Add a JSON file to the themes/ directory. A checkout run with cargo loads it without a restart. Shipped builds embed themes, so rebuild to include it."
category: "Features"
order: 6
---

Add a `.json` file to `themes/`. Each theme in it appears in the app menu's Theme submenu under its `name`. No Rust code changes.

Dev checkouts watch `themes/` and load new or edited files while the app runs. Shipped and wasm builds embed the theme set at compile time, so rebuild after adding a file.

## Start from an existing theme

```bash
cp themes/tokyonight.json themes/my-theme.json
```

Change `name`, `author` and `colors` in the copy. `tokyonight.json` holds three dark variants (Tokyo Night, Tokyo Storm, Tokyo Moon), so it shows how a file with several variants is laid out.

## Theme file structure

The `colors` block sets component colors. The `highlight` block sets syntax and editor colors. The `themes` array can hold several variants, such as a light and a dark one. Each variant gets its own entry in the Theme menu.

```json
{
  "name": "My Theme Family",
  "author": "Your Name",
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
        "sidebar.background": "#292e42",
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

The `$schema` line enables autocomplete in editors that support JSON schemas. Variant names must be unique across all files, because the registry looks themes up by name.

## Color tokens

| Token | What it affects |
|-------|----------------|
| `background` | Base layer behind all content |
| `foreground` | Default text color |
| `primary.background` | Accent color for buttons, links, active items, focus rings |
| `primary.foreground` | Text on top of the primary accent color |
| `border` | Lines between sections, input borders, header underlines |
| `sidebar.background` | Sidebar background |
| `title_bar.background` | Custom titlebar fill |
| `muted.foreground` | Secondary text, timestamps, placeholders |
| `base.red/green/yellow/blue/cyan` | Status and semantic colors |

Start with `background` and `foreground`, and aim for a contrast ratio of at least 7:1. Then set `primary.background` as the accent. The [WebAIM contrast checker](https://webaim.org/resources/contrastchecker/) checks ratios.

## Switching themes

Pick a variant from the app menu's Theme submenu. The command palette has only Light Mode and Dark Mode commands, which switch to the last theme you used in that mode.

To switch in code, dispatch `SwitchTheme` with the variant's `name`:

```rust
use crate::services::actions::SwitchTheme;
use gpui_kit::SharedString;

window.dispatch_action(Box::new(SwitchTheme(SharedString::from("My Theme Dark"))), cx);
```

## Hot reload in dev checkouts

Saving a file reloads every theme in `themes/` and applies the active theme again, so edits to the theme you are using show at once. A file with invalid JSON is skipped and logged as an error.

## Read colors from the theme

Components should read colors from `cx.theme()` instead of hardcoding hex values. The `ActiveTheme` trait comes from `gpui_kit::component`.

```rust
use gpui_kit::component::ActiveTheme;
use gpui_kit::{prelude::*, *};

fn render_my_panel(cx: &mut Context<MyView>) -> impl IntoElement {
    let bg = cx.theme().background;
    let fg = cx.theme().foreground;

    div().bg(bg).text_color(fg).p_4().child("Theme-aware content")
}
```

## Related

- [Themes](/docs/themes/): the full token reference, persistence and the runtime switching API.
- [Command launcher](/docs/command-launcher/): the palette that holds the Light Mode and Dark Mode commands.
