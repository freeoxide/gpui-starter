---
title: "Async data fetching in GPUI with gpui-query"
description: "Fetch, cache, retry, and mutate async data in Rust GPUI apps with gpui-query: use_query, CachePolicy, RetryPolicy, infinite queries, cancellation, and persistence."
date: 2026-12-16
tags: [Rust, GPUI, gpui-query, async, tutorial]
draft: false
---

GPUI renders synchronously and has no built-in data-fetching layer. Without one, each view ends up spawning tasks and tracking loading flags, staleness, and cancellation on its own. `gpui-query` wraps that state on top of GPUI entities and subscriptions using a model adapted from [TanStack Query v5](https://tanstack.com/query).

The examples below match how [gpui-starter](https://github.com/freeoxide/gpui-starter) wires the crate in `src/features/pages/query_playground/`.

## Feature flags and setup

`gpui-query` has four Cargo features:

| Feature | Provides |
|---------|----------|
| `core` | `QueryResource`, `CachePolicy`, `RetryPolicy`, and state types |
| `client` (default) | `QueryClient` global registry with type-partitioned buckets |
| `hook` | `use_query`, `use_mutation`, `use_infinite_query` |
| `persist` | Persistence types and `QueryClient::persist_with` |

Enable the hooks in `Cargo.toml`:

```toml
[dependencies]
gpui-query = { version = "0.3", features = ["hook"] }
```

In gpui-starter, the `query` feature turns on the crate and is included in `standard`. Crates.io `0.3.1` targets gpui 0.2. Since the starter builds on gpui 0.3, the root `Cargo.toml` patches `gpui-query` to revision `fc622eb` of `hmziqagent/gpui-query`.

## Register `QueryClient` as a global

Cached resources live in a single `QueryClient` stored as a GPUI global. Register it during app setup. In gpui-starter, `AppRoot::new` in `src/shell/root/app_root/state.rs` does this once:

```rust
#[cfg(feature = "gpui-query")]
if !cx.has_global::<gpui_query::client::QueryClient>() {
    cx.set_global(gpui_query::client::QueryClient::new());
}
```

## Fetch and render with `use_query`

Call `use_query` in a view's constructor. It returns `(Entity<QueryResource<T, E>>, Subscription)`. The data type `T` must be `Clone + Send + Sync + 'static`, and the error type `E` adds `Debug`.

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
                if signal.is_cancelled() {
                    return Err(MyError::Cancelled);
                }
                fetch_users().await
            },
            cx,
        );
        Self { users, _sub }
    }
}
```

Hold onto the returned `Subscription` in a field on the view. Dropping it stops observation, so the view will not re-render on updates.

In `render`, check `resource.data()` before matching on `resource.status()`:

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

During a background refetch, the status is `LoadingWithData`. Checking `data()` first keeps the previous list on screen so it does not flash a loading placeholder on every refresh.

## Cache, retry, and concurrency policies

`CachePolicy` controls when cached values are served without starting a new request. The default is `Ttl { ttl_ms: 60_000 }`.

| Policy | Behavior |
|--------|----------|
| `NoCache` | Always fetch, keeping the previous result readable on the resource |
| `Ttl { ttl_ms }` | Serve cached data for `ttl_ms`, then refetch |
| `StaleWhileRevalidate { ttl_ms, stale_ms }` | Serve fresh data for `ttl_ms`, serve stale data and refetch in the background until `ttl_ms + stale_ms`, then expire |

`RetryPolicy` handles transient failures:

```rust
use gpui_query::RetryPolicy;

let policy = RetryPolicy::new(3)
    .with_delay(500)
    .with_exponential_backoff()
    .with_max_delay(10_000);
```

The default is 3 retries with exponential backoff, a 1-second base delay, and a 30-second cap. Calling `RetryPolicy::new` without `with_exponential_backoff()` uses a fixed delay. In `src/features/pages/query_playground/queries/actions.rs`, the manual helper `fetch_query` applies retries, and `fetch_query_with_signal` runs once without retrying.

`RequestPolicy` controls overlapping requests for the same key. The default `LatestWins` cancels the in-flight request's `QuerySignal` when a newer one starts. `IgnoreWhileLoading` drops new requests until the active one finishes, stopping duplicate submissions.

## Mutations and infinite queries

`use_mutation` returns `(Entity<MutationResource<V, T, E>>, Subscription)`. Mutations do not retry by default, and calling `mutate` while a mutation is already loading does nothing:

```rust
use gpui_query::hook::{mutate, use_mutation};
use gpui_query::MutationResource;

fn handle_submit(&mut self, name: String, cx: &mut gpui::Context<Self>) {
    mutate(&self.create_user, NewUser { name }, |vars| async move {
        api_create_user(vars).await
    }, cx);
}
```

Use `mutate_with_callbacks` when you need `on_success`, `on_error`, or `on_settled` handlers. They run once on the final outcome after retries.

For paginated feeds, `use_infinite_query` keeps pages in a `VecDeque`. By default it caps at 50 pages and drops the oldest past that limit, or you can call `unbounded_pages()` to remove the cap. Your fetcher gets the last loaded page, or `None` on the first request, and returns `(page, has_more)`. Trigger more pages with `fetch_next_page_infinite` or `fetch_previous_page_infinite`. The playground sets `InfiniteQueryOptions::new("playground::infinite").max_pages(3)` in `src/features/pages/query_playground/queries/init.rs`.

## Cancellation and persistence

Every `use_query` fetcher gets a `QuerySignal`, which is a shared atomic flag. Check `signal.is_cancelled()` between async steps or loops to exit early when `LatestWins` or `client.cancel_queries` cancels the request.

With the `persist` feature on, `QueryClient::persist_with` drives a `Persister` with debounced writes. A `Persister` is an async `load` and `save` pair over a `PersistSnapshot`. Register each type with `register_serializer::<T, E>` and `register_deserializer::<T, E>`. Only `Success` resources with a registered serializer are saved. The lower-level `QueryClient::persist` and `restore` pair uses `QueryPersister` and stores metadata only, so your code restores values via `set_query_data`.

## Do not block GPUI's foreground executor

Fetchers run on GPUI's foreground executor, which shares the UI thread. Heavy parsing or synchronous work inside a fetcher stalls rendering and input. Move CPU-bound work onto `cx.background_executor()`, like the playground does in `src/features/pages/query_playground/queries/`.

HTTP clients that need Tokio, such as `reqwest`, cannot run directly on GPUI's executor either. Dispatch those calls onto a Tokio runtime and await the result back into the fetcher. [Async patterns in Rust desktop apps](/blog/rust-desktop-async-patterns/) and [integrating reqwest](/blog/integrating-reqwest-rust-http/) cover the runtime bridge.

## Further reading

- [gpui-query reference](/docs/gpui-query/) for `QueryKeyFilter`, invalidation, imperative `prepare_fetch_query`, and GC defaults
- [Architecture](/docs/architecture/) for how globals, entities, and subscriptions fit together in gpui-starter
- [Testing GPUI applications](/docs/testing/) for testing components that use query hooks
