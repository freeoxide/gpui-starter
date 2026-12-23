---
title: "诊断页面：检查 GPUI 应用状态"
label: 诊断
description: "gpui-starter 诊断页面列出存储、连接、认证、崩溃报告和能力状态，并可复制摘要用于错误报告。"
---

诊断页面（`src/features/pages/diagnostics/mod.rs`）以键/值行的形式展示各子系统的状态快照，同时提供恢复操作按钮。由于“重置首次运行”和“崩溃上传”按钮会修改应用状态，因此该页面并非只读。

在排查问题或编写 bug 报告时，可用它在一处查看整个应用的状态。

背后的架构请参阅[架构](/zh/docs/architecture/)。调试流程请参阅 [Rust desktop debugging techniques](/blog/rust-desktop-debugging-techniques/)。

## 模块位置

该页面是位于 `src/features/pages/diagnostics/` 的 GPUI 视图。`mod.rs` 包含视图与按钮，`rows.rs` 负责构建行数据。

页面需要 `diagnostics` 特性。它包含在默认的 `standard` 和 `full` 集合中，不包含在 `minimal` 中。在自定义特性集中，还需启用 `modules.toml` 列为必需的 `auth-core`、`notifications` 和 `storage-sqlite`。路由为 `gpui-starter://diagnostics`。请参阅[路由](/zh/docs/routing/)。

## 页面展示的内容

`rows::build_diagnostic_rows` 为每个子系统读取一份快照：

| 类别 | 来源 | 示例行 |
|----------|--------|--------------|
| 应用元数据 | 编译时环境变量 | 应用名、版本 |
| 生命周期 | `LifecycleState` | 阶段（Starting/Running/ShuttingDown/Crashed）、启动步骤、关闭步骤、启动错误、panic 摘要 |
| 通知 | `notifications::snapshot()` | 当前后端、权限状态、降级原因 |
| 连接状态 | `connectivity::snapshot()` | 状态、探测 URL、上次错误 |
| 安全存储 | `secure_storage::snapshot()` | 是否可用、上次错误 |
| 会话与认证 | `session::snapshot()`, `auth_ui::snapshot()` | 会话状态、认证状态、提供方、令牌过期时间、存储后端、首次运行是否待完成 |
| 命令 | `commands::REGISTRY` | 数量、标题、每条命令的启用状态和禁用原因 |
| 日志 | `logging::snapshot()` | 是否启用、守卫是否激活、上次错误 |
| 存储 | `storage::snapshot()` | 是否可用、是否健康、数据库路径、模式版本、上次维护、上次迁移、错误 |
| 遥测 | `telemetry::snapshot()` | 是否编译、是否同意、是否启用、模式、端点、错误、已记录事件数 |
| 无障碍 | `accessibility::snapshot()` | 是否链接 AccessKit、桥接是否启用、状态 |
| 桌面操作 | `desktop_actions::snapshot()` | 剪贴板、选择器和打开器可用性、活跃监听器、上次错误 |
| 撤销/重做 | `undo_stack::snapshot()` | 栈大小、上次标签、上次时间戳、上次拒绝原因 |
| 快捷键 | `shortcuts::snapshot()` | 是否启用、已注册数量、快捷键、错误 |
| 错误展示 | `error_surface::latest()`, `record_count()` | 数量、最新消息 |
| 崩溃报告 | `crash_report::snapshot()` | 待处理数量、上次时间戳、上传端点、上次上传错误 |
| 应用路径 | `app_state`（仅加载配置后显示） | 配置、数据、缓存和日志目录、日志文件前缀、状态文件、当前路由、配置版本、加载和保存错误 |
| 能力 | `capabilities::snapshot()` | 每个已注册能力一行 |

### 能力行

每个子系统在启动时通过 `capabilities::set()` 注册状态。页面为每个条目渲染一行：

```text
Capability:native_notifications: supported=true enabled=true degraded=false reason=- error=-
```

`reason` 和 `error` 未设置时显示 `-`。能力系统详情请参阅[架构](/zh/docs/architecture/)。

## 操作按钮

| 按钮 | 行为 |
|--------|----------|
| Refresh | 向应用事件队列推送 `DiagnosticsChanged`。应用根部对该事件的处理函数为空操作，因此该按钮不会重新读取快照。 |
| Reset First-Run | 在应用配置中将 `first_run_completed` 设为 `false`。 |
| Copy Diagnostics | 调用 `desktop_actions::copy_diagnostics(cx)`。失败时报告给错误展示层。 |
| Open Logs Folder | 调用 `desktop_actions::open_logs_folder(cx)`，在系统文件管理器中打开日志目录。失败时报告给错误展示层。 |
| Dismiss Latest Error | 关闭 `error_surface::latest()` 中的最新条目。 |
| Retry Crash Upload | 调用 `crash_report::upload_pending_reports(cx)`。 |

第七个按钮 Trigger Test Panic 仅在 debug 构建（`cfg!(debug_assertions)`）中显示。它会主动触发 panic，用于端到端验证崩溃报告生成。

## 工作原理

### 重新渲染

`DiagnosticsPage::new` 通过 `mod.rs` 中的 `track` 辅助函数订阅 13 个全局状态：

```rust
fn track<T: Global>(window: &mut Window, cx: &mut Context<DiagnosticsPage>) -> Subscription {
    cx.observe_global_in::<T>(window, |_, _, cx| cx.notify())
}
```

这些全局状态中任意一个发生变化都会重新渲染页面。会话、连接、日志和命令状态不在此列，因此它们的行仅在下一次重新渲染时更新。订阅保存在 `_subscriptions` 中，销毁页面时一并释放。

### 剪贴板导出

`desktop_actions::copy_diagnostics(cx)` 调用 `src/services/desktop_actions.rs` 中的 `build_diagnostics_text`。它返回一行适合粘贴到 bug 报告中的文本：

```rust
fn build_diagnostics_text(cx: &App) -> String {
    let app_state = crate::app_state::config(cx);
    let stage = cx
        .try_global::<crate::lifecycle::LifecycleState>()
        .map(|s| s.stage)
        .unwrap_or(crate::lifecycle::LifecycleStage::Starting);
    let connectivity = crate::connectivity::snapshot(cx);
    format!(
        "app={} version={} route={} lifecycle={:?} connectivity={:?}",
        env!("CARGO_PKG_NAME"),
        env!("CARGO_PKG_VERSION"),
        app_state.active_route.to_url(),
        stage,
        connectivity.state
    )
}
```

## 访问页面

打开 `gpui-starter://diagnostics`，在侧边栏选择 Diagnostics，或在[命令启动器](/zh/docs/command-launcher/)（macOS 为 `Cmd+K`，Linux 和 Windows 为 `Ctrl+K`）中搜索 "Diagnostics"。

以下命令可在不打开页面的情况下直接从命令启动器运行：

| 命令 | 效果 |
|---------|--------|
| Copy Diagnostics | 从任意上下文导出到剪贴板 |
| Open Logs Folder | 在系统文件管理器中打开日志目录 |
| Open Config Folder | 在系统文件管理器中打开配置目录 |

## 添加自定义行

1. 为子系统创建快照结构体并安装为 GPUI 全局状态，同时提供读取它的 `snapshot(cx: &App)` 函数。
2. 在 `mod.rs` 的 `DiagnosticsPage::new` 中，将 `track::<MySnapshot>(window, cx)` 添加到 `vec![]`。
3. 在 `rows.rs` 的 `build_diagnostic_rows` 中，追加一行并使用本地化键作为标签：

```rust
let my = my_subsystem::snapshot(cx);
rows.push(row("diagnostics_my_status", &my.status));
```

然后在 `locales/en.yml` 和 `locales/zh-CN.yml` 中添加 `diagnostics_my_status`。`row()` 会在渲染标签前将其本地化。

## 扩展剪贴板导出

编辑 `src/services/desktop_actions.rs` 中的 `build_diagnostics_text` 以添加字段。输出保持单行，完整行列表保留在页面上。

## 相关文档

- [架构](/zh/docs/architecture/)：全局状态、能力与事件总线如何协作
- [通知](/zh/docs/notifications/)：此处展示的通知状态
- [安全存储](/zh/docs/secure-storage/)：凭据存储行
- [路由](/zh/docs/routing/)：页面如何映射到 URL
- [测试](/zh/docs/testing/)：在页面测试中安装和移除全局状态

## 相关博客

- [Rust desktop debugging techniques](/blog/rust-desktop-debugging-techniques/)
- [Rust desktop crash reporting](/blog/rust-desktop-crash-reporting/)
- [Rust desktop error boundaries](/blog/rust-desktop-error-boundaries/)
