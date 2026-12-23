---
title: "Real-time collaboration in Rust with Socket.IO and GPUI"
label: Real-time collaboration
description: "Run the gpui-starter shared canvas demo: a Socket.IO relay built on socketioxide, a rust_socketio client, and what to change for production."
---

gpui-starter has a working real-time example, the Shared Canvas page, which syncs shapes and cursors over Socket.IO. It has no general WebSocket client and no `websocket` Cargo feature. To add your own real-time connection, start from the code listed here.

| Path | Purpose |
|------|---------|
| `demo/collab-protocol` | Wire types and the board model shared by client and server |
| `demo/collab-server` | Socket.IO relay built on `socketioxide` and `axum` |
| `src/features/pages/multiuser_canvas/` | The Shared Canvas page. `net.rs` holds the `rust_socketio` client. |

## Run the shared canvas

The page needs the `collab-canvas` feature. `full` includes it and the default `standard` set does not. In a custom feature set, also enable `canvas`, which it requires.

From the repository root, start the relay:

```bash
cargo run -p collab-server
```

In a second terminal, start the app:

```bash
cargo run --features full
```

Open Shared Canvas in the sidebar. The page starts in demo mode with simulated peers. Connect to switch to the relay at `http://127.0.0.1:3001`. The live connection is native only, so the web build stays in demo mode.

If the relay is unreachable, the page keeps retrying with a delay of up to 5 seconds. It does not fall back to demo mode. Use the demo toggle to go back.

## How the relay works

The relay sends a snapshot of the board to each new peer, then relays board operations and cursor updates to the others. The board is kept in memory and is lost when the relay stops. `GET /healthz` returns `ok`.

| Variable | Default | Purpose |
|----------|---------|---------|
| `COLLAB_HOST` | `127.0.0.1` | Address to bind |
| `COLLAB_PORT` | `3001` | Port to bind |

The relay has no authentication. With `COLLAB_HOST=0.0.0.0`, anyone who can reach the port can join the board. Add authentication and TLS before you expose it.

## How the client connects

`net.rs` runs the Socket.IO client on its own thread, named `collab-socket`, with its own Tokio runtime. Events reach the page through a `flume` channel, so network code never runs on the UI thread. `rust_socketio` reconnects a connection that drops. It does not retry a failed first connection, so `connect_with_retry` in `net.rs` does that.

## Use it in a generated project

The [project generator](/docs/cli/) copies both `demo/` crates when you select the `collab-canvas` module.

## Tests

```bash
cargo test -p collab-protocol
cargo test -p collab-server
```

The `collab-protocol` tests cover wire format round trips and board convergence.

## Related

- [Architecture](/docs/architecture/): where background threads and services fit
- [gpui-query](/docs/gpui-query/): request and response data fetching with a cache
