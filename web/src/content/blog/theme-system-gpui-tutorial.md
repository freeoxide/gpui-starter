---
title: "GPUI themes: JSON files, custom colors and hot reload"
description: "Create a GPUI theme in JSON, load it through gpui-kit's ThemeRegistry, reload it on save, switch themes at runtime, and save the user's choice."
date: 2026-06-05
updated: 2026-12-22
tags: [GPUI, themes, tutorial]
draft: false
---

GPUI does not include a theme system. `gpui-kit`, the component library used by [gpui-starter](https://github.com/freeoxide/gpui-starter), adds one: themes are JSON files, `ThemeRegistry` loads them, and the global `Theme` holds the active colors. This tutorial creates a theme, then explains loading, hot reload, switching and saving. It covers `gpui-kit` 1.0.0.

## Create a theme

In a gpui-starter checkout, save this as `themes/my-theme.json`:

```json
{
  "$schema": "https://github.com/longbridge/gpui-kit/raw/refs/heads/main/.theme-schema.json",
  "name": "My Theme",
  "themes": [
    {
      "name": "My Dark",
      "mode": "dark",
      "colors": {
        "background": "#0d1117",
        "foreground": "#e6edf3",
        "primary.background": "#58a6ff",
        "primary.foreground": "#0d1117",
        "border": "#30363d",
        "muted.background": "#161b22",
        "muted.foreground": "#8b949e",
        "base.red": "#f85149",
        "base.green": "#3fb950",
        "base.yellow": "#d29922"
      }
    }
  ]
}
```

Run the app with `cargo run` and choose **My Dark** from the Theme submenu of the app menu. Edit the file while the app runs, and the window updates when you save.

One file can hold several variants. gpui-starter ships 24 files with 40 variants, listed in the [themes documentation](/docs/themes/). Every variant name must be unique across files, because the registry uses it as the key and ignores duplicates.

## Which colors to set

You can leave colors out. A missing color takes a value derived from others in your theme, or the default for its mode:

| Missing token | Fallback |
|---|---|
| `muted.foreground` | `muted.background` blended with `foreground` |
| `primary.hover.background` | `primary.background` at 90% over `background` |
| `success.background` | `base.green` |
| `primary.background` | The default theme for the same `mode` |

Start with `background`, `foreground`, `border`, the `primary` and `muted` pairs and the `base.*` colors. Then look at real pages and override what looks wrong. Unknown keys are ignored without an error, so use the `$schema` line to let your editor catch typos.

Check text contrast with a tool such as the [WebAIM contrast checker](https://webaim.org/resources/contrastchecker/). WCAG AA asks for 4.5:1 for normal text.

## Use theme colors in a view

Import `ActiveTheme` and read colors from `cx.theme()`:

```rust
use gpui_kit::component::ActiveTheme as _;
use gpui_kit::{prelude::*, *};

struct Card;

impl Render for Card {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .p_4()
            .border_1()
            .border_color(cx.theme().border)
            .rounded(cx.theme().radius)
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child("Themed card")
    }
}
```

Do not copy these colors into your own state. A theme change refreshes every window, and `render` reads the new values.

## Load themes at startup

gpui-starter embeds `themes/*.json` in the binary. `src/services/theme.rs` registers them:

```rust
pub fn register_embedded_themes(cx: &mut App) {
    let registry = gpui_kit::component::ThemeRegistry::global_mut(cx);
    for (name, json) in crate::platform::assets::embedded_themes() {
        if let Err(err) = registry.load_themes_from_str(&json) {
            tracing::warn!("invalid embedded theme {name}: {err}");
        }
    }
}
```

`gpui_kit::init(cx)` must run first, because it creates the registry. `src/app/init.rs` then applies the saved theme before the first window opens.

## Reload themes on save

`src/app/init.rs` watches the theme directory:

```rust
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
```

`CARGO_MANIFEST_DIR` is the source path at compile time. Hot reload therefore works in a development checkout. On a user's machine that path does not exist, and only embedded themes are available. To support user themes in a shipped app, pass `watch_dir` a directory in the user's config folder.

After a file event:

1. The registry re-reads every `.json` file in the directory. Subdirectories are not watched.
2. It logs and skips files that do not parse. They are listed by `failed_files()`.
3. The kit's own observer re-applies the active theme and refreshes all windows.
4. `ensure_embedded_themes` restores embedded themes that the reload removed.

Step 4 has a trap. Calling `ThemeRegistry::global_mut` notifies observers even if nothing changes. An observer that always calls it triggers itself forever, so `ensure_embedded_themes` first checks for missing themes with the read-only `global`.

## Switch themes at runtime

Look the theme up by name and apply it:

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

`Theme::update` also refreshes every window, so no extra call is needed. Prefer it to `Theme::global_mut`, which leaves derived tokens out of date.

To change only between light and dark, use `Theme::change(mode, None, cx)`. The command palette's **Light Mode** and **Dark Mode** commands do this through `set_theme_mode`, which also records the change for [undo](/docs/undo-redo/). Choosing a named theme is not recorded.

## Save the choice

One observer saves any theme change, whatever caused it:

```rust
cx.observe_global::<gpui_kit::component::Theme>(move |cx| {
    let theme_name = cx.theme().theme_name().to_string();
    let scrollbar_show = cx.theme().scrollbar_mode;
    crate::app_state::update_config(cx, |config| {
        config.theme = theme_name;
        config.scrollbar_show = Some(scrollbar_show);
    });
})
.detach();
```

`update_config` waits 300 ms before writing, so a burst of changes produces one save. For the settings file itself, see [configuration patterns](/blog/rust-desktop-configuration-patterns/).
