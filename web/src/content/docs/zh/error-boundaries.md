---
title: "GPUI 中的错误处理：回退页面与错误上报面板"
label: 错误处理
description: "gpui-starter 如何上报已处理的错误、显示回退页面，以及 GPUI 视图发生 panic 时的行为。错误边界不会捕获 panic。"
---

gpui-starter 有两条错误处理路径。错误上报面板（error surface）用于记录代码已处理的错误，例如请求失败。错误边界（error boundary）是一个带有重新加载按钮的回退页面，用于替换当前页面。

错误边界不会捕获 panic。渲染周围没有 `catch_unwind`，GPUI 渲染视图时发生 panic 会直接终止进程。请在 `render` 中返回 `Result` 并上报错误，而不是 panic。关于应用真正崩溃时保存的数据，请参阅[崩溃报告](/zh/docs/crash-reporting/)。

## 上报已处理的错误

将非致命错误发送到 `src/services/error_surface.rs` 中的错误上报面板。`report` 接收错误消息、`AppErrorSeverity`（`Warning` 或 `Error`）、类别、操作列表和应用上下文，并返回一个 `EventId`。

```rust
error_surface::report(
    "Failed to connect to update server",
    AppErrorSeverity::Warning,
    ErrorCategory::Network,
    vec![ErrorAction::Retry, ErrorAction::Dismiss],
    cx,
);
```

- **类别：** `Network`、`Storage`、`Rendering`、`Config` 和 `System`。
- **存储：** 内存中保留最新的 200 条记录。启用 `storage-sqlite` 时，每条记录也会写入 SQLite（Web 端为 OPFS）。
- **显示：** 状态栏显示最新消息。[诊断](/zh/docs/diagnostics/)页面仅显示错误总数和最新消息，不显示完整列表。
- **隐私：** 每条消息中的主目录路径会被替换为 `~`。
- **崩溃报告：** 每条消息都会添加到崩溃报告附带的近期错误列表中。

## 显示回退页面

派发 `TriggerRenderError` 可将当前页面替换为回退页面。Error Playground 页面使用了这一机制：

```rust
window.dispatch_action(
    Box::new(TriggerRenderError {
        message: "Could not load this page".to_string(),
    }),
    cx,
);
```

请通过窗口派发该动作。`App::dispatch_action` 在 Windows 上无效。

`AppRoot` 在 `src/shell/root/app_root/render.rs` 中处理该动作：

```rust
.on_action(cx.listener(|this, action: &TriggerRenderError, _, cx| {
    this.render_error = true;
    this.error_page = Some(cx.new(|_| RenderErrorPage::new(action.message.clone())));
    cx.notify();
}))
```

`src/features/pages/render_error.rs` 中的 `RenderErrorPage` 会显示本地化标题、错误消息以及“Reload Page”按钮。点击该按钮会派发 `ReloadCurrentPage`，清除 `render_error` 和 `error_page` 并重新渲染原页面。切换到其他页面也会清除回退页面。

```flow
`TriggerRenderError` dispatched
  `AppRoot` sets `render_error` and `error_page`
  `active_page_view()` returns `RenderErrorPage`

User clicks "Reload Page"
  `ReloadCurrentPage` dispatched
  `render_error = false`, `error_page = None`
  Original page renders again
```

## 渲染守卫覆盖的范围

`AppRoot::render` 在选择活动页面时会设置一个线程局部标志：

```rust
.child({
    let _render_guard = crate::lifecycle::enter_render_path();
    self.active_page_view(cx)
}),
```

如果在标志设置期间触发了 panic，`src/services/lifecycle.rs` 中的 panic hook 会标记一次渲染 panic。下一次调用 `active_page_view` 时，就会显示带有 panic 摘要的回退页面。

但在实际运行中，这条路径无法保护页面，原因有二：

- `active_page_view` 只返回一个 `AnyView`。GPUI 会在之后的布局阶段、渲染守卫已经释放后，才调用页面自身的 `render`。因此那里的 panic 不会设置该标记。
- panic 没有被捕获，通常不会再有下一次渲染。

## 错误去向

| 故障类型 | 发生的行为 |
|----------|------------|
| HTTP、文件或 SQLite 返回的 `Result` | 由业务代码处理，通过错误上报面板记录。 |
| 视图 `render` 中的 panic | hook 写入崩溃报告，进程结束。 |
| Tokio 任务中的 panic | hook 写入崩溃报告，应用继续运行，页面不会被替换。 |

Error Playground 页面（`src/features/pages/error_playground/`）提供了触发回退页面、后台 panic、HTTP 错误、文件系统错误和超时的按钮。

## 相关文档

- [崩溃报告](/zh/docs/crash-reporting/)：panic hook、报告文件、崩溃标记与上传
- [诊断](/zh/docs/diagnostics/)：显示最新错误的页面
- [测试](/zh/docs/testing/)：GPUI 代码的单元测试和实体测试
- [Rust 桌面 GUI 应用中的错误处理与边界](/blog/rust-desktop-error-boundaries/)：设计说明
