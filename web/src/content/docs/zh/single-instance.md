---
title: "使用深层链接的 Rust 单实例桌面应用"
label: 单实例与深层链接
description: "gpui-starter 如何保持单一应用实例运行：启动时加锁、通过本地套接字转发深层链接，以及作为后备的队列文件。"
---

单实例（single-instance）模块在启动时获取进程级锁。第二次启动会将深层链接传递给正在运行的实例，请求显示窗口，然后退出。没有这层保护时，第二次启动或 URL scheme 链接可能会打开第二个应用副本，并带有独立的窗口和事件循环。

代码位于 `src/platform/process/single_instance.rs`。它分为两部分：在 GPUI 运行时启动之前执行的预检（preflight），以及在主实例整个生命周期内运行的 IPC 转发层。

## 工作原理

```flow
Second launch starts
  `preflight()` acquires lock via `SingleInstance`
  Lock is already held by primary instance
  Deep link argument found  # e.g. gpui-starter://settings
  Send link to primary via IPC local socket
  IPC fails? Append to queue file as fallback
  Second process exits immediately

Primary instance
  `preflight()` acquires lock successfully
  `install()` starts IPC listener + queue file poller
  Incoming deep link arrives
  Emits `AppEventKind::DeepLinkReceived(link)`
  App handles the event  # navigate, auth callback
```

无论是否带有深层链接，都会发送显示窗口的请求。

主实例通过 `single_instance` crate (0.3.3) 持有锁。在 macOS 上，锁是缓存目录中的一个文件。在 Linux 上，它是抽象 Unix 域套接字。在 Windows 上，它是命名互斥体（named mutex）。主进程退出（包括崩溃）时操作系统会释放锁，因此残留的锁文件不会阻止启动。

## 预检

`preflight()` 在 `src/web.rs` 的 `bootstrap()` 中最先运行，`src/main.rs` 会调用 `bootstrap()`。它返回一个 `Preflight` 结构体，告知调用方是否继续启动：

```rust
let preflight = single_instance::preflight();
if !preflight.should_start {
    // Secondary instance: deep link was forwarded, exit now.
    return;
}
let startup_runtime = preflight.runtime;
let startup_deep_link = preflight.initial_deep_link;

let app_runtime = gpui_kit::application().with_assets(crate::platform::assets::CombinedAssets::new());
app_runtime.run(move |cx| {
    app::init(cx);
    if let Some(runtime) = startup_runtime {
        single_instance::install(runtime, cx);
    }
    if let Some(link) = startup_deep_link {
        events::emit(events::AppEventKind::DeepLinkReceived(link), cx);
    }
    cx.activate(true);
    app::create_new_window("My App", cx);
});
```

此示例省略了 `bootstrap()` 同时执行的托盘（tray）初始化。

`Preflight` 结构体有三个字段：

| 字段 | 类型 | 用途 |
|------|------|------|
| `should_start` | `bool` | 仅在次实例中为 `false`。在主实例及锁子系统失败时为 `true`。 |
| `runtime` | `Option<SingleInstanceRuntime>` | 锁和 IPC 资源。在次实例或锁子系统失败时为 `None`。 |
| `initial_deep_link` | `Option<String>` | 第一个以 `gpui-starter://` 开头的命令行参数（如果存在）。 |

如果锁子系统失败（例如无法创建锁文件），该保护会以开放方式失败（fail open）。应用会在没有单实例保护的情况下继续启动，而不是拒绝运行。

## IPC 转发

发现锁已被持有的次实例会通过本地套接字将深层链接发送给主实例：

```rust
fn send_forwarded_link_via_ipc(ipc_name: &str, link: &str) -> Result<(), std::io::Error> {
    let mut stream = connect_verified(ipc_name)?;
    writeln!(stream, "{link}")
}
```

`connect_verified` 和主实例的监听器都会拒绝属于其他用户的对端连接。

主实例运行一个名为 `gpui-ipc-forwarder` 的监听线程。它对每个连接读取一行，上限为 16 KiB，并在平台支持的情况下设置 3 秒读取超时（Windows 命名管道不支持）。深层链接会放入容量为 64 个槽位的通道中。通道满时会丢弃链接并记录警告。主异步任务等待通道，并为每个链接发出 `AppEventKind::DeepLinkReceived`。

在 Linux 上，套接字是名为 `com.gpui-starter.app.forwarder` 的抽象套接字。在 Windows 上，它是同名的命名管道。在 macOS 上，它是 `$TMPDIR/gpui-starter-<uid>/forwarder.sock` 文件，位于权限为 `0700` 且应用会检查所有权的目录中。如果崩溃留下了该文件，下次启动会将其替换。当设置了 `GPUI_STARTER_SINGLE_INSTANCE_DIR` 时，macOS 和 Linux 会改用该目录下的 `runtime/forwarded-deep-links.sock`。

## 队列文件后备

如果通过套接字发送深层链接失败（例如监听器尚未启动），次实例会将链接追加到队列文件。在 Unix 上，文件以 `0600` 权限创建。主实例每隔 450 ms 检查一次该文件，取出内容，并为每个链接发出事件。因此排队等待的链接最多延迟 450 ms。

队列文件位于平台缓存目录中：

- **macOS：** `~/Library/Caches/com.gpui-starter.GPUI-Starter/runtime/forwarded-deep-links.queue`
- **Linux：** `$XDG_CACHE_HOME/gpuistarter/runtime/forwarded-deep-links.queue`，或当 `XDG_CACHE_HOME` 未设置或不是绝对路径时使用 `~/.cache/gpuistarter/runtime/forwarded-deep-links.queue`
- **Windows：** 每用户缓存目录

当应用没有缓存目录时，`queue_file_path()` 返回 `None`，队列后备关闭。IPC 套接字仍然可用。

## 处理深层链接事件

主实例在应用事件队列上发出 `AppEventKind::DeepLinkReceived(String)`。应用根组件在 `handle_deep_link`（`src/shell/root/app_root/state.rs`）中处理它。当启用了 `auth-core` 时，该函数会先尝试匹配认证回调链接，然后调用 `AppRoute::parse_deep_link`（`src/shell/route.rs`）设置路由或发出错误。

该模块仅检查 `gpui-starter://` 前缀，解析由处理器负责。在模板中，host 指定页面名称，例如 `gpui-starter://settings`。不匹配任何页面的 host 会触发错误。

## 关闭

`shutdown(cx)` 在 `src/app/init.rs` 的退出处理器中运行。它清除 `ipc_running` 标志，并发送 `__shutdown__` 行以唤醒监听器的 accept 循环：

```rust
pub fn shutdown(cx: &mut App) {
    if let Some(runtime) = cx.try_global::<SingleInstanceRuntime>() {
        runtime.ipc_running.store(false, Ordering::SeqCst);
        if let Some(ipc_name) = &runtime.ipc_name {
            let _ = send_forwarded_link_via_ipc(ipc_name, "__shutdown__");
        }
    }
}
```

当套接字是文件时，释放 `SingleInstanceRuntime` 也会删除该文件。

## 配置

| 设置 | 默认值 | 用途 |
|------|--------|------|
| `single_instance.rs` 中的 `INSTANCE_NAME` | `com.gpui-starter.app.instance` | 锁名称。 |
| `src/foundation/identity.rs` 中的 `APP_URL_SCHEME` | `gpui-starter` | 用于深层链接检测、路由解析和 Windows 注册的协议前缀。 |
| `ipc_name()` 中的 IPC 套接字名称 | `com.gpui-starter.app.forwarder` | Linux 和 Windows 上的套接字名称。 |
| `start_forwarded_link_poller()` 中的队列轮询间隔 | 450 ms | 主实例清空队列文件的频率。 |
| `GPUI_STARTER_SINGLE_INSTANCE_DIR` 环境变量 | 未设置 | 将锁、套接字和队列文件放在此目录下。 |

要使用其他协议，例如 `myapp://`：

- 修改 `APP_URL_SCHEME`。
- 在 macOS 上，模板不会处理由系统打开的链接。需要在 `scripts/create-release-app.sh` 生成的 `Info.plist` 中添加带有你的协议的 `CFBundleURLTypes`。macOS 以事件形式而非命令行参数传递 URL，因此还需在应用上注册 GPUI 的 `on_open_urls` 回调，并在其中发出 `DeepLinkReceived`。
- 在 Linux 上，修改 `resources/com.gpui-starter.app.desktop` 和 `scripts/gen-pkgbuild.sh` 中的 `MimeType=x-scheme-handler/gpui-starter`。
- 在 Windows 上，协议会在启动时为当前可执行文件注册为每用户处理器。这仅在包含 `platform-pack` feature 的构建中发生（`full` 包含它，而 `standard` 不包含）。

## 能力上报

该模块在诊断系统中设置两项能力：

- `single_instance`：获取锁后设置。锁子系统失败时不设置。
- `second_instance_forwarding`：当 IPC 监听器无法启动时设为降级（degraded）。此时转发的链接依赖队列文件，而队列文件仅在应用有缓存目录时存在。

可在 Diagnostics 页面或通过 `crate::capabilities` 读取它们。

## 禁用保护

要在 macOS 或 Linux 上运行第二个隔离副本，请将 `GPUI_STARTER_SINGLE_INSTANCE_DIR` 设为独立目录启动。锁和套接字会随之分离：

```bash
GPUI_STARTER_SINGLE_INSTANCE_DIR=/tmp/gpui-second cargo run
```

要永久移除该保护，请从 `src/web.rs` 的 `bootstrap()` 中删除预检逻辑：

```rust
pub fn bootstrap() {
    let app_runtime = gpui_kit::application().with_assets(crate::platform::assets::CombinedAssets::new());
    app_runtime.run(move |cx| {
        app::init(cx);
        cx.activate(true);
        app::create_new_window("My App", cx);
    });
}
```

仅修改 `INSTANCE_NAME` 只会让第二个副本拥有自己的锁，但两个副本仍会共用同一个 IPC 套接字。第一个副本运行时，第二个副本无法绑定该套接字，其 `second_instance_forwarding` 能力会处于降级状态。

## 另请参阅

- [快速入门](/zh/docs/getting-started/)：项目配置和构建步骤
- [架构](/zh/docs/architecture/)：各模块如何在应用中协作
- [路由与导航](/zh/docs/routing/)：深层链接路由的处理方式
- [Rust 单实例应用](/blog/single-instance-rust-app/)：该模式的教程解析
