---
title: "WebSocket Support"
description: "Real-time data in gpui-starter: socket.io collaboration via the collab demo crates, plus the connectivity and streaming services."
---

The starter itself has no dedicated WebSocket client module and no `websocket` Cargo feature. Real-time collaboration is provided by the collab demo crates:

- `demo/collab-protocol` — wire shapes and the convergent board model shared by client and server.
- `demo/collab-server` — a socket.io server (via `rust_socketio`) that relays board updates between peers.

Selecting the `collab-canvas` module adds the multiuser canvas page, which talks to that server from the generated project (run it with `just collab-server`); the page falls back to fake peers when no server is reachable. The collab crates are workspace members in the repo root and are vendored into generated projects that select `collab-canvas`.

For plain network state and streaming inside the starter, see the connectivity and streaming services (`src/services/connectivity.rs` and `src/services/streaming.rs`), which track reachability and feed the streaming sections respectively.

## Testing

Protocol round-trips and board convergence are covered by the `collab-protocol` crate tests:

```bash
cargo test -p collab-protocol
```
