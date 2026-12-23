---
title: "使用 Socket.IO 和 GPUI 的 Rust 实时协作"
label: 实时协作
description: "运行 gpui-starter 共享画布示例：基于 socketioxide 的 Socket.IO 中继服务、rust_socketio 客户端，以及用于生产环境时需要改动的部分。"
---

gpui-starter 包含一个可运行的实时协作示例：Shared Canvas 页面，它通过 Socket.IO 同步图形和光标。模板没有通用的 WebSocket 客户端，也没有名为 `websocket` 的 Cargo feature。若要添加自己的实时连接，可从下方列出的代码开始。

| 路径 | 用途 |
|------|------|
| `demo/collab-protocol` | 客户端与服务端共享的协议类型和画板模型 |
| `demo/collab-server` | 基于 `socketioxide` 和 `axum` 构建的 Socket.IO 中继服务 |
| `src/features/pages/multiuser_canvas/` | Shared Canvas 页面。`net.rs` 中包含 `rust_socketio` 客户端。 |

## 运行共享画布

该页面需要 `collab-canvas` feature。`full` 包含它，而默认的 `standard` 不包含。如果使用自定义 feature 集合，还需同时启用其依赖的 `canvas`。

在仓库根目录启动中继服务：

```bash
cargo run -p collab-server
```

在第二个终端中启动应用：

```bash
cargo run --features full
```

在侧边栏中打开 Shared Canvas。页面默认以模拟对端用户的演示模式启动。点击连接即可切换到位于 `http://127.0.0.1:3001` 的中继服务。实时连接仅在原生端可用，Web 构建会保持在演示模式。

如果无法访问中继服务，页面会以最长 5 秒的间隔持续重试，不会自动回退到演示模式。使用演示模式开关可以切换回去。

## 中继服务工作原理

中继服务会向每个新加入的对端发送画板快照，随后将画板操作和光标更新转发给其他对端。画板状态保存在内存中，服务停止后会丢失。`GET /healthz` 返回 `ok`。

| 变量 | 默认值 | 用途 |
|------|--------|------|
| `COLLAB_HOST` | `127.0.0.1` | 绑定地址 |
| `COLLAB_PORT` | `3001` | 绑定端口 |

中继服务没有身份验证。使用 `COLLAB_HOST=0.0.0.0` 时，任何能访问该端口的人都可以加入画板。在对外暴露之前，请添加身份验证和 TLS。

## 客户端如何连接

`net.rs` 在名为 `collab-socket` 的独立线程上运行 Socket.IO 客户端，并带有独立的 Tokio 运行时。事件通过 `flume` 通道发送到页面，因此网络代码不会在 UI 线程上运行。`rust_socketio` 会在连接断开后自动重连，但不会重试失败的首次连接，这部分由 `net.rs` 中的 `connect_with_retry` 处理。

## 在生成的项目中使用

选择 `collab-canvas` 模块时，[项目生成器](/zh/docs/cli/)会复制两个 `demo/` crate。

## 测试

```bash
cargo test -p collab-protocol
cargo test -p collab-server
```

`collab-protocol` 的测试涵盖协议格式往返转换和画板状态收敛。

## 相关文档

- [架构](/zh/docs/architecture/)：后台线程与服务的位置
- [gpui-query](/zh/docs/gpui-query/)：带缓存的请求与响应数据获取
