---
title: "Single-instance apps in Rust: lock and forward links"
description: "Stop a Rust desktop app from opening twice: take an instance lock, forward deep links to the running process over a local socket, and raise its window."
date: 2026-05-23
updated: 2026-12-22
tags: [Rust, desktop, architecture]
draft: false
---

To make a Rust desktop app single-instance, take a named lock before you create a window. If another process holds it, send that process your deep link, ask it to come to the front, and exit. The `single-instance` crate handles the lock and `interprocess` handles the message.

This post explains how [gpui-starter](https://github.com/freeoxide/gpui-starter) does it in `src/platform/process/single_instance.rs`. For the short reference, see the [single instance docs](/docs/single-instance/).

## Take the lock first

```rust
use single_instance::SingleInstance;

let instance = SingleInstance::new("com.example.myapp.instance")?;
if !instance.is_single() {
    return Ok(());
}
```

Keep `instance` alive until the app quits. The operating system releases the lock when the process ends, including after a crash.

The crate, version 0.3.3, uses a different mechanism on each platform:

| Platform | Lock | Meaning of the name |
|---|---|---|
| Windows | Named mutex | Mutex name |
| Linux | Abstract Unix socket | Socket name |
| macOS | `flock` on a file | File path |

On macOS, a plain name like the one above creates a lock file in the current directory. Pass an absolute path instead. The starter uses the `runtime` folder in the app's cache directory.

On Linux, abstract socket names are shared by all users in the same network namespace. On a machine with several logged-in users, include the user id in the name. The starter does not do this today.

## Decide what happens when locking fails

There are three outcomes: you got the lock, someone else has it, or the lock itself failed. Keep them apart. gpui-starter starts normally when the lock fails, because a second window is a smaller problem than an app that will not open.

An app that restarts itself needs one more rule, since the old process may still hold the lock. The starter sets `GPUI_STARTER_RESTART_HANDOFF` for the new process, which then retries up to 50 times, 100 ms apart.

## Forward a deep link to the running instance

When a user opens `gpui-starter://settings`, the OS can start your binary with the URL as an argument. The second process passes it on through a local socket:

```rust
use interprocess::local_socket::{GenericNamespaced, Stream, prelude::*};
use std::io::Write;

fn forward(link: &str) -> std::io::Result<()> {
    let name = "com.example.myapp.forwarder".to_ns_name::<GenericNamespaced>()?;
    let mut stream = Stream::connect(name)?;
    writeln!(stream, "{link}")
}
```

`GenericNamespaced` means a named pipe on Windows and an abstract socket on Linux. On macOS it is a socket file in a temporary directory that the crate picks. A crash leaves that file behind, and the next bind fails. The starter uses `GenericFilePath` on macOS instead, with an absolute path in a private per-user directory, and removes a leftover file before it binds. Keep the path short, because Unix limits the length of socket paths.

## Listen in the first instance

```rust
use interprocess::local_socket::{GenericNamespaced, ListenerOptions, prelude::*};
use std::io::{BufRead, BufReader, Read};

const MAX_LINE_BYTES: u64 = 16 * 1024;

fn listen(on_link: impl Fn(String) + Send + 'static) -> std::io::Result<()> {
    let name = "com.example.myapp.forwarder".to_ns_name::<GenericNamespaced>()?;
    let listener = ListenerOptions::new().name(name).create_sync()?;
    std::thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let mut line = String::new();
            let mut reader = BufReader::new(stream.take(MAX_LINE_BYTES));
            if reader.read_line(&mut line).is_ok() && line.starts_with("myapp://") {
                on_link(line.trim().to_string());
            }
        }
    });
    Ok(())
}
```

Any local process may connect, so treat the input as untrusted. This sketch limits the line length. The starter also:

- checks on Unix that the sender runs as the same user;
- stops reading after three seconds, except on Windows, where named pipes have no read deadline;
- holds at most 64 waiting messages;
- validates the link when it parses the route in `src/shell/route.rs`.

On macOS, a crash can leave the socket file on disk, and the next bind then fails with `AddrInUse`. Try to connect first, and delete the file only if nobody answers. The starter recovers this way only when the name is an absolute path. With its default name it marks forwarding as degraded and uses the queue file below.

## Raise the existing window

Users who click the icon twice expect to see the window. After forwarding any link, the starter's second process sends a `ShowWindow` request, and the first process activates its window. Without this step, the second launch looks like it did nothing.

## Fall back to a queue file

If the socket cannot be reached, the starter appends the link to `forwarded-deep-links.queue` in its cache directory. The first instance reads the file every 450 ms. On Unix the file has mode 0600. When the listener cannot start, the app marks the `second_instance_forwarding` capability as degraded, and Diagnostics shows it.

## Wire it into startup

The check runs before GPUI starts, in `bootstrap()` in `src/web.rs` (that file is used by native builds too):

```rust
let preflight = crate::single_instance::preflight();
if !preflight.should_start {
    return;
}
let startup_runtime = preflight.runtime;
let startup_deep_link = preflight.initial_deep_link;
```

Then, inside the app's run callback:

```rust
if let Some(runtime) = startup_runtime {
    crate::single_instance::install(runtime, cx);
}
if let Some(link) = startup_deep_link {
    crate::events::emit(crate::events::AppEventKind::DeepLinkReceived(link), cx);
}
```

`install` stores the lock as a GPUI global, so it lives as long as the app. Links from the first launch and from later ones arrive as the same event.

## Register the URL scheme

Forwarding works only if the OS knows your scheme:

- **Linux:** a `.desktop` file with `MimeType=x-scheme-handler/myapp;`. The starter's is `resources/com.gpui-starter.app.desktop`.
- **Windows:** registry keys under `HKEY_CURRENT_USER\Software\Classes`. The starter writes them when built with `platform-pack`.
- **macOS:** `CFBundleURLTypes` in `Info.plist`. macOS delivers the URL to the app as an event, not as an argument. GPUI exposes this as `on_open_urls`, which the starter does not register.

## Test it

Run the app, then run it again with a link:

```bash
cargo run
cargo run -- "gpui-starter://settings"
```

Use two terminals. The second command should exit, and the first window should come forward on the Settings page. The unit tests in `src/platform/process/single_instance.test.rs` cover oversized messages, stale sockets and the queue file.
