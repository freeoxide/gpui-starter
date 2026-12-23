---
title: "使用 GPUI 的 Rust 桌面应用崩溃报告"
label: 崩溃报告
description: "gpui-starter 如何为每次 Rust panic 生成 JSON 报告、存入 SQLite，并在应用下次启动时上传到你的端点。"
---

Rust panic 会向 stderr 打印回溯信息然后退出。终端关闭后，这些输出就会丢失。gpui-starter 的崩溃报告模块会为每次 panic 写入一份 JSON 报告，保存到 SQLite，并在应用下次启动时上传到你配置的端点。

启动与关闭顺序请参阅[架构](/zh/docs/architecture/)。

## 工作原理

1. **Panic hook。** 在启动时安装。它将报告写入磁盘，然后调用先前的 hook。
2. **崩溃标记。** 在启动时写入、在正常退出时删除的文件。如果下次启动时该文件仍然存在，说明上次运行没有正常退出。
3. **上传管道。** 崩溃后将磁盘上待处理的报告导入 SQLite，并通过 POST 发送到端点。

## 模块结构

```tree
src/services/crash_report.rs                # CrashReport model, file I/O, upload logic
src/services/storage/backend.rs             # SQLite reads and writes for crash reports
src/persistence/sqlite/db_migrations.rs     # crash_reports table (migration 3)
src/app/init.rs                             # Startup and shutdown wiring
src/services/lifecycle.rs                   # Panic hook, crash marker, render-path tracking
src/features/pages/diagnostics/mod.rs       # Diagnostics page (crash report status)
src/features/pages/error_playground/mod.rs  # Page with a background panic button
```

## CrashReport 数据模型

每次 panic 都会生成一个 `CrashReport`：

```rust
pub struct CrashReport {
    pub id: String,                 // crash-<nanos in hex>-<pid>-<sequence>
    pub panic_message: String,      // Panic info string, at most 2048 characters
    pub backtrace: String,          // At most 8192 characters
    pub app_version: String,        // CARGO_PKG_VERSION at compile time
    pub os: String,                 // std::env::consts::OS
    pub arch: String,               // std::env::consts::ARCH
    pub timestamp: String,          // RFC 3339, UTC
    pub render_path: bool,          // Whether the render guard was active (see Error boundary)
    pub recent_errors: Vec<String>, // Up to 20 messages, each at most 512 characters
}
```

panic 消息、回溯信息和最近错误中位于主目录下的路径都会被替换为 `~`。

`recent_errors` 由 `lifecycle::track_recent_error` 填充，错误展示、重载和重启代码都会调用它。

## Panic hook

`src/app/init.rs` 中的 `app::init` 会在启动早期安装该 hook（早于写入崩溃标记）。该 hook 会包裹先前的 hook，然后执行以下操作：

- 保存用于错误边界（error boundary）的 panic 摘要。
- 如果渲染守卫（render guard）处于激活状态，设置渲染 panic 标志。
- 使用 `std::fs` 将报告写入 `{data_dir}/crash_reports/{id}.json`。hook 仅使用 `std` 和静态状态，因为 panic 触发时 GPUI 或 tracing 可能正处于借用（borrow）途中。hook 内部发生的 panic 不会写入任何内容。

在 `set_app_data_dir` 运行之前发生的 panic 不会写入文件。该调用发生在 `app_state` 初始化之后。

回溯信息始终会被捕获，无需设置 `RUST_BACKTRACE`。

## 崩溃标记

崩溃标记是应用数据目录中名为 `crash-marker` 的文件，不会写入临时目录。在 Unix 系统上以 `0600` 权限创建。

```ini
pid=12345
started_at=2026-06-05T14:30:00.000000000+00:00
```

启动时，`check_previous_crash` 读取旧标记并记录日志，然后 `write_crash_marker` 替换它。正常退出时会删除该标记。如果进程被杀死或未正常退出，标记会保留下来，下次启动即可检测到。

## 基于文件的持久化

报告以 JSON 格式写入 `{data_dir}/crash_reports/`。下次启动时，启用了 `storage-sqlite` 的构建会读取该目录，按最新优先排序，并逐条保存到 SQLite。只有在对应行成功保存后才会删除文件。解析失败的文件会被记录日志并保留。

## SQLite 持久化

迁移 3 创建 `crash_reports` 表。在上传成功之前，`uploaded` 列的值为 `0`。

```sql
CREATE TABLE IF NOT EXISTS crash_reports (
    id TEXT PRIMARY KEY,
    panic_message TEXT NOT NULL,
    backtrace TEXT NOT NULL,
    app_version TEXT NOT NULL,
    os TEXT NOT NULL,
    arch TEXT NOT NULL,
    timestamp TEXT NOT NULL,
    render_path BOOLEAN NOT NULL DEFAULT 0,
    recent_errors TEXT NOT NULL DEFAULT "[]",  -- JSON array
    uploaded BOOLEAN NOT NULL DEFAULT 0,
    uploaded_at TEXT,
    upload_error TEXT                          -- not written by the current code
);

CREATE INDEX IF NOT EXISTS idx_crash_reports_timestamp ON crash_reports (timestamp DESC);
CREATE INDEX IF NOT EXISTS idx_crash_reports_uploaded ON crash_reports (uploaded);
```

存储维护任务会在报告上传 30 天后将其删除（`src/services/storage/backend.rs` 中的 `CRASH_REPORT_RETENTION_DAYS`）。

## 上传管道

端点从编译时环境变量读取，并编入二进制文件。未设置该变量时禁用上传。

```bash
GPUI_CRASH_REPORT_URL=https://api.example.com/crash-reports cargo build --release
```

单次上传运行会执行以下步骤：

1. 将待处理文件导入 SQLite，然后按最新优先加载最多 50 行 `uploaded = 0` 的记录。超过 50 行的记录等待下次运行。
2. 以 `Content-Type: application/json` 逐条通过 POST 发送每份报告。
3. 收到 2xx 响应时，设置 `uploaded = 1` 和 `uploaded_at`。其他状态码或传输错误会让该行保持待处理，并设置 `last_upload_error`。
4. 更新 `CrashReportSnapshot` 全局状态。`pending_count` 不会超过 50（单批上限）。

上传会在崩溃后的下次启动、点击诊断页面的 **Retry Crash Upload**、调用 `crash_report::upload_pending_reports(cx)` 以及应用退出时启动。如果端点为空或已有运行在进行中，则不执行任何操作。未配置端点时，报告会保留在 SQLite 中。

```rust
pub struct CrashReportSnapshot {
    pub pending_count: usize,
    pub last_crash_timestamp: Option<String>,
    pub upload_endpoint: String,
    pub last_upload_error: Option<String>,
    pub upload_in_progress: bool,
}
```

可从任意 GPUI 上下文读取：

```rust
let snap = crash_report::snapshot(cx);
println!("pending: {}, last crash: {:?}", snap.pending_count, snap.last_crash_timestamp);
```

## 错误边界

渲染期间发生的 panic 会终止进程，模板本身不会捕获它，最终只会留下磁盘上的报告。

仅当 `enter_render_path()` 处于激活状态时 `render_path` 才为 `true`，其覆盖范围是 `src/shell/root/app_root/render.rs` 中的 `active_page_view` 调用。GPUI 会在随后的布局阶段调用页面自身的 `render`，因此该处发生的 panic 会被记录为 `render_path: false`。回退页面详情请参阅[错误边界](/zh/docs/error-boundaries/)。

## 配置

| 选项 | 类型 | 默认值 | 说明 |
|--------|------|---------|-------------|
| `GPUI_CRASH_REPORT_URL` | 编译时环境变量 | `""` | 上传端点。为空时禁用上传。 |
| `data_dir` | 运行时路径 | 来自 `app_state::paths` | 存放 `crash_reports/` 和 `crash-marker`。 |
| `recent_errors` | 内存环形缓冲区 | 20 条 | 附加到报告中的错误消息。 |

持久化与上传需要 `storage-sqlite` 特性。默认的 `standard` 特性集已启用它。未启用该特性的构建（如 `--no-default-features`）仍会写入报告文件和崩溃标记，但不会读回或上传它们。Wasm 构建没有崩溃标记，也不上传报告。

## 初始化与关闭

启动时，`src/app/init.rs` 会安装 panic hook、设置数据目录、检查先前的崩溃标记并写入新标记。随后 `crash_report::initialize` 设置 `CrashReportSnapshot` 全局状态。存储运行时就绪后会启动导入与上传，但仅在上次运行发生崩溃时才会触发上传。

退出时，`crash_report::shutdown` 会启动最后一次上传，并最多等待 5 秒以让正在进行的上传完成。退出过程中会删除崩溃标记。

## 诊断页面

[诊断](/zh/docs/diagnostics/)页面读取 `CrashReportSnapshot`，显示待处理数量、上次崩溃时间戳、上传端点和上次上传错误。**Retry Crash Upload** 会触发一次上传。**Trigger Test Panic** 会触发测试 panic，仅在 debug 构建中显示。

## 相关内容

- [架构](/zh/docs/architecture/)：应用结构与启动顺序
- [诊断](/zh/docs/diagnostics/)
- [错误边界](/zh/docs/error-boundaries/)
- [测试](/zh/docs/testing/)
- [通知](/zh/docs/notifications/)
- [Crash reporting in Rust desktop apps](/blog/rust-desktop-crash-reporting/)
- [Rust desktop debugging techniques](/blog/rust-desktop-debugging-techniques/)
- [Rust desktop error boundaries](/blog/rust-desktop-error-boundaries/)
