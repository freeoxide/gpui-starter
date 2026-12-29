---
title: "gpui-starter 入门：安装与运行"
label: 入门指南
description: "安装固定的 Rust nightly 工具链，克隆 gpui-starter，并在 macOS、Linux 或 Windows 上运行 GPUI 桌面应用。涵盖特性标志和项目布局。"
---

要运行 gpui-starter，请安装固定的 Rust nightly 工具链以及平台所需的系统包，克隆仓库，然后运行 `cargo run`。最新发布版本 v0.2.0 仅提供 macOS Apple Silicon DMG，其他平台需要从源码构建。

## 先决条件

- **Rust**：使用 `nightly-2026-10-31`，通过 `rustup toolchain install nightly-2026-10-31` 安装。CI 和 justfile 固定了该版本，因为从 2026-11-01 起的 nightly 构建 GPUI 会报 E0391 错误。Edition 2024。
- **macOS** 是主要目标平台。**Linux**（X11 和 Wayland）与 **Windows** 在 CI 中构建和测试。
- **Linux 系统包**：在 Debian 或 Ubuntu 上，从检出目录运行 `scripts/install-linux-deps.sh`。CI 在 Ubuntu 24.04 上使用该脚本。在 Fedora 和 Arch 上，脚本会退出并打印对应的 `dnf` 或 `pacman` 命令。Nix 环境配置见 [CONTRIBUTING.md](https://github.com/freeoxide/gpui-starter/blob/master/CONTRIBUTING.md#linux)。
- **Windows**：安装包含 C++ 工作负载的 Visual Studio Build Tools。如需在 Git Bash 中构建，请参阅 [CONTRIBUTING.md](https://github.com/freeoxide/gpui-starter/blob/master/CONTRIBUTING.md#windows) 的 Windows 部分。

## 快速开始

```bash
git clone https://github.com/freeoxide/gpui-starter.git gpui-app
cd gpui-app
rustup override set nightly-2026-10-31
cargo run
```

仓库没有 `rust-toolchain.toml`，因此使用 `rustup override` 为该目录指定固定的 nightly 版本。

默认构建包含九个页面。`cargo run --no-default-features` 构建四页最小应用，`cargo run --all-features` 构建 25 页展示应用。

如需自选模块，请使用[项目生成器](/zh/docs/cli/)创建项目，而不是直接克隆仓库：

```bash
cargo install gpui-starter --locked
gpui-starter new my-app --preset minimal
```

`cargo install` 会从源码构建生成器。[项目生成器页面](/zh/docs/cli/#install-the-generator)列出了无需 Rust 即可安装的预编译二进制文件。无论哪种方式，生成的项目构建时都需要[先决条件](#prerequisites)中的 Rust 工具链。

`--preset` 可取 `minimal`（4 页）、`standard`（默认，9 页）或 `full`（25 页）。`--features music,canvas` 用于添加模块。命令在写入文件前会请求确认；在非交互终端中请传入 `--yes`。

默认应用的侧边栏包含九个页面：**Home**、**Form**、**Settings**、**Notifications**、**Diagnostics**、**Query Playground**、**Error Playground**、**About** 和 **Sign In**。按 `Cmd+K`（Linux 和 Windows 为 `Ctrl+K`）打开命令面板。主题位于应用菜单的 Theme 子菜单中。

## 项目结构

`src/` 下的每个目录都是一个分层，每一层只能从下层导入。`src/CONTEXT.md` 列出了顺序，`tests/architecture.rs` 负责检查。主要文件如下：

```text
gpui-app/
├── Cargo.toml              # Workspace root and app crate
├── build.rs                # Windows icon resource (winresource)
├── src/
│   ├── main.rs             # Entry point
│   ├── lib.rs              # Re-exports
│   ├── app/                # Startup, windows, restart
│   ├── foundation/         # Error types, ids, URL scheme, locale codes
│   ├── runtime/            # Capabilities and event queue
│   ├── shell/              # UI chrome
│   │   ├── root/           # AppRoot layout: title bar + sidebar + content
│   │   ├── page.rs         # Page enum with titles and icons
│   │   ├── menus.rs        # App menu + title-bar menus
│   │   ├── tray/           # Tray icon (macOS, Windows)
│   │   ├── route.rs        # Page routing
│   │   └── account_menu.rs # Title-bar account menu
│   ├── features/           # Pages and feature modules
│   │   ├── command_palette.rs  # Command palette (Cmd+K or Ctrl+K)
│   │   └── pages/
│   │       ├── home.rs         # Welcome page
│   │       ├── form_page.rs    # Registration form with validation
│   │       ├── settings/       # Notifications, session and developer sections
│   │       ├── about.rs        # About page
│   │       ├── diagnostics/    # Runtime diagnostics
│   │       └── notifications.rs # Notification center
│   ├── services/           # Business logic
│   │   ├── i18n.rs         # Localization helpers (rust-i18n)
│   │   ├── notifications/  # Notification backend + inbox
│   │   ├── crash_report.rs # Panic report generation
│   │   ├── telemetry/      # Telemetry with consent gate
│   │   ├── undo_stack.rs   # Generic undo/redo
│   │   └── updater/        # Update check and staged swap
│   ├── platform/           # OS abstraction
│   │   ├── filesystem/     # File system access
│   │   └── process/        # Single-instance lock
│   ├── persistence/        # SQLite database + migrations
│   ├── state/              # Config store + state migrations
│   ├── gallery/            # Component gallery (gallery feature)
│   └── ui/                 # Reusable widgets
├── themes/                 # 24 JSON theme files (hot-reloadable)
└── locales/
    ├── en.yml              # English translations
    └── zh-CN.yml           # Simplified Chinese translations
```

## 默认构建包含的内容

标注特性名称的行默认关闭。例如，可使用 `cargo run --features updater` 启用。

| 功能 | 说明 |
|---------|---------|
| 多页面导航 | 9 页侧边栏，URL 风格路由 |
| 主题 | 24 个文件中的 40 种变体，包括 Catppuccin、Tokyo Night、Gruvbox 和 Solarized。从源码目录运行时，`themes/` 中的文件保存即重载。 |
| 国际化 (i18n) | 通过 rust-i18n 支持英文和简体中文。请参阅[添加语言](/zh/docs/i18n/)。 |
| 表单验证 | gpui-form 和 koruma，支持本地化标签和说明 |
| 命令启动器 | Cmd+K / Ctrl+K 命令面板 |
| 菜单栏托盘 (`platform-pack`) | macOS 和 Windows 托盘图标；Linux 不支持托盘。 |
| SQLite 持久化 | 键值存储、错误日志、崩溃报告及模式迁移。设置保存在 `state.json`，不在 SQLite 中。 |
| 安全存储 | 集成操作系统密钥环以保存密钥 |
| 自动更新 (`updater`) | 检查更新清单，启动时校验 Ed25519 签名后应用已暂存的更新。不负责下载更新。 |
| 撤销/重做 | 在 Edit 菜单和命令面板中撤销和重做浅色/深色模式切换 |
| 单实例 | 二次启动会唤醒现有窗口 |
| 崩溃报告 | panic 报告保存到磁盘，并在 Diagnostics 中列出 |
| AccessKit | 面向屏幕阅读器的无障碍树 |
| 遥测 | 默认关闭，需用户授权 |

## 你的第一次修改

打开 `locales/en.yml`，修改首页标题 `home_title`：

```yaml
home_title: "Welcome to GPUI Starter"
```

语言文件会编译进二进制文件，因此请重新运行 `cargo run`。

添加页面的步骤：

1. 在 `src/features/pages/` 中创建模块，并在 `src/features/pages/mod.rs` 中导出。
2. 在 `src/shell/page.rs` 的 `Page` 枚举中添加变体，补全 `title`、`title_key`、`host` 和 `icon` 分支，并将其加入 `all()`。侧边栏读取 `Page::all()`。
3. 在 `src/shell/root/app_root/state.rs` 的 `create_page` 中添加分支。
4. 在 `locales/en.yml` 和 `locales/zh-CN.yml` 中为标题添加 `nav_` 键。
5. 将页面添加到 `tests/e2e_navigation.rs` 的预期列表中。

[路由指南](/zh/docs/routing/)提供了每一步的代码并介绍了深层链接。

## 下一步

- [主题](/zh/docs/themes/) - 自定义颜色或通过 JSON 文件添加主题
- [国际化](/zh/docs/i18n/) - 使用 YAML 语言文件添加新语言
- [表单](/zh/docs/forms/) - 使用 gpui-form 和 koruma 构建带验证的表单
- [架构](/zh/docs/architecture/) - 了解 GPUI 中的实体、全局状态与订阅机制
- [命令启动器](/zh/docs/command-launcher/) - 向命令面板添加自定义命令
- [测试](/zh/docs/testing/) - 为视图、服务和实体编写测试

刚接触 GPUI？可以阅读博客上的 [GPUI 入门介绍](/blog/getting-started-with-gpui/)，或在 [Rust GUI 框架对比](/blog/rust-gui-frameworks-comparison-2026/)中与其他方案比较。
