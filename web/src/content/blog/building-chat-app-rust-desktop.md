---
title: "Build a desktop chat app in Rust with GPUI"
description: "Structure a Rust desktop chat app: a reconnecting WebSocket task on Tokio, an SQLite outbox for offline messages, and a virtualized GPUI message list."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, chat, desktop]
draft: false
---

A desktop chat app in Rust needs three parts: a WebSocket task on a Tokio runtime, a SQLite store that holds messages and unsent drafts, and a GPUI view that renders a virtualized message list. Channels connect them, so a dropped connection or a slow query never blocks rendering.

GPUI Starter does not include a chat client or a general WebSocket client. It gives you the Tokio runtime, SQLite and the UI components. The one realtime feature, `collab-canvas`, uses Socket.IO through `rust_socketio`; [the WebSocket page](/docs/websocket/) describes it. The connection code below is a pattern to add yourself, with `tokio-tungstenite`, `futures-util` and `flume` as dependencies.

## Keep the layers separate

| Layer | Runs on | Owns |
|---|---|---|
| Network | Tokio runtime | Socket, reconnect timer, frame parsing |
| Storage | Background thread | SQLite connection, outbox |
| UI | GPUI main thread | Loaded messages, scroll state, composer |

The UI layer never touches the socket. It writes an outgoing message to the store, and it receives parsed events from a channel.

## A WebSocket task that reconnects

This task runs until the UI drops its end of either channel. The delay doubles after each failed attempt, up to a minute, and resets after a successful connection.

```rust
use std::time::Duration;

use futures_util::{SinkExt as _, StreamExt as _};
use tokio_tungstenite::{connect_async, tungstenite::Message};

async fn run_connection(
    url: String,
    outgoing: flume::Receiver<String>,
    incoming: flume::Sender<String>,
) {
    let mut delay = Duration::from_secs(1);
    loop {
        if let Ok((socket, _response)) = connect_async(url.as_str()).await {
            delay = Duration::from_secs(1);
            let (mut write, mut read) = socket.split();
            loop {
                tokio::select! {
                    next = outgoing.recv_async() => {
                        let Ok(text) = next else { return };
                        if write.send(Message::text(text)).await.is_err() {
                            break;
                        }
                    }
                    frame = read.next() => match frame {
                        Some(Ok(Message::Text(text))) => {
                            if incoming.send_async(text.to_string()).await.is_err() {
                                return;
                            }
                        }
                        Some(Ok(Message::Close(_))) | Some(Err(_)) | None => break,
                        Some(Ok(_)) => {}
                    }
                }
            }
        }
        tokio::time::sleep(delay).await;
        delay = (delay * 2).min(Duration::from_secs(60));
    }
}
```

Add random jitter to the delay if many clients share one server. Without it, they all reconnect at the same moment after an outage.

Use a bounded channel for `incoming`. When the UI falls behind, `send_async` waits, which slows the socket reader and lets TCP push back on the server.

## Connect the task to a GPUI view

GPUI's executor is not a Tokio runtime, so the socket task must be spawned on Tokio. In GPUI Starter, `runtime_and_client(cx)` in `src/services/tokio_runtime.rs` returns the shared runtime. A second task on GPUI's executor reads the channel and updates the view.

```rust
let Some((runtime, _client)) = runtime_and_client(cx) else { return };
let (incoming_tx, incoming_rx) = flume::bounded(1024);
runtime.spawn(run_connection(url, outgoing_rx, incoming_tx));

self.reader = Some(cx.spawn(async move |this, cx| {
    while let Ok(first) = incoming_rx.recv_async().await {
        let batch: Vec<String> = std::iter::once(first)
            .chain(incoming_rx.try_iter())
            .collect();
        if this.update(cx, |this, cx| this.receive(batch, cx)).is_err() {
            break;
        }
    }
}));
```

Draining the channel into a batch means a burst of messages causes one update. Dropping the `reader` task cancels it, so the connection closes with the view. `src/services/streaming.rs` has the same shape for token streams: `spawn_token_stream` pumps a stream on Tokio, and `spawn_token_poller` applies items to an entity.

## Store messages and unsent drafts in SQLite

Give each message an id generated on the client. The server can then ignore a repeated send, and the client can match an acknowledgement to a row.

```sql
CREATE TABLE messages (
    client_id       TEXT PRIMARY KEY,
    server_id       TEXT UNIQUE,
    conversation_id TEXT NOT NULL,
    sender_id       TEXT NOT NULL,
    body            TEXT NOT NULL,
    created_at      INTEGER NOT NULL,
    state           TEXT NOT NULL DEFAULT 'pending'
);
CREATE INDEX messages_by_conversation
    ON messages (conversation_id, created_at DESC);
```

To send, insert the row as `pending`, then pass it to the socket task. Mark it `sent` only when the server acknowledges it. A successful `write.send` is not proof of delivery, because the connection can drop before the server reads the frame. After each reconnect, send every `pending` row again and ask the server for messages newer than the last `server_id` you hold.

[WAL mode](https://www.sqlite.org/wal.html) lets readers continue while one writer commits. GPUI Starter sets `journal_mode = WAL` and a 5-second busy timeout in `src/services/storage/runtime.rs`. Run queries on `cx.background_executor()`, not in `render`. The [SQLite tutorial](/blog/sqlite-rust-desktop-tutorial/) covers migrations.

## Render the message list

gpui-component has a `MessageScroller` for this job. It virtualizes rows of different heights, follows new messages while the reader is at the bottom, and keeps the scroll position when older messages are added at the top.

```rust
use gpui_kit::component::message_scroller::{MessageScroller, MessageScrollerState};

let scroller = cx.new(|cx| MessageScrollerState::new(messages.len(), cx));

scroller.update(cx, |state, cx| state.append(new_messages.len(), cx));
scroller.update(cx, |state, cx| state.prepend(older_messages.len(), cx));
```

Update your message vector and the scroller state together, since the scroller only knows the row count. In `render`, `MessageScroller::new(id, state, |index, window, cx| ...)` draws one row. Working examples for streaming, history loading and empty states are in `src/gallery/sections/messaging/scroller.rs`. Run them with:

```sh
cargo run --features gallery
```

## Decide what the server must guarantee

The client cannot fix ordering or duplicates alone. Agree on these before writing UI code:

- Order comes from a server sequence number, not client clocks.
- Sends are idempotent on `client_id`.
- History can be fetched from a cursor, so a client that was offline can catch up.
- Authentication tokens can be refreshed on reconnect. Keep them in the OS keyring, as described in [secure storage](/docs/secure-storage/).

## Related pages

- [Getting started](/docs/getting-started/) sets up the project.
- [Notifications](/docs/notifications/) covers desktop alerts for new messages.
- [Async patterns](/blog/rust-desktop-async-patterns/) covers tasks, cancellation and stale results.
