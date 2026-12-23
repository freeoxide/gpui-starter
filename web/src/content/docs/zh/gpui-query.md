---
title: "gpui-query：GPUI 的异步数据获取与缓存"
label: "gpui-query"
description: "使用 gpui-query 在 GPUI 中获取、缓存和重试异步数据：use_query、变更、无限查询、缓存策略、取消与持久化。"
---

GPUI 采用同步渲染，没有内置的数据获取机制。`gpui-query` crate 为每次获取管理实体、缓存、重试、取消以及重新渲染。你只需提供键和获取器闭包。

其 API 参考了 [TanStack Query v5](https://tanstack.com/query)，并针对 GPUI 和 Rust 所有权模型进行了适配。

## Feature flags

| Feature | 提供内容 | 依赖项 |
|---------|----------|--------|
| `core` | `QueryResource`、`CachePolicy`、`RetryPolicy` 及其他状态类型 | `serde` |
| `client`（默认） | `QueryClient`，按类型分桶的全局注册表 | `core`、GPUI |
| `hook` | `use_query`、`use_mutation`、`use_infinite_query` | `client` |
| `persist` | 持久化类型与 `QueryClient::persist_with` | `client`、`hook`、`serde_json`、`thiserror` |

在 `Cargo.toml` 中启用 hooks：

```toml
[dependencies]
gpui-query = { version = "0.3", features = ["hook"] }
```

starter 通过自身的 `query` feature（包含在 `standard` 中）启用该 crate。由于 crates.io 上的 0.3.1 版本针对 gpui 0.2，而 starter 使用 gpui 0.3，根 `Cargo.toml` 将 `gpui-query` patch 到了 [hmziqagent/gpui-query](https://github.com/hmziqagent/gpui-query) 的 `fc622eb` 提交。该提交还包含 0.3.1 之后的修复。本文描述的就是该提交；基于 gpui 0.3 的应用需要相同的 patch。

可运行示例请参阅 `src/features/pages/query_playground/`。

## 快速开始

在应用初始化阶段将 `QueryClient` 注册为 GPUI 全局状态。starter 在 `src/shell/root/app_root/state.rs` 中完成此操作。

```rust
cx.set_global(QueryClient::new());
```

在组件构造函数中调用 `use_query`。它返回 `(Entity<QueryResource<T, E>>, Subscription)`。`T` 必须满足 `Clone + Send + Sync + 'static`，`E` 还需要额外满足 `Debug`。

```rust
use gpui_query::{use_query, CachePolicy, QueryOptions, QueryResource, QueryStatus};

struct UserList {
    users: gpui::Entity<QueryResource<Vec<User>, MyError>>,
    _sub: gpui::Subscription,
}

impl UserList {
    fn new(cx: &mut gpui::Context<Self>) -> Self {
        let (users, _sub) = use_query(
            QueryOptions::new("users")
                .cache_policy(CachePolicy::Ttl { ttl_ms: 60_000 }),
            |signal| async move {
                // signal.is_cancelled() lets you abort early
                let response = fetch_users().await?;
                Ok(response)
            },
            cx,
        );
        Self { users, _sub }
    }
}
```

在 `render` 中读取实体：

```rust
fn render(&mut self, _window: &mut gpui::Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
    let resource = self.users.read(cx);

    if let Some(users) = resource.data() {
        return div().children(users.iter().map(|u| div().child(u.name.clone())));
    }
    match resource.status() {
        QueryStatus::Failure => div().child(format!("Error: {:?}", resource.error())),
        QueryStatus::Cancelled => div().child("Cancelled"),
        _ => div().child("Loading..."),
    }
}
```

先检查 `data()` 可以在后台重新获取（状态为 `LoadingWithData`）时保持列表显示在屏幕上。

请将 `Subscription` 保存在字段中。丢弃它会停止观察。

获取器运行在 GPUI 的前台执行器上。请将 CPU 密集型工作移到后台任务，并在 Tokio 运行时上运行需要 Tokio 的客户端（例如 `reqwest`）。

## 变更（Mutations）

`use_mutation` 返回 `(Entity<MutationResource<V, T, E>>, Subscription)`。在事件处理器中调用 `mutate`。

```rust
use gpui_query::hook::{mutate, use_mutation};
use gpui_query::MutationResource;

struct MyView {
    create_user: gpui::Entity<MutationResource<NewUser, User, MyError>>,
    _sub: gpui::Subscription,
}

impl MyView {
    fn new(cx: &mut gpui::Context<Self>) -> Self {
        let (entity, sub) = use_mutation((), cx);
        Self { create_user: entity, _sub: sub }
    }

    fn handle_submit(&mut self, name: String, cx: &mut gpui::Context<Self>) {
        mutate(&self.create_user, NewUser { name }, |vars| async move {
            api_create_user(vars).await
        }, cx);
    }
}
```

在变更正在加载时调用 `mutate` 不会执行任何操作。

`mutate_with_callbacks` 接收由 `on_success`、`on_error` 和 `on_settled` 构建的 `MutationCallbacks`。回调仅在重试结束后的最终结果上运行一次。

## 无限查询

`use_infinite_query` 将已加载的页面存储在 `VecDeque` 中。它最多保留 `max_pages` 页（默认 50），超出限制时丢弃最旧的页面。获取器接收上一页（首次请求为 `None`），并返回 `(page, has_more)`。

```rust
use gpui_query::hook::{fetch_next_page_infinite, use_infinite_query, InfiniteQueryOptions};

let (entity, sub) = use_infinite_query(
    InfiniteQueryOptions::new("posts").max_pages(20),
    |last_page: Option<&Vec<Post>>| {
        let cursor = last_page.and_then(|page| page.last()).map(|post| post.id);
        async move { fetch_posts_page(cursor).await }
    },
    cx,
);
```

调用 `fetch_next_page_infinite(&entity, fetcher, cx)` 加载下一页。结果中的 `bool` 设置 `has_next_page`。`fetch_previous_page_infinite` 向前加载并将第一页作为游标传入。`unbounded_pages()` 移除数量限制，因此内存会随加载的每一页持续增长。

## 缓存策略

`CachePolicy` 控制何时直接返回缓存数据而不重新获取。默认值为 `Ttl { ttl_ms: 60_000 }`。

| 策略 | 行为 |
|------|------|
| `NoCache` | 始终重新获取。上一次的结果仍可在资源上读取。 |
| `Ttl { ttl_ms }` | 在 `ttl_ms` 内提供缓存数据，超时后重新获取。 |
| `StaleWhileRevalidate { ttl_ms, stale_ms }` | 在 `ttl_ms` 内提供新鲜数据；在 `ttl_ms` 到 `ttl_ms + stale_ms` 期间提供陈旧数据并在后台重新获取；之后数据过期。 |

## 重试策略

`RetryPolicy` 配置获取失败时的自动重试。

```rust
use gpui_query::RetryPolicy;

let policy = RetryPolicy::new(3)   // up to 3 retries
    .with_delay(500)               // 500 ms base delay
    .with_exponential_backoff()    // the delay doubles on each attempt
    .with_max_delay(10_000);       // cap at 10 s
```

默认值为最多 3 次重试、指数退避、1 秒基础延迟、上限 30 秒。单独使用 `RetryPolicy::new` 会采用固定延迟，因此需要调用 `with_exponential_backoff()` 启用退避。变更默认不重试。

## 请求策略

`RequestPolicy` 控制同一键的并发获取如何交互。

- **`LatestWins`**（默认）：新请求会取消正在进行的请求，被替换请求的信号会被标记为已取消。
- **`IgnoreWhileLoading`**：已有请求处于活动状态时丢弃新请求，适合防止表单重复提交。

## 查询键

`QueryKey` 是一组字符串片段，类似 TanStack 的 `["users", "42"]`。克隆共享同一份分配，且实现了 `Serialize` 和 `Deserialize`。

```rust
use gpui_query::QueryKey;

let key = QueryKey::from(["users", "42", "posts"]);
assert!(key.starts_with(&QueryKey::from(["users"])));
```

## 失效与缓存控制

`QueryClient` 提供了 TanStack 客户端 API 中的批量操作。`QueryKeyFilter` 有三个变体：`Exact(&key)`、`Prefix(&key)` 和 `All`。

```rust
use gpui_query::{QueryClient, QueryKey, QueryKeyFilter};

cx.update_global::<QueryClient, _>(|client, cx| {
    // Invalidate every query whose key starts with "users"
    client.invalidate_queries(&QueryKeyFilter::Prefix(&QueryKey::from("users")), cx);

    // Cancel in-flight requests under "temp"
    client.cancel_queries(&QueryKeyFilter::Prefix(&QueryKey::from("temp")), cx);

    // Reset every query to Idle and clear its data
    client.reset_queries(&QueryKeyFilter::All, cx);

    // The data type and error type must be given explicitly
    let users = client.get_query_data::<Vec<User>, MyError>(&QueryKey::from("users"), cx);
    // Replaces the data. Status and timestamp stay as they were.
    client.set_query_data::<Vec<User>, MyError>("users", my_users, cx);

    // Remove unused resources past their GC time
    client.gc(cx);
});
```

## 协作式取消

`use_query` 的每个获取器都会收到一个 `QuerySignal`（共享原子标志）。当 `LatestWins` 替换请求时，旧信号会被取消。请在耗时获取器中检查该信号并提前返回。

```rust
let (entity, sub) = use_query(
    QueryOptions::new("search"),
    |signal| async move {
        let chunk = fetch_chunk().await;
        if signal.is_cancelled() {
            return Err(MyError::Cancelled);
        }
        // continue...
        Ok(data)
    },
    cx,
);
```

## 命令式获取

对于组件外部的一次性获取（例如启动时工作），请使用 `prepare_fetch_query`。当请求策略丢弃请求时它返回 `None`，否则由调用方执行获取器并完成请求。

```rust
let prepared = cx.update_global::<QueryClient, _>(|client, cx| {
    client.prepare_fetch_query::<UserData, MyError>(QueryKey::from(["user", "42"]), cx)
});

if let Some(prepared) = prepared {
    let signal = prepared.signal.clone();
    cx.spawn(async move |_this, cx| {
        let data = fetch_user(42, signal).await;
        cx.update(|cx| match data {
            Ok(data) => prepared.complete_success(data, cx),
            Err(err) => prepared.complete_failure(err, cx),
        })
    })
    .detach();
}
```

`prepare_prefetch_query(key, cache_policy, request_policy, cx)` 的工作方式相同，但在命中新鲜缓存时返回 `None`。后续使用相同键的 `use_query` 会直接读取预取的数据。

## 持久化

使用 `persist` feature 构建。有两条路径：

- `QueryClient::persist_with` 驱动一个 `Persister`，即基于 `PersistSnapshot` 的异步 `load`/`save` 对。它会在防抖后保存变更的值。使用 `register_serializer::<T, E>` 和 `register_deserializer::<T, E>` 为每种数据类型注册序列化器和反序列化器。只有注册了序列化器的 `Success` 资源会被保存。
- `QueryClient::persist` 和 `QueryClient::restore` 使用 `QueryPersister`。它们仅存储条目元数据（键、类型 ID 和种类），不保存值。恢复数据由调用方负责，需要为每个条目调用 `set_query_data`。

## 配置参考

| 选项 | 默认值 | 设置方式 |
|------|--------|----------|
| 缓存策略 | `Ttl { ttl_ms: 60_000 }` | `QueryOptions::cache_policy` |
| 请求策略 | `LatestWins` | `QueryOptions::request_policy` |
| 查询重试 | 3 次重试、指数退避、1 秒基础延迟、30 秒上限 | `QueryOptions::retry_policy` |
| 变更重试 | 不重试 | `MutationOptions::retry_policy` |
| GC 时间 | 300,000 ms（5 分钟） | `QueryClient::with_gc_time` |
| 最大页数 | 50 | `InfiniteQueryOptions::max_pages` |

GC 绝不会移除正在加载的资源。空闲、失败和已取消的资源在超过 GC 时间后被移除，成功的资源在超过两倍 GC 时间后被移除。

GC 时间只能在客户端上设置。低于 1,000 ms 的值在执行 GC 时会被提升到 1,000 ms。设为 `0` 会关闭自动清扫，但 `client.gc(cx)` 仍然有效。

以下选项会被存储但不会生效：选项结构体上的 `gc_time`、`keep_previous`、`refetch_on_window_focus` 和 `refetch_on_reconnect`。窗口聚焦与重连时的重新获取尚未实现。

## 下一步

- [架构](/zh/docs/architecture/)：了解实体、全局状态和订阅在 GPUI 中的工作方式
- [测试](/zh/docs/testing/)：为使用查询 hooks 的组件编写测试
- [GPUI 入门](/blog/getting-started-with-gpui/)：框架基础知识
- [使用 Rust 和 GPUI 构建桌面应用](/blog/building-desktop-apps-rust-gpui/)：更完整的项目实战
