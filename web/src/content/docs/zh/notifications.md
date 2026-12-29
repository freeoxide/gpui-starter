---
title: "在 Rust 和 GPUI 中实现桌面通知"
label: "通知"
description: "从 GPUI 应用向 macOS、Windows、Linux 和 Web 发送原生通知，支持回退后端、操作按钮、回复以及持久化收件箱。"
---

通知模块（`src/services/notifications/`）通过操作系统原生 API 发送桌面通知。如果主后端失败，它会尝试备用后端。如果两者都失败，发送结果会被标记为降级（`degraded`），且 `ForegroundOnly` 请求会显示应用内提示（toast）。每次发送尝试都会记录在持久化收件箱中。

该模块位于 Cargo 的 `notifications` feature 之下，`standard` 和 `full` 会默认启用它。`notifications-portal` feature 为 Flatpak 和 Snap 等沙盒化 Linux 构建添加了 XDG portal 后端。

设计背景请参阅 [通知博客文章](/blog/notifications-rust-desktop-tutorial/)。

## 模块结构

```tree
src/services/notifications/
├── mod.rs                 # Public API re-exports
├── inbox.rs               # Persistent inbox store (NotificationInboxState)
├── service/
│   ├── api.rs             # initialize, send_from_window, permission and settings functions
│   ├── backend_service.rs # NotificationService, runtime snapshot, fallback chain
│   ├── mod.rs             # Service re-exports
│   └── types.rs           # Request, capability, permission and result types
└── backend/
    ├── mod.rs             # NotificationBackend trait
    ├── user_notify.rs     # Primary backend on macOS and Windows
    ├── win_toast.rs       # Windows toast XML, called by user_notify.rs
    ├── notify_rust.rs     # Secondary backend on native targets
    ├── portal.rs          # XDG portal backend (notifications-portal feature, sandboxed Linux)
    └── web.rs             # Browser backend (wasm)
```

收件箱页面位于 `src/features/pages/notifications.rs`。

## NotificationBackend trait

每个后端都实现此 trait：

```rust
#[async_trait]
pub trait NotificationBackend: Send + Sync {
    fn kind(&self) -> NotificationBackendKind;
    fn capabilities(&self) -> NotificationCapabilities;
    async fn refresh_permission_state(&self) -> NotificationPermissionState;
    async fn request_permission(&self) -> NotificationPermissionState;
    async fn send(&self, request: &NotificationRequest) -> anyhow::Result<()>;
}
```

`NotificationService` 持有两个槽位。`primary` 的类型是 `Option<Arc<dyn NotificationBackend>>`，因为某些平台可能没有主后端。`secondary` 始终已设置：在原生目标上是 `NotifyRustBackend`，在 wasm 上是存根（stub）。发送时，服务先尝试主后端，再尝试备用后端。如果两者都失败，结果的后端为 `UiOnly` 且 `degraded: true`。

## 后端选择

| 后端 | Crate | 使用时机 | 交互式 | 权限 API |
|------|-------|----------|--------|----------|
| `UserNotifyBackend` | macOS 上为 `user-notify`，Windows 上为 `windows` | macOS 和 Windows 的主后端 | 是 | 仅 macOS |
| `NotifyRustBackend` | `notify-rust` | 非沙盒 Linux 的主后端；所有原生平台的备用后端 | 否 | 否 |
| `PortalBackend` | `ashpd` | 启用 `notifications-portal` 的沙盒 Linux 主后端 | 否 | 否 |
| `WebNotificationBackend` | `web-sys` | wasm 构建的主后端 | 否 | 是 |
| 应用内 toast | `gpui-kit` | 原生投递失败时的回退方案（`ForegroundOnly` 请求） | 否 | 否 |

`NotificationService::new()` 在启动时选择主后端：

- macOS 和 Windows：`UserNotifyBackend::new()`。在 macOS 上，如果没有 bundle identifier 或无法注册通知类别，则会失败。
- Linux：当应用在沙盒中运行且启用了 `notifications-portal` 时使用 `PortalBackend`。否则没有主后端。
- wasm：`WebNotificationBackend`。

如果无法创建主后端，其槽位保持为 `None`，错误会被记录日志并存入 `last_backend_error`。

### 后端能力

```rust
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NotificationCapabilities {
    pub can_request_permission: bool,
    pub can_read_permission_state: bool,
    pub can_send_immediate_native: bool,
    pub can_send_interactive: bool,
    pub requires_packaged_runtime: bool,
}
```

| 能力 | UserNotify (macOS) | UserNotify (Windows) | NotifyRust (Linux) | NotifyRust (Windows) |
|------|--------------------|----------------------|--------------------|----------------------|
| `can_request_permission` | 是 | 否 | 否 | 否 |
| `can_read_permission_state` | 是 | 否 | 否 | 否 |
| `can_send_immediate_native` | 是 | 是 | 是 | 是 |
| `can_send_interactive` | 是 | 是 | 否 | 否 |
| `requires_packaged_runtime` | 是 | 否 | 否 | 是 |

`PortalBackend` 报告与 NotifyRust (Linux) 相同的值，但 `requires_packaged_runtime` 为“是”。

快照报告的是活动后端的能力（存在主后端时即为主后端）。使用 `snapshot(cx).capabilities` 来显示或隐藏“请求权限”按钮等 UI 元素。

### 各平台支持的功能

下表涵盖各平台的主路径（沙盒外 Linux 上为 `NotifyRustBackend`）。

| 功能 | macOS（打包应用） | Windows | Linux | Linux portal | Web |
|------|-------------------|---------|-------|--------------|-----|
| 打开与稍后提醒按钮 | 是 | 是 | 否 | 否 | 否 |
| 回复文本框 | 是 | 是 | 否 | 否 | 否 |
| `play_sound` | 无效果 | 是 | 是 | 无效果 | `false` 使通知静音 |
| `thread_id` | 对通知分组 | 重复 ID 会替换之前的 toast | 未使用 | 未使用 | 通知标签 |

- **macOS：** `user_notify.rs` 通过 `user-notify` crate 向系统注册操作与回复类别。
- **Windows：** `win_toast.rs` 将按钮和回复字段写入每个 toast 的 XML 中。Windows 上不依赖 `user-notify` crate。
- **回退：** `NotifyRustBackend` 在所有平台上都会忽略类别，因此回退到它的发送不包含按钮。

点击按钮或发送回复目前不会改变应用中的任何状态。响应处理器只会记录 `native notification response` 以及操作 ID（`settings.open`、`settings.snooze` 或 `settings.reply`）和任何回复文本。要响应操作，请扩展 `UserNotifyBackend::new()` 在 `backend/user_notify.rs` 中安装的处理器。

在 Windows 上，`src/platform/toast_identity.rs` 会设置应用 ID `com.gpui-starter.app`，并在启动时创建开始菜单快捷方式。如果失败，应用会记录警告并继续运行。

## 权限处理

```rust
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotificationPermissionState {
    Unknown,
    Unsupported,
    Unavailable(String),
    NotDetermined,
    Denied,
    Authorized,
}
```

| 平台 | 后端 | 权限状态 |
|------|------|----------|
| macOS，打包应用 | `UserNotifyBackend` | 读取 `UNUserNotificationCenter` 设置，映射为 `Authorized`、`Denied` 或 `NotDetermined`，其余状态映射为 `Unavailable`。通过 `first_time_ask_for_notification_permission` 请求权限。 |
| macOS，无 bundle identifier | `NotifyRustBackend` | `Unavailable`，附带主后端的错误信息。 |
| Windows | `UserNotifyBackend` | `Unsupported` |
| Linux | `NotifyRustBackend` 或 `PortalBackend` | `Unsupported`。无权限模型。 |

在 macOS 上，bundle identifier 来自打包后的应用。请通过 `scripts/macos-dev-app.sh` 启动应用，而不是 `cargo run`。

从窗口请求权限：

```rust
notifications::request_permission_from_window(window, cx);
```

在 macOS 上，首次调用会弹出系统权限对话框。结果会存入快照、记录到收件箱，并作为应用内消息显示。

打开系统通知设置：

```rust
notifications::open_system_settings(cx);
```

在 macOS 上这会打开 `x-apple.systempreferences:com.apple.Notifications-Settings.extension`。在 Linux 上会运行 `gnome-control-center notifications`，失败则回退到 `xdg-open settings://notifications`。在 Windows 上会打开 `ms-settings:notifications`。如果命令失败，错误会存入 `last_backend_error`。在其他平台上，该函数直接设置 `last_backend_error` 而不会尝试打开任何内容。

## 通知收件箱

发送尝试、权限请求和设置开关都会记录在收件箱中，部分更新器事件也会被记录。收件箱保存在 GPUI 全局状态 `NotificationInboxState` 中，并写入应用配置目录下的 `state.json`。保存操作通过配置存储的防抖写入执行。

### 收件箱条目

```rust
pub struct NotificationInboxItem {
    pub id: NotificationId,
    pub created_at: AppTimestamp,
    pub title: String,
    pub body: String,
    pub read: bool,
    pub backend: String,           // "user-notify", "notify-rust", "xdg-portal", "web-notification", "in-app only"
    pub error_summary: Option<String>,
}
```

条目不保存 `delivered_natively` 或 `degraded`。请从发送结果中读取这两个字段。

### 收件箱操作

| 函数 | 说明 |
|------|------|
| `inbox::initialize(cx)` | 加载已保存的收件箱并安装全局状态。应用会在 `notifications::initialize` 之前调用它。 |
| `inbox::with_items(cx, f)` | 在不克隆条目的情况下对其执行 `f`。 |
| `inbox::unread_count(cx)` | 统计未读条目数。 |
| `inbox::record(item, cx)` | 在头部插入条目并保存。 |
| `inbox::mark_all_read(cx)` | 将所有条目标记为已读并保存。 |
| `inbox::clear_all(cx)` | 清空所有条目并保存。 |

收件箱最多保存 200 条记录（`MAX_INBOX_ITEMS`）。每次变更时都会从末尾丢弃超出限制的旧条目。

### 侧边栏集成

`src/features/pages/notifications.rs` 渲染收件箱页面。它观察 `NotificationInboxState`，显示未读数量以及每条记录的时间戳、后端、已读状态和错误信息（如有），并提供“全部标为已读”和“全部清除”按钮。状态栏也会显示未读数量。要在侧边栏注册页面，请参阅 [路由指南](/zh/docs/routing/)。

## 发送通知

构建一个 `NotificationRequest` 并调用 `send_from_window`：

```rust
use crate::notifications::{NotificationRequest, send_from_window};

let request = NotificationRequest::foreground("Download complete", "save.zip is ready");
send_from_window(request, window, cx);
```

`send_from_window` 会异步发起发送并立即返回。发送完成后，结果会应用到快照并记录到收件箱。

### 请求构建方法

| 方法 | 用途 |
|------|------|
| `foreground(title, body)` | `ForegroundOnly` 重要性。请求播放提示音。 |
| `action_buttons(title, body)` | 设置包含“打开”和“稍后提醒”按钮的操作类别。在 macOS 和 Windows 上显示。 |
| `reply(title, body)` | 设置包含文本框的回复类别。在 macOS 和 Windows 上显示。 |
| `background_worthy(title, body)` | `BackgroundWorthy` 重要性。原生投递失败时不显示应用内 toast。 |
| `test_notification(title, body)` | `BackgroundWorthy` 重要性，且始终显示应用内消息。 |

### 请求字段

```rust
pub struct NotificationRequest {
    pub title: SharedString,
    pub body: SharedString,
    pub play_sound: bool,          // default: true; no effect on macOS
    pub thread_id: Option<String>, // see the platform table above
    pub category: Option<String>,  // maps to interactive action sets
    pub prefer_native: bool,       // default: true; false skips native delivery
    pub importance: NotificationImportance,
    pub force_in_app_feedback: bool, // show an in-app message even when native delivery succeeds
}
```

### 重要性级别

| 级别 | 行为 |
|------|------|
| `ForegroundOnly` | 如果原生投递失败，则通过 `window.push_notification` 显示应用内 toast。 |
| `BackgroundWorthy` | 原生投递失败时不显示应用内 toast。适用于更新检查、同步状态和其他后台事件。在 Linux 上以 critical 紧急级别发送，不受勿扰模式限制。 |

### 发送流程

1. `send_from_window` 读取 `enabled_by_user` 和权限状态。当用户禁用通知或权限为 `Denied` 时，发送处于关闭状态。
2. 当发送关闭或 `prefer_native` 为 `false` 时，`send` 直接返回 `UiOnly` 结果而不调用任何后端。应用内 toast 和收件箱条目仍会照常产生。
3. 否则，尝试主后端。
4. 如果主后端失败或不存在，尝试备用后端。
5. 收件箱条目记录所使用的后端以及任何错误摘要。
6. 当 `force_in_app_feedback` 为 `true`，或者原生投递失败且重要性为 `ForegroundOnly` 时，显示应用内 toast。

每次后端调用都有 15 秒的超时限制。超时或 panic 都会被视为失败。`delivered_natively` 表示后端已接受通知。操作系统仍可能隐藏横幅（例如在勿扰模式下），因此它并不能确认用户已看到通知。

### 发送结果

```rust
pub struct NotificationSendResult {
    pub backend_used: NotificationBackendKind,
    pub degraded: bool,
    pub delivered_natively: bool,
    pub error_summary: Option<SharedString>,
    pub importance: NotificationImportance,
}
```

当主后端失败并由备用后端投递、所有后端都失败，或者 `BackgroundWorthy` 请求在未尝试原生投递的情况下被跳过时，`degraded` 为 `true`。快照的 `degraded_reason` 保存供设置界面展示的消息。

## 初始化

在应用启动时调用两个初始化函数。`src/app/init.rs` 在 `notifications` feature 下按先收件箱、后服务的顺序调用：

```rust
notifications::inbox::initialize(cx);
notifications::initialize(cx);
```

`notifications::initialize` 执行四件事：

1. 创建 `NotificationService` 并选择后端。
2. 构建 `NotificationRuntimeSnapshot` 并将 `NativeNotificationState` 安装为 GPUI 全局状态。
3. 发布 `native_notifications` 能力。
4. 启动异步权限刷新。在 Linux 上还会通过 D-Bus 探测通知守护进程。如果没有守护进程持有 `org.freedesktop.Notifications`，`degraded_reason` 会说明该情况。

### 运行时快照

```rust
pub fn snapshot(cx: &App) -> NotificationRuntimeSnapshot {
    cx.global::<NativeNotificationState>().snapshot.clone()
}
```

快照包含以下字段：`enabled_by_user`、`permission`、`active_backend`、`capabilities`、`last_backend_error`、`degraded_reason`、`daemon_present` 和 `daemon_capabilities`。可使用这些字段驱动设置页面中的状态界面。

## 运行时开关通知

```rust
// Disable native notifications
notifications::set_native_notifications_enabled(false, cx);

// Re-enable
notifications::set_native_notifications_enabled(true, cx);
```

这会保存 `native_notifications_enabled` 设置、更新快照与能力，并在收件箱中记录一条设置条目。

## 添加自定义后端

可以为内置后端未覆盖的平台或服务添加自定义后端。

### 步骤 1：创建后端文件

创建 `src/services/notifications/backend/my_backend.rs`：

```rust
use async_trait::async_trait;
use super::NotificationBackend;
use crate::notifications::{
    NotificationBackendKind, NotificationCapabilities,
    NotificationPermissionState, NotificationRequest,
};

pub struct MyBackend;

#[async_trait]
impl NotificationBackend for MyBackend {
    fn kind(&self) -> NotificationBackendKind {
        NotificationBackendKind::UiOnly // or add a new variant to the enum
    }

    fn capabilities(&self) -> NotificationCapabilities {
        NotificationCapabilities {
            can_request_permission: false,
            can_read_permission_state: false,
            can_send_immediate_native: true,
            can_send_interactive: false,
            requires_packaged_runtime: false,
        }
    }

    async fn refresh_permission_state(&self) -> NotificationPermissionState {
        NotificationPermissionState::Unsupported
    }

    async fn request_permission(&self) -> NotificationPermissionState {
        NotificationPermissionState::Unsupported
    }

    async fn send(&self, request: &NotificationRequest) -> anyhow::Result<()> {
        // Your delivery logic here
        Ok(())
    }
}
```

新增的 `NotificationBackendKind` 变体还需要在 `service/types.rs` 中添加对应的 `Display` 分支。

### 步骤 2：注册模块

在 `backend/mod.rs` 中：

```rust
mod my_backend;
pub use my_backend::MyBackend;
```

### 步骤 3：接入服务

在 `service/backend_service.rs` 的 `select_primary_backend()` 中，为目标平台返回你的后端。在函数顶部附近添加：

```rust
#[cfg(target_os = "my_platform")]
return (Some(Arc::new(MyBackend) as Arc<dyn NotificationBackend>), None);
```

`NotificationService::send()` 会先尝试主后端，再尝试备用后端。如果需要更多层级，可以在 `send()` 中遍历一个后端 `Vec`。

## 测试通知

测试不需要真实的操作系统通知。使用 `NotificationService::with_backends(primary, secondary, None, None)` 和模拟后端构建服务，将其安装到包含 `NotificationRuntimeSnapshot::new` 快照的 `NativeNotificationState` 中，然后调用 `send_from_window` 并通过 `inbox::with_items` 检查收件箱。有关测试框架和全局状态模拟，请参阅 [测试](/zh/docs/testing/) 页面。

日志事件使用 `gpui_starter::notifications` target，部分使用如 `gpui_starter::notifications::user_notify` 的子 target。

## 常见模式

### 在耗时任务完成后显示通知

```rust
let window_handle = window.window_handle();
cx.spawn(async move |cx| {
    some_async_work().await;
    cx.update(|cx| {
        let _ = cx.update_window(window_handle, |_, window, cx| {
            let request = NotificationRequest::foreground("Task done", "Your file has been exported");
            send_from_window(request, window, cx);
        });
    });
}).detach();
```

### 按条件显示交互按钮

在提供操作或回复之前先检查 `can_send_interactive`。当 macOS 和 Windows 上的 `UserNotifyBackend` 处于活动状态时，该值为真。

```rust
let snap = notifications::snapshot(cx);
if snap.capabilities.can_send_interactive {
    let request = NotificationRequest::action_buttons("New message", "From: Alice");
    send_from_window(request, window, cx);
} else {
    let request = NotificationRequest::foreground("New message", "From: Alice");
    send_from_window(request, window, cx);
}
```

### 显示收件箱未读数量

```rust
let unread = notifications::inbox::unread_count(cx);
// Use `unread` to render a badge next to the Notifications nav item
```
