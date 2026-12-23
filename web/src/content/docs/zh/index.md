---
title: "gpui-starter 文档：适用于 GPUI 的 Rust 桌面应用模板"
label: 概览
description: "gpui-starter 文档索引：基于 GPUI 的 Rust 桌面应用模板，涵盖构建命令、特性标志、关键源文件以及各子系统指南。"
---

## 什么是 gpui-starter

gpui-starter 是面向 [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) 的 Rust 启动模板。GPUI 是驱动 Zed 编辑器的 GPU 加速 UI 框架。默认构建包含多页面导航、40 种主题变体、英文和简体中文、表单验证、命令启动器、SQLite 存储、操作系统密钥环安全存储、崩溃报告以及 AccessKit 支持。

`full` 特性添加了 25 页展示、系统托盘（macOS 和 Windows）、Windows 深层链接注册和更新器。该应用 crate 未发布在 crates.io 上。请克隆[仓库](https://github.com/freeoxide/gpui-starter)或使用[项目生成器](/zh/docs/cli/)创建项目。

## 快速开始

```bash
git clone https://github.com/freeoxide/gpui-starter.git gpui-app
cd gpui-app
rustup toolchain install nightly-2026-10-31
rustup override set nightly-2026-10-31
cargo run
```

默认构建（`standard` 特性）打开九个页面：首页、表单、设置、通知、诊断、查询演练场、错误演练场、关于和登录。`cargo run --no-default-features` 构建仅包含四个核心页面的最小应用：首页、设置、错误演练场和关于。`cargo run --all-features` 构建全部 25 个页面。

先决条件见[入门指南](/zh/docs/getting-started/)。如需生成仅包含所需模块的项目，请使用[项目生成器](/zh/docs/cli/)。

## 仓库目录导览

| 路径 | 内容 |
|------|---------------|
| `AGENTS.md` | 面向编程代理的任务索引与仓库规则 |
| `src/CONTEXT.md` | 源码分层与导入规则 |
| `Cargo.toml` | 特性标志：`standard`（默认）、`full`，以及每个可选模块的独立标志 |
| `modules.toml` | 每个模块的文件、特性、页面和语言键，由生成器读取 |
| `src/app/init.rs` | 启动顺序、全局动作和快捷键绑定 |
| `src/shell/page.rs`, `src/shell/route.rs` | 页面与深层链接 |
| `src/services/commands.rs` | 命令注册表 |
| `src/state/config_store.rs` | `AppConfig`，保存为 `state.json` |
| `CONTRIBUTING.md` | 需执行的检查，以及添加页面、命令、主题或语言的步骤 |

## 功能概览

### 导航

侧边栏列出页面并高亮当前页面。关于 `Page` 枚举和深层链接，请参阅[路由](/zh/docs/routing/)。

### 主题

40 种主题变体保存在 `themes/` 下的 24 个 JSON 文件中，并在编译时打包进二进制文件。示例包括 Catppuccin Mocha、Ayu Dark 和 Gruvbox Dark。在源码检出目录中运行时，应用还会监听 `themes/`，在主题文件变动时自动重载。JSON 格式请参阅[主题指南](/zh/docs/themes/)。

### 国际化

翻译文件是 `locales/` 中的 YAML 文件，由 rust-i18n 加载，并以 `en` 作为回退语言。从仓库构建的应用包含英文和简体中文（`zh-CN`）。生成的项目通过 `locale-zh` 模块获取 `zh-CN`，`minimal` 预设不包含该模块。缺少翻译的消息 ID 会直接显示 ID 本身。请参阅 [i18n 指南](/zh/docs/i18n/)。

### 表单验证

表单基于 gpui-form 和 koruma 构建。模型结构体派生 `GpuiForm` 和 `Koruma`；`src/features/pages/form_page.rs` 中的表单页面是一个可运行示例。请参阅[表单指南](/zh/docs/forms/)。

### 命令启动器

按 **Cmd+K**（Linux 和 Windows 上为 **Ctrl+K**）打开搜索浮层。它会过滤 `src/services/commands.rs` 中 `REGISTRY` 的条目。添加命令的方法请参阅[命令启动器指南](/zh/docs/command-launcher/)。

### 数据持久化

通过 rusqlite 使用 SQLite，并静态编译内置 SQLite。`storage-sqlite` 特性包含在默认构建中。启动时会运行迁移，创建 `kv_store`、`error_log` 和 `crash_reports` 表。

### 安全存储

令牌和凭据存放在操作系统密钥环中：macOS Keychain、Linux kernel keyutils 或 Windows Credential Manager。不要将它们存入 SQLite。[安全存储指南](/zh/docs/secure-storage/)介绍了在 SQLite 中仅存储不透明 ID 的模式。

### 更新器

更新器需要 `updater` 特性，该特性属于 `full`，不在标准构建中。它会检查清单并报告新版本，但不会下载更新。

自动检查在启动后 5 秒及之后每 4 小时运行一次，默认关闭。需要在配置中将 `update_check_on_startup` 设为 `true`，并在构建时通过 `GPUI_UPDATE_MANIFEST_URL` 环境变量提供清单 URL。

启动时，应用会通过更新目录中的 `pending-swap.json` 应用已由外部程序暂存的更新。它会使用 `src/services/updater_public_key.bin` 验证文件的 Ed25519 签名，并拒绝没有签名或不比当前版本更新的标记。请参阅[自动更新指南](/zh/docs/auto-updater/)。

### 崩溃报告

发生 panic 时，会在应用数据目录的 `crash_reports/` 下写入 JSON 报告。报告包含 panic 消息、回溯栈、最近错误、应用版本、操作系统和架构。用户主目录路径会被脱敏。请参阅[崩溃报告指南](/zh/docs/crash-reporting/)。

### 通知

提供桌面通知以及应用内收件箱。收件箱保存到 `state.json`，并在启动时恢复。请参阅[通知指南](/zh/docs/notifications/)。

### 无障碍与测试

无障碍功能通过 gpui-kit 使用 AccessKit。[测试指南](/zh/docs/testing/)涵盖了单元测试、`TestAppContext` 和快照测试。

## 文档页面

| 页面 | 内容 |
|------|---------------|
| [入门指南](/zh/docs/getting-started/) | 先决条件、快速开始、项目结构 |
| [项目生成器](/zh/docs/cli/) | 安装生成器、创建项目、管理模块 |
| [架构](/zh/docs/architecture/) | GPUI API 模式、状态、所有权、任务生命周期 |
| [路由](/zh/docs/routing/) | `Page` 枚举、渲染分发、深层链接、添加页面 |
| [主题](/zh/docs/themes/) | 主题系列、主题 JSON、热重载、运行时切换 |
| [国际化 (i18n)](/zh/docs/i18n/) | 语言文件、添加语言、视图中的翻译 |
| [表单](/zh/docs/forms/) | 表单模型、验证规则、本地化消息、提交 |
| [命令启动器](/zh/docs/command-launcher/) | 命令注册表、可用性、执行、添加命令 |
| [安全存储](/zh/docs/secure-storage/) | 平台凭据存储、API、脱敏 |
| [通知](/zh/docs/notifications/) | 后端、权限、收件箱、发送 |
| [测试](/zh/docs/testing/) | 单元测试、`TestAppContext`、异步与快照测试 |
| [性能](/zh/docs/performance/) | GPUI 视图的渲染与通知模式 |
| [撤销与重做](/zh/docs/undo-redo/) | 撤销栈以及添加可逆操作 |
| [自动更新](/zh/docs/auto-updater/) | 更新清单、签名、暂存替换 |
| [崩溃报告](/zh/docs/crash-reporting/) | panic 报告及其包含的内容 |
| [错误处理](/zh/docs/error-boundaries/) | 错误界面、回退页面以及 panic 行为 |
| [诊断](/zh/docs/diagnostics/) | 运行时诊断页面 |
| [单实例](/zh/docs/single-instance/) | 实例锁与链接转发 |
| [遥测](/zh/docs/telemetry/) | 遥测与用户授权设置 |
| [gpui-query](/zh/docs/gpui-query/) | 使用 gpui-query 缓存查询 |
| [实时协作](/zh/docs/websocket/) | Socket.IO 共享画布演示 |

## 博客

- [Getting started with GPUI: Hello World to async](/blog/getting-started-with-gpui/)
- [From GPUI prototype to production: what to change](/blog/scaling-gpui-prototype-to-production/)
- [GPUI themes: JSON files, custom colors and hot reload](/blog/theme-system-gpui-tutorial/)
- [Build a command palette in Rust with GPUI](/blog/command-palette-rust-tutorial/)
