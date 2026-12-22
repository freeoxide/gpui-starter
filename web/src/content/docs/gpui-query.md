---
title: "gpui-query: async data fetching and caching for GPUI"
label: gpui-query
description: "Fetch, cache and retry async data in GPUI with gpui-query: use_query, mutations, infinite queries, cache policies, cancellation and persistence."
---

GPUI renders synchronously and has no built-in data fetching. The `gpui-query` crate manages the entity, cache, retries, cancellation, and re-rendering for each fetch. You supply a key and a fetcher closure.

The API follows [TanStack Query v5](https://tanstack.com/query), adapted to GPUI and Rust ownership.

## Feature flags

| Feature | Provides | Depends on |
|---------|----------|------------|
| `core` | `QueryResource`, `CachePolicy`, `RetryPolicy`, and the other state types | `serde` |
| `client` (default) | `QueryClient`, a global registry with type-partitioned buckets | `core`, GPUI |
| `hook` | `use_query`, `use_mutation`, `use_infinite_query` | `client` |
| `persist` | Persistence types and `QueryClient::persist_with` | `client`, `hook`, `serde_json`, `thiserror` |

Enable the hooks in your `Cargo.toml`:

```toml
[dependencies]
gpui-query = { version = "0.3", features = ["hook"] }
```

The starter enables the crate through its `query` feature, which `standard` includes. The crates.io release (0.3.1) targets gpui 0.2 and the starter uses gpui 0.3, so the root `Cargo.toml` patches `gpui-query` to rev `fc622eb` of [hmziqagent/gpui-query](https://github.com/hmziqagent/gpui-query). That revision also contains fixes made after 0.3.1. This page describes that revision. An app on gpui 0.3 needs the same patch.

For working code, see `src/features/pages/query_playground/`.

## Quick start

Register `QueryClient` as a GPUI global during app setup. The starter does this in `src/shell/root/app_root/state.rs`.

```rust
cx.set_global(QueryClient::new());
```

Call `use_query` in the component's constructor. It returns `(Entity<QueryResource<T, E>>, Subscription)`. `T` must be `Clone + Send + Sync + 'static`. `E` needs the same bounds plus `Debug`.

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

Read the entity in `render`:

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

Checking `data()` first keeps the list on screen during a background refetch, when the status is `LoadingWithData`.

Keep the `Subscription` in a field. Dropping it stops observation.

Fetchers run on GPUI's foreground executor. Move CPU-heavy work to a background task, and run clients that need Tokio, such as `reqwest`, on a Tokio runtime.

## Mutations

`use_mutation` returns `(Entity<MutationResource<V, T, E>>, Subscription)`. Call `mutate` from an event handler.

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

Calling `mutate` while the mutation is loading does nothing.

`mutate_with_callbacks` takes a `MutationCallbacks` built from `on_success`, `on_error`, and `on_settled`. The callbacks run once, on the final outcome after retries.

## Infinite queries

`use_infinite_query` stores loaded pages in a `VecDeque`. It keeps at most `max_pages` pages (default 50) and drops the oldest one past that limit. The fetcher receives the last loaded page, or `None` for the first request, and returns `(page, has_more)`.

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

Call `fetch_next_page_infinite(&entity, fetcher, cx)` to load the next page. The `bool` in the result sets `has_next_page`. `fetch_previous_page_infinite` loads backward and passes the first page as the cursor. `unbounded_pages()` removes the limit, so memory grows with every page loaded.

## Cache policies

`CachePolicy` controls when cached data is served without a refetch. The default is `Ttl { ttl_ms: 60_000 }`.

| Policy | Behavior |
|--------|----------|
| `NoCache` | Always fetch. The last result stays readable on the resource. |
| `Ttl { ttl_ms }` | Serve cached data for `ttl_ms`. Refetch after that. |
| `StaleWhileRevalidate { ttl_ms, stale_ms }` | Serve fresh data for `ttl_ms`. From `ttl_ms` to `ttl_ms + stale_ms`, serve stale data and refetch in the background. After that, the data is expired. |

## Retry policy

`RetryPolicy` configures automatic retries on fetch failure.

```rust
use gpui_query::RetryPolicy;

let policy = RetryPolicy::new(3)   // up to 3 retries
    .with_delay(500)               // 500 ms base delay
    .with_exponential_backoff()    // the delay doubles on each attempt
    .with_max_delay(10_000);       // cap at 10 s
```

The default is 3 retries with exponential backoff, a 1-second base delay, and a 30-second cap. `RetryPolicy::new` alone uses a fixed delay, so call `with_exponential_backoff()` to back off. Mutations do not retry by default.

## Request policy

`RequestPolicy` controls how concurrent fetches for one key interact.

- **`LatestWins`** (default): A new request cancels the in-flight one. The replaced request's signal is cancelled.
- **`IgnoreWhileLoading`**: New requests are dropped while one is active. Useful for preventing duplicate form submissions.

## Query keys

`QueryKey` is a list of string segments, like TanStack's `["users", "42"]`. Clones share one allocation, and keys implement `Serialize` and `Deserialize`.

```rust
use gpui_query::QueryKey;

let key = QueryKey::from(["users", "42", "posts"]);
assert!(key.starts_with(&QueryKey::from(["users"])));
```

## Invalidation and cache control

`QueryClient` has the bulk operations from TanStack's client API. `QueryKeyFilter` has three variants: `Exact(&key)`, `Prefix(&key)`, and `All`.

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

## Cooperative cancellation

Every fetcher from `use_query` receives a `QuerySignal`, a shared atomic flag. When `LatestWins` replaces a request, the old signal is cancelled. Check the signal in long fetchers and return early.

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

## Imperative fetching

For a one-shot fetch outside a component, such as startup work, use `prepare_fetch_query`. It returns `None` when the request policy drops the request. Otherwise the caller runs the fetcher and completes the request.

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

`prepare_prefetch_query(key, cache_policy, request_policy, cx)` works the same way, but returns `None` on a fresh cache hit. A later `use_query` with the same key reads the prefetched data.

## Persistence

Build with the `persist` feature. There are two paths:

- `QueryClient::persist_with` drives a `Persister`, an async `load`/`save` pair over a `PersistSnapshot`. It saves changed values after a debounce. Register a serializer and a deserializer for each data type with `register_serializer::<T, E>` and `register_deserializer::<T, E>`. Only `Success` resources with a registered serializer are saved.
- `QueryClient::persist` and `QueryClient::restore` use `QueryPersister`. They store only entry metadata (key, type id, and kind), not the values. Restoring data from them is up to the caller, who calls `set_query_data` for each entry.

## Configuration reference

| Option | Default | Set with |
|--------|---------|----------|
| Cache policy | `Ttl { ttl_ms: 60_000 }` | `QueryOptions::cache_policy` |
| Request policy | `LatestWins` | `QueryOptions::request_policy` |
| Query retries | 3 retries, exponential backoff, 1 s base, 30 s cap | `QueryOptions::retry_policy` |
| Mutation retries | No retries | `MutationOptions::retry_policy` |
| GC time | 300,000 ms (5 minutes) | `QueryClient::with_gc_time` |
| Max pages | 50 | `InfiniteQueryOptions::max_pages` |

GC never removes a loading resource. Idle, failed and cancelled resources are removed after the GC time, and successful ones after twice the GC time.

GC time is set on the client only. Values below 1,000 ms are raised to 1,000 ms during GC. A value of `0` turns off the automatic sweep, but `client.gc(cx)` still runs.

These options are stored but have no effect: `gc_time` on the option structs, `keep_previous`, `refetch_on_window_focus`, and `refetch_on_reconnect`. Window-focus and reconnect refetching are not implemented.

## Next steps

- [Architecture](/docs/architecture/) for how entities, globals, and subscriptions work in GPUI
- [Testing](/docs/testing/) for writing tests against components that use query hooks
- [Getting started with GPUI](/blog/getting-started-with-gpui/) for framework fundamentals
- [Building desktop apps with Rust and GPUI](/blog/building-desktop-apps-rust-gpui/) for a broader project walkthrough
