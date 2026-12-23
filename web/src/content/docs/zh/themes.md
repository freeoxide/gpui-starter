---
title: "GPUI 主题：JSON 格式、切换与热重载"
label: 主题
description: "在 gpui-starter 中为 GPUI 应用添加和切换主题：主题 JSON 格式、24 个文件中的 40 个内置变体、SwitchTheme 动作以及热重载。"
---

## 主题工作原理

要向 gpui-starter 添加主题，只需将 JSON 文件放入 `themes/` 目录。它会以 `name` 字段的值出现在应用菜单的 Theme 子菜单中。主题通过 `gpui-kit` 的 `ThemeRegistry` 加载。启动时，`src/app/init.rs` 会：

1. 注册嵌入到二进制文件中的主题。
2. 应用配置文件中保存的主题名称。
3. 仅在开发检出环境中，监听 `themes/` 目录并在文件变更时重新加载。

发布构建和 wasm 构建仅使用嵌入的主题集合，因此在这些构建中修改主题需要重新编译。

## 内置主题家族

`themes/` 目录包含 24 个 JSON 文件，共提供 40 个变体（部分文件定义了多个变体）。`gpui-kit` 另外提供 Default Light 和 Default Dark 两个主题。在用户选择其他主题前，默认启用 Default Light。

在代码中切换主题时，请使用精确的变体名称。Catppuccin 的四个变体带有 `Catppuccin` 前缀，例如 `Catppuccin Mocha`。

| 主题家族 | 变体 | 模式 |
|--------|----------|------|
| Adventure | Adventure, Adventure Time | 深色 |
| Alduin | Alduin | 深色 |
| Asciinema | Asciinema | 深色 |
| Ayu | Ayu Light, Ayu Dark | 双模式 |
| Catppuccin | Latte, Frappe, Macchiato, Mocha | 浅色 + 深色 |
| Crush | Crush Light, Crush Dark | 双模式 |
| Everforest | Everforest Light, Everforest Dark | 双模式 |
| Fahrenheit | Fahrenheit | 深色 |
| Flexoki | Flexoki Light, Flexoki Dark | 双模式 |
| Gruvbox | Gruvbox Light, Gruvbox Dark | 双模式 |
| Harper | Harper | 深色 |
| High Contrast | High Contrast Light, High Contrast Dark | 双模式 |
| Hybrid | Hybrid Light, Hybrid Dark | 双模式 |
| Jellybeans | Jellybeans | 深色 |
| Kibble | Kibble | 深色 |
| macOS Classic | macOS Classic Light, macOS Classic Dark | 双模式 |
| Matrix | Matrix | 深色 |
| Mellifluous | Mellifluous Light, Mellifluous Dark | 双模式 |
| Molokai | Molokai Light, Molokai Dark | 双模式 |
| Solarized | Solarized Light, Solarized Dark | 双模式 |
| Spaceduck | Spaceduck | 深色 |
| Tokyo Night | Tokyo Night, Tokyo Storm, Tokyo Moon | 深色 |
| Twilight | Twilight | 深色 |

可以从应用菜单（Theme 子菜单）选择主题，也可以分发下文介绍的 `SwitchTheme` 动作。

## 主题 JSON 结构

每个文件定义一个主题集合，`themes` 数组包含它的各个变体。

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

`colors` 块定义组件调色板：背景色、边框色、强调色和状态色。`highlight` 块定义语法高亮和编辑器颜色。`$schema` 字段为 VS Code 等支持 JSON Schema 的编辑器提供自动补全和校验。

完整示例可查看 `themes/tokyonight.json`，它定义了 Tokyo Night、Tokyo Storm 和 Tokyo Moon 三个变体。

## 添加自定义主题

1. 将现有文件复制到 `themes/`：

```bash
cp themes/tokyonight.json themes/my-theme.json
```

2. 修改 `name`、`author` 和 `url`。为每个变体设置新的 `name`，并调整其 `mode`、颜色和高亮令牌。
3. 保存文件。开发检出环境中应用会自动重新加载；发布构建中需要重新编译才能包含它。

所有文件中的变体名称必须唯一。注册表按名称查找主题，并忽略重名的后续主题。

## 热重载

热重载仅在开发检出环境中生效。只有当 `CARGO_MANIFEST_DIR` 下存在 `themes/` 目录时，监听器才会启动（因为监听器会创建缺失的目录）。以下是 `src/app/init.rs` 中的配置：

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

文件变化时，注册表会从 `themes/` 重新加载。若某文件包含无效 JSON，会跳过该文件并记录错误。若当前激活主题所在的文件发生变化，注册表会向运行中的应用应用新颜色。上方的观察者会恢复因重载而丢失的任何嵌入主题。

## 运行时切换主题

### 切换到指定名称的主题

使用 JSON 文件中的精确 `name` 分发 `SwitchTheme` 动作：

```rust
use crate::services::actions::SwitchTheme;
use gpui_kit::SharedString;

cx.dispatch_action(&SwitchTheme(SharedString::from("Tokyo Night")));
```

在窗口处理器中，请使用 `window.dispatch_action(Box::new(SwitchTheme("Tokyo Night".into())), cx)`。`src/features/pages/render_error.rs` 也采用这种方式，并注明了 `App::dispatch_action` 在 Windows 上会失败。

`src/app/init.rs` 中的处理器在注册表中查找该名称并应用它。未知名称不会产生任何效果：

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

### 浅色与深色模式

使用 `ThemeMode::Light` 或 `ThemeMode::Dark` 分发 `SwitchThemeMode`：

```rust
use crate::services::actions::SwitchThemeMode;
use gpui_kit::component::ThemeMode;

cx.dispatch_action(&SwitchThemeMode(ThemeMode::Dark));
```

模式变更通过 `src/services/theme.rs` 中的 `set_theme_mode` 处理，并记录在[撤销栈](/zh/docs/undo-redo/)中。`SwitchTheme` 不会被记录。Appearance 子菜单提供同样的两个选项，主题名称位于 Theme 子菜单中。两个菜单均在 `src/shell/menus.rs` 中构建。

## 主题持久化

每次更改主题或滚动条设置时，应用会将主题名称和滚动条模式写入配置目录下的 `state.json`。写入操作有 300 毫秒的防抖延迟。该文件还保存其他设置。主题字段保存主题的 `name`，例如 `"theme": "Tokyo Night"`。

启动时会从注册表中查找保存的名称并应用。若不存在该名称的主题，应用将保持默认主题。

## 编写主题感知的 UI 代码

请从 `cx.theme()` 读取颜色，而不是硬编码色值。`background`、`foreground` 和 `border` 等令牌名称都是主题结构体上的字段。读取这些字段的组件会在用户切换主题时自动更新。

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

## 相关主题

- [命令启动器](/zh/docs/command-launcher/)：浅色与深色模式命令。
- [主题系统教程](/blog/theme-system-gpui-tutorial/)：注册表如何加载、应用和重载主题。
