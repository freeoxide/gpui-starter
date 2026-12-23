---
title: "GPUI 应用的命令面板（Cmd+K 启动器）"
label: 命令启动器
description: "gpui-starter 命令面板工作原理：Cmd+K 或 Ctrl+K 弹窗、模糊搜索、可用性检查以及如何注册新命令。"
---

命令启动器是 gpui-starter 中的命令面板。在 macOS 上按 `Cmd+K`，在 Linux 和 Windows 上按 `Ctrl+K` 即可打开。在非文本框聚焦的情况下按 `/` 也可以打开。在 macOS 和 Windows 上，当 `global_shortcut_enabled` 设置开启时，全局快捷键 `Alt+Space` 可以在其他应用中唤起它。启动器会随输入过滤命令注册表，并执行选中的命令。

| 文件 | 职责 |
|------|---------------|
| `src/features/command_palette.rs` | 弹窗、搜索输入框、结果列表、键盘交互处理 |
| `src/services/commands.rs` | `CommandId`、`REGISTRY`、可用性检查与 `execute()` |

构建与运行步骤请参阅[快速开始指南](/zh/docs/getting-started/)。各模块之间的协作方式请参阅[架构概览](/zh/docs/architecture/)。

## 工作原理

启动器会打开一个在主显示器上居中的 `WindowKind::PopUp` 窗口。全局状态 `LauncherOpen` 用于防止重复打开第二个窗口；再次触发打开请求时会关闭已打开的启动器。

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

`LauncherRoot` 会在窗口失去激活状态时立即移除窗口，因此点击弹窗外部即可关闭它。延迟关闭在 macOS 上会产生闪烁。

## CommandId 与 CommandSpec

每个命令在 `CommandId` 中对应一个变体。该枚举派生了 `Serialize` 和 `Deserialize`。如果重命名变体，请添加 serde alias，以便旧名称保存的数据仍能正常加载。

`REGISTRY` 中的每一项都是一个 `CommandSpec`：

| 字段 | 用途 |
|-------|---------|
| `id` | 用于分发的 `CommandId` |
| `title_key` | 行标题的语言键 |
| `subtitle_key` | 标题下方副标题的语言键 |
| `icon` | 显示在标题旁的 `IconName` |

诸如 `OpenHome` 之类的导航命令会在应用事件总线上发送 `AppEventKind::Navigate(AppRoute)`。请参阅[路由与导航](/zh/docs/routing/)。

## 内置命令

`src/services/commands.rs` 中的 `REGISTRY` 按空查询时的显示顺序列出命令。标题来自 `locales/en.yml`。

| CommandId | 标题 | 可用条件 |
|-----------|-------|----------------|
| `OpenHome` | Home | 始终可用 |
| `OpenForm` | Form | `form` feature |
| `OpenSettings` | Settings | 始终可用 |
| `OpenNotifications` | Notifications | `notifications` feature |
| `OpenDiagnostics` | Diagnostics | `diagnostics` feature |
| `OpenAbout` | About | 始终可用 |
| `OpenSystemControls` | Open system controls | `system-controls` feature |
| `ThemeLight` | Light Mode | 始终可用 |
| `ThemeDark` | Dark Mode | 始终可用 |
| `StartDemoTask` | Start Demo Task | 始终可用 |
| `CheckConnectivity` | Check Connectivity | 始终可用 |
| `CopyDiagnostics` | Copy Diagnostics | 存在剪贴板后端 |
| `OpenLogsFolder` | Open Logs Folder | 存在文件打开器 |
| `OpenConfigFolder` | Open Config Folder | 存在文件打开器 |
| `Undo` | Undo | 撤销历史非空 |
| `Redo` | Redo | 重做历史非空 |
| `Restart` | Restart | Unix 或 Windows |
| `OpenMenubarCharts` | Open system charts | `menubar-charts` feature，原生构建 |
| `StartTour` | Start guided tour | `tutorial` feature |
| `SignIn` | Sign In | `sign-in` feature |
| `SignOut` | Sign Out | `auth-core` feature 且处于已登录会话 |
| `OpenDesktopWidgets` | Open desktop widgets | `desktop-widgets` feature |

默认构建（`standard`）启用 `form`、`sign-in`、`notifications`、`diagnostics` 和 `auth-core`。`full` feature 另外启用 `system-controls`、`tutorial`、`desktop-widgets` 和 `menubar-charts`。

## 可用性

`src/services/commands.rs` 中的 `availability()` 决定某一行是否启用。禁用的行仍保留在列表中，并在副标题末尾以括号注明原因。`execute()` 会再次检查可用性，因此如果在启动器打开期间命令变为不可用，则不会执行。

`desktop_actions::snapshot` 报告剪贴板和文件打开器后端是否可用。撤销和重做状态来自 `undo_stack`。

## 命令执行

`execute()` 对 `CommandId` 进行模式匹配并运行处理器。导航命令会发送 `AppEventKind::Navigate`。复制和打开操作失败由 `desktop_actions` 报告，`execute()` 仅以 `warn` 级别记录日志。

## 注册新命令

1. 在 `src/services/commands.rs` 的 `CommandId` 中添加新变体。
2. 在 `REGISTRY` 中添加 `CommandSpec`，并在 `locales/en.yml` 与 `locales/zh-CN.yml` 中添加标题和副标题键。在 `REGISTRY` 中的位置决定了空查询时的显示顺序，请将相关命令放在一起。

   ```rust
   command(CommandId::MyNewCommand, "command_my_new", "command_my_new_subtitle", IconName::Info),
   ```

3. 将新变体添加到 `src/services/commands.test.rs` 的 `ALL_COMMAND_IDS` 中。如果列表和 `REGISTRY` 长度不一致，或任一方缺少命令，测试就会失败。
4. 在 `availability()` 中添加分支。仅当命令始终可用时，才将其放入始终启用的分支。受 feature 控制的命令使用 `feature_availability(cfg!(feature = "..."), "<reason key>")`。运行时检查使用 `disabled_reason("<key>", !condition)`。
5. 在 `execute()` 中添加分支。处理器可以假定命令已启用，因为 `execute()` 会对禁用命令提前返回。错误请像 `desktop_actions` 一样通过所属服务报告。

## 弹窗属性

窗口设置位于 `open_launcher()` 中：

| 属性 | 值 |
|----------|-------|
| 尺寸 | 620 × 460 px，固定 |
| 位置 | 在主显示器上水平居中，距顶部为显示器高度的 12%。未找到显示器时回退到 (200, 120) px。 |
| 背景 | `Blurred` |
| 标题栏 | 无 |
| 可移动 | 是 |
| 可调整大小 | 否 |

在 macOS 上，`LauncherRoot::new` 会调用 `LiquidGlass::install` 向窗口附加 `NSGlassEffectView`。如果系统未提供该类，调用不执行任何操作。

## 搜索

工具包中的 `Command` 组件在运行时关闭了内置过滤（`filterable(false)`）。过滤在 `ItemFilter`（`src/features/palette/filter.rs`）中完成，`Launcher::refilter()` 会在每次查询变化时调用它。

- 匹配为不区分大小写的模糊匹配。
- 仅在名称未匹配时才会搜索描述。
- 精确名称、名称前缀和单词前缀会获得分数加成，描述得分乘以 0.6。因此名称匹配通常排在前面，但强描述匹配可能超越弱名称匹配。
- 包含空格的查询也会在去除空格或将空格替换为连字符后进行匹配。
- 分数相同时保持注册表顺序。

## 键盘操作

| 按键 | 行为 |
|-----|----------|
| Up, Down | 移动选中项 |
| Enter | 执行选中命令并关闭窗口。若无匹配项，仅关闭窗口。 |
| Escape | 关闭窗口，不执行任何命令 |

## 自定义启动器

- **尺寸与位置：** 在 `open_launcher()` 中修改 `window_w`、`window_h` 以及 `0.12` 垂直偏移。
- **搜索：** 替换 `ItemFilter` 中的打分逻辑。它由 `Launcher::refilter()` 调用。
- **结果行：** `src/features/command_palette.rs` 中的 `render_row()` 绘制图标、标题、副标题和快捷键提示。前九个页面的行已经显示了它们的导航快捷键。
- **动作类型：** 向 `LauncherActionKind` 添加变体，然后在 `LauncherRoot::new` 的 `LauncherRoot` 订阅中处理它。

## 另请参阅

- [快速开始](/zh/docs/getting-started/)：项目结构与配置
- [架构](/zh/docs/architecture/)：应用中使用的 GPUI 模式
- [路由与导航](/zh/docs/routing/)：导航命令如何切换当前页面
- [主题](/zh/docs/themes/)：主题切换与自定义主题
- [Rust 命令面板](/blog/command-palette-rust-tutorial/)：教程详解
