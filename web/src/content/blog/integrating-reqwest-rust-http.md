---
title: "HTTP requests in Rust desktop apps with reqwest"
description: "Use reqwest in a Rust desktop app: share one client, run requests on Tokio from GPUI, handle status errors, retry safely, and stream large downloads."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, HTTP, reqwest]
draft: false
---

To make HTTP requests from a Rust desktop app, create one `reqwest::Client`, run its requests on a Tokio runtime, and send the result back to the UI thread. In a GPUI app this step is required: GPUI has its own executor, and reqwest's async client needs Tokio.

GPUI Starter already has the runtime and client in `src/services/tokio_runtime.rs`.

## Dependencies

GPUI Starter uses reqwest 0.12 with rustls:

```toml
[dependencies]
reqwest = { version = "0.12.24", default-features = false, features = [
    "cookies", "json", "multipart", "rustls-tls", "stream",
] }
serde = { version = "1", features = ["derive"] }
tokio = { version = "1", features = ["rt-multi-thread"] }
```

In [reqwest 0.13](https://seanmonstar.com/blog/reqwest-v013-rustls-default/), rustls is the default, the feature is named `rustls`, and `query` and `form` became opt-in features. Code from older posts may need those changes.

## Share one client

A `Client` holds the connection pool, TLS setup and cookie store. Cloning it is cheap and shares the pool. Creating one per request throws the pool away and repeats the TLS handshake.

The template's client has a 15-second timeout, stores cookies and does not follow redirects:

```rust
let http_client = reqwest::Client::builder()
    .timeout(std::time::Duration::from_secs(15))
    .cookie_store(true)
    .redirect(reqwest::redirect::Policy::none())
    .build()
    .expect("failed to build reqwest client");
```

Because redirects are off, a 301 or 302 comes back as an ordinary response. If an API you call redirects, build a separate client with a policy for it. reqwest has no overall timeout by default, so always set one.

## Fetch typed JSON

`send()` succeeds for any HTTP status, including 404 and 500. Call `error_for_status()` before you parse:

```rust
#[derive(serde::Deserialize)]
struct Project {
    id: u64,
    name: String,
}

async fn fetch_projects(
    client: &reqwest::Client,
    base_url: &str,
) -> Result<Vec<Project>, reqwest::Error> {
    client
        .get(format!("{base_url}/projects"))
        .query(&[("limit", "50")])
        .send()
        .await?
        .error_for_status()?
        .json()
        .await
}
```

`error_for_status()` does not turn a redirect into an error. With redirects off, the JSON step fails instead. It also discards the response body, so check `status()` yourself if the API explains errors in the body.

Tell the user what they can act on. `error.is_timeout()`, `error.is_connect()`, `error.is_decode()` and `error.status()` separate the common cases.

## Call it from a GPUI view

Spawn the request on Tokio, wait for its handle in a GPUI task, then update the view:

```rust
use crate::services::tokio_runtime::runtime_and_client;

fn refresh(&mut self, cx: &mut Context<Self>) {
    let Some((runtime, client)) = runtime_and_client(cx) else {
        self.error = Some("HTTP runtime is not available".into());
        return;
    };
    let base_url = self.base_url.clone();

    self.request = Some(cx.spawn(async move |this, cx| {
        let result = runtime
            .spawn(async move { fetch_projects(&client, &base_url).await })
            .await;
        this.update(cx, |this, cx| {
            match result {
                Ok(Ok(projects)) => this.projects = projects,
                Ok(Err(error)) => this.error = Some(error.to_string()),
                Err(error) => this.error = Some(format!("request task failed: {error}")),
            }
            cx.notify();
        })
        .ok();
    }));
}
```

`request` is an `Option<Task<()>>` field. A second refresh replaces the first task, so an old response cannot overwrite a new one. The old Tokio task still runs to its end, since dropping a `JoinHandle` does not stop it. Call `abort()` on the handle if the request itself must stop.

Without `runtime.spawn`, reqwest panics because no Tokio reactor is running.

Two services in the template use this pattern: `check_now` in `src/services/connectivity.rs`, and `fetch_manifest` in `src/services/updater/check.rs`. `check_now` polls the handle on a short timer instead of awaiting it directly, because a wake from a Tokio thread can race with GPUI's executor going to sleep. It also drops results from an older check by comparing a generation counter.

For cached queries with loading states and refetching, see [gpui-query](/docs/gpui-query/).

## Send data and authenticate

```rust
let response = client
    .post(format!("{base_url}/projects"))
    .bearer_auth(&token)
    .json(&NewProject { name })
    .send()
    .await?;
```

`bearer_auth` marks the header as sensitive, which hides it from debug output. Do not log the token yourself, and keep it in the OS keyring as described in [secure storage](/docs/secure-storage/).

Set the token per request, not as a default header on the client. Tokens expire, and default headers go to every host that client contacts.

## Retry only what is safe

Retry connection errors, timeouts and 502, 503 or 504 responses. Do not retry other 4xx responses, except 429 after the delay the server asks for. Retry a `POST` only if the API accepts an idempotency key, because the first attempt may have worked even though the response was lost.

```rust
async fn get_with_retry(
    client: &reqwest::Client,
    url: &str,
) -> Result<reqwest::Response, reqwest::Error> {
    let mut delay = Duration::from_millis(500);
    for _ in 0..2 {
        match client.get(url).send().await {
            Ok(response) if !matches!(response.status().as_u16(), 502..=504) => {
                return response.error_for_status();
            }
            Err(error) if !error.is_timeout() && !error.is_connect() => return Err(error),
            _ => {}
        }
        tokio::time::sleep(delay).await;
        delay *= 2;
    }
    client.get(url).send().await?.error_for_status()
}
```

`tokio::time::sleep` works here because the function runs on the Tokio runtime. Add random jitter if many clients might retry together.

## Stream large downloads

`bytes()` loads the whole body into memory. For a file, write each chunk as it arrives:

```rust
use tokio::io::AsyncWriteExt as _;

async fn download(
    client: &reqwest::Client,
    url: &str,
    path: &std::path::Path,
    progress: flume::Sender<u64>,
) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut response = client
        .get(url)
        .timeout(Duration::from_secs(600))
        .send()
        .await?
        .error_for_status()?;
    let mut file = tokio::fs::File::create(path).await?;
    let mut written = 0;
    while let Some(chunk) = response.chunk().await? {
        file.write_all(&chunk).await?;
        written += chunk.len() as u64;
        progress.try_send(written).ok();
    }
    file.flush().await?;
    Ok(())
}
```

This needs Tokio's `fs` and `io-util` features. The request timeout covers the whole body, so the 15-second default would cut off a slow download. Write to a temporary name, check the size or checksum, then rename.

For line-by-line or token streams, `src/services/streaming.rs` moves items from a Tokio stream into a GPUI entity.

## Related pages

- [Async patterns](/blog/rust-desktop-async-patterns/)
- [Serialization with serde](/blog/integrating-serde-rust-serialization/)
- [WebSocket options](/docs/websocket/)
