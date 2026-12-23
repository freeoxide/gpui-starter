---
title: "GPUI 应用架构：状态、任务与所有权"
label: 架构
description: "Rust GPUI 应用的架构规则：实体所有权、全局状态、异步任务、取消机制、SQLite 持久化与密钥管理，附 gpui-starter 示例。"
---

本页列出了 gpui-starter 遵循的架构规则以及最容易引发 bug 的 GPUI API 细节。每节给出规则和简短示例。项目布局请参阅[入门指南](/zh/docs/getting-started/)。API 细节已对照 `Cargo.toml` 中固定的 `gpui` 0.3.0 版本核验。不带文件路径的代码片段采用虚构类型名展示通用模式。

## 源码分层

`src/` 下的每个目录都是一个分层，从低到高依次为：`foundation`、`runtime`、`platform`、`ui`、`persistence`、`state`、`services`、`features`、`gallery`、`shell`、`app`。文件只能从本层及更低层导入。任何层都可以导入 `shell::page` 和 `shell::route`。

当低层需要调用高层时，请在 `src/app/init.rs` 启动阶段注册处理器，就像 `commands::set_handler` 的做法。`tests/architecture.rs` 会检查导入关系，`src/CONTEXT.md` 描述了每一层。

## GPUI API 要点

### Global trait 约束

```rust
pub trait Global: 'static {}
```

全局状态不要求实现 `Send` 或 `Sync`。`set_global` 会替换全局状态，`remove_global` 会移除它，因此全局状态可能在应用退出前就已不存在。当它可能缺失时请使用 `try_global`：`global` 和 `remove_global` 会触发 panic。

### Subscription::detach()

`detach()` 会消费 `Subscription` 并返回 `()`，因此之后无法再保存该句柄：

```rust
// WRONG: detach() returns (), not Subscription
let s: Subscription = cx.subscribe(&entity, handler).detach();

// CORRECT: store the handle to cancel later; dropping it cancels
self.subs.push(cx.subscribe(&entity, handler));

// CORRECT: detach if the subscription should live as long as the entities
cx.subscribe(&entity, handler).detach();
```

### observe_global 的约束随调用位置而异

| 方法 | 对 `G` 的约束 |
|--------|--------------|
| `App::observe_global::<G>` | `G: Global` |
| `Context<T>::observe_global::<G>` | `G: 'static` |

### 在异步任务中使用 WeakEntity

在生命周期可能超过实体的异步闭包中，请使用 `WeakEntity<T>`。长时间运行的任务如果持有强引用 `Entity<T>`，会在窗口关闭后仍阻止实体被释放。请参阅[可失败的异步更新](#fallible-async)。

## 状态分层

| 层级 | 变更频率 | 机制 | 示例 |
|------|-------|-----------|----------|
| Hot | 高频、屏幕上可见 | 窗口持有的 `Entity<T>` | 当前编辑器草稿、进行中的请求状态、列表选中行 |
| Warm | 中频、条目较多 | 以强类型 ID 为键的普通值 | 条目目录、索引行、环境元数据 |
| Cold | 体积大或已归档 | 磁盘持久化存储 | 日志、导出历史、大型载荷 |

只为用户正在编辑的条目创建 `Entity<T>`，其余全部保存为以 ID 为键的普通值。这样可以限制实体数量及其伴随的订阅数量。

## 所有权策略

不要将 `Vec<Entity<Item>>` 作为目录或列表的主存储。每个实体都会带来各自的订阅和观察者。

gpui-starter 对页面也采用同样的划分方式。`AppRoot::new` 在启动时为每个页面构建一个视图，并存储在 `HashMap<Page, AnyView>` 中（`src/shell/root/app_root/state.rs`）。`Page` 枚举本身只是普通值。

## 内存预算

为所有可能增长的缓冲区设置明确上限：响应体、流缓冲区和历史记录列表。图像编辑器的撤销历史同时限制了条目数量和像素内存（`src/features/pages/image_editor/history.rs`）：

```rust
pub(crate) const HISTORY_ENTRY_LIMIT: usize = 40;
pub(crate) const HISTORY_PIXEL_BUDGET: usize = 256 * 1024 * 1024;
```

缓冲区达到上限时，丢弃最旧的条目或在内存中仅保留预览，并告知用户数据已被截断。

## 流式处理与背压

在高吞吐量场景下，不要为每条消息都调用 `cx.notify()`，这会导致每条消息都调度一次渲染。

```rust
// WRONG: one notify per message
while let Ok(msg) = rx.recv_async().await {
    weak.update(cx, |this, cx| {
        this.buffer.push(msg);
        cx.notify();
    }).ok();
}

// CORRECT: take everything queued, then notify once
while let Ok(msg) = rx.recv_async().await {
    let mut batch = vec![msg];
    while let Ok(next) = rx.try_recv() {
        batch.push(next);
    }
    let updated = weak.update(cx, |this, cx| {
        this.buffer.extend(batch);
        cx.notify();
    });
    if updated.is_err() {
        break; // entity dropped
    }
}
```

在网络读取器与 UI 任务之间使用有界通道。`src/services/streaming.rs` 使用容量为 1024 的 `flume` 通道。当有界缓冲区溢出时，丢弃最旧的可见消息、统计丢弃数量，并保持 UI 响应。[性能指南](/zh/docs/performance/)从渲染侧讲解了同样的模式。

## 取消模型

每个进行中的操作都需要：

1. **操作 ID**：让延迟返回的响应能够识别并丢弃过期结果。
2. **任务句柄**：保存在所属实体上，丢弃句柄即取消任务。
3. **协议级取消**：能传递到网络层的中止句柄或令牌。
4. **互斥的生命周期状态**：例如 `Sending`、`Waiting`、`Completed` 和 `Cancelled`。

检查操作 ID 以识别过期结果。`weak` 是 `WeakEntity`，其 `update` 返回 `Result`：

```rust
while let Some(event) = rx.recv().await {
    if weak.update(cx, |this, cx| {
        if this.active_op_id != operation_id { return; } // stale: discard
        this.process(event, cx);
    }).is_err() {
        break; // entity dropped
    }
}
```

`weak.update()` 或 `weak.upgrade()` 成功仅证明实体仍然存在。实体的生命周期可能长于正在其中运行的操作，因此必须比对操作 ID。

## 任务生命周期

每个 `Task<T>` 都必须有所有者。丢弃任务会立即取消它。

```rust
struct MyView {
    inflight: Option<Task<()>>, // assigning a new task cancels the previous one
}

fn start(&mut self, cx: &mut Context<Self>) {
    // Owned by the view: stored, so it runs until replaced or the view is dropped
    self.inflight = Some(cx.spawn(async move |this, cx| { /* ... */ }));

    // Fire and forget
    cx.spawn(async move |this, cx| { /* ... */ }).detach();
}
```

`Context<T>::spawn` 接收一个带有 `WeakEntity<T>` 和 `&mut AsyncApp` 参数的异步闭包。保存在局部变量中的任务会在函数返回时被取消。如果没有实体拥有该任务，请调用 `.detach()`。请参阅[性能指南中的模式 7](/zh/docs/performance/#pattern-7-explicit-async-task-lifecycle)。

## 数据持久化

对结构化数据使用开启 WAL 模式的 SQLite。存储后端在打开数据库时会进行设置（`src/services/storage/runtime.rs`）：

```rust
conn.execute_batch("PRAGMA journal_mode = WAL;\nPRAGMA busy_timeout = 5000;")?;
```

SQLite 后端通过 `storage-sqlite` 特性编译，默认构建已包含该特性。未启用时，存储会使用 `src/services/storage/memory.rs` 中的内存后端，内容在退出后丢失。设置与业务数据分离：在所有原生构建中，`src/state/config_store.rs` 中的 `AppConfig` 都保存到 `state.json`。模式变更通过 `src/persistence/sqlite/db_migrations.rs` 中的迁移完成。

不要将大型载荷存入 SQLite 行，请将其写入文件并在数据库中通过 ID 引用。

## 可失败的异步更新

异步任务可能在对应的窗口或实体销毁后才完成。这是正常的关闭路径，而不是错误。`WeakEntity::update` 为此返回 `Result`，而 `AsyncApp::update` 直接返回闭包的值。

```rust
cx.spawn(async move |this, cx| {
    let result = do_work().await;
    // Err means the entity is gone: ignore it, do not unwrap
    let _ = this.update(cx, |state, cx| state.on_result(result, cx));
})
.detach();
```

不要对这些更新调用 `.unwrap()` 或 `.expect()`。`crates/gpui-auth/src/controller.rs` 改为以 debug 级别记录错误。

## 密钥管理

密钥绝不能写入 SQLite 或任何其他文件。请通过 `secure_storage` 将其存入操作系统密钥环。认证令牌存储采用如下方式写入 JSON（`src/services/auth.rs`）：

```rust
crate::services::secure_storage::set_secret_blocking(KEYRING_SERVICE, provider_id, &json)
```

密钥环后端由 Cargo 特性决定：`apple-native`（macOS）、`windows-native`（Windows Credential Manager）和 `linux-native`（Linux）。在 Linux 上，`linux-native` 使用 kernel keyutils，`keyring` crate 文档说明它在重启后会被清空。需要跨重启保存的密钥应使用其他后端，例如 `linux-native-sync-persistent`，它还需要运行中的 Secret Service 守护进程。`secure_storage::initialize` 在启动时探测密钥环并将结果上报为能力项。

导出和导入流程必须对密钥脱敏，或要求显式重新绑定。绝不要打印密钥值。完整配置请参阅[安全存储文档](/zh/docs/secure-storage/)。

## 虚拟化

大型列表必须使用虚拟化，只渲染可见行。渲染成本随条目数量增长，因此滚动和选择会随着列表变大而变慢。这适用于历史记录、活动列表、大型树以及流或消息查看器。`src/ui/widgets/virtual_list.rs` 封装了 gpui-component 的 `v_virtual_list`。请使用预期最大规模的数据集进行测试。

## 实体重入

不要在实体的更新闭包内部再次更新同一个实体。GPUI 会触发 panic：`cannot update <type> while it is already being updated`。

```rust
// WRONG: nested update of the same entity panics
entity.update(cx, |this, cx| {
    this.helper(cx); // if helper calls entity.update() on this entity, it panics
});

// CORRECT: change state, then notify
entity.update(cx, |this, cx| {
    this.state = next_state;
    cx.notify();
});
```

请为重入和生命周期竞态添加回归测试。[测试指南](/zh/docs/testing/)展示了如何使用 `#[gpui_kit::test]` 编写确定性的实体测试。

## 渲染纯度

`render()` 不得调用 `entity.update()`、`cx.notify()`、`cx.subscribe()`、`cx.observe()` 或 `cx.spawn()`。视具体调用而定，GPUI 会在每次渲染时重复工作、触发另一次渲染或丢弃帧请求。请将这些逻辑移至事件处理器或生成的任务中。请参阅[性能指南检查清单](/zh/docs/performance/#checklist)。

## 验收检查清单

发布新的视图或订阅者之前：

- [ ] 不使用 `Vec<Entity<_>>` 作为目录或列表的主存储
- [ ] 每个可能增长的缓冲区都有上限
- [ ] 高吞吐量流按批次通知一次，而非每条消息通知一次
- [ ] 每个操作都有 ID、保存的 `Task` 句柄以及互斥的状态
- [ ] 异步更新实体、窗口或应用后不使用 `.unwrap()` 或 `.expect()`
- [ ] 密钥存放在密钥环中；数据库中不包含任何密钥值
- [ ] 大型列表使用虚拟化，并在目标规模下有对应测试
- [ ] 不存在对同一实体的嵌套可变更新
- [ ] `render()` 不更新状态、不通知、不订阅、不生成任务
