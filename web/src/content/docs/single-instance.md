---
title: "Single-instance Rust desktop app with deep links"
label: Single instance and deep links
description: "How gpui-starter keeps one app instance running: a lock at startup, a local socket that forwards deep links, and a queue file as the fallback."
---

The single-instance module takes a process-level lock at startup. A second launch hands its deep link to the running instance, asks it to show its window, and exits. Without this guard, a second launch or a URL scheme link can open a second copy of the app with its own window and event loop.

The code is in `src/platform/process/single_instance.rs`. It has two parts: a preflight check that runs before the GPUI runtime starts, and an IPC forwarding layer that runs for the lifetime of the primary instance.

## How it works

```flow
Second launch starts
  `preflight()` acquires lock via `SingleInstance`
  Lock is already held by primary instance
  Deep link argument found  # e.g. gpui-starter://settings
  Send link to primary via IPC local socket
  IPC fails? Append to queue file as fallback
  Second process exits immediately

Primary instance
  `preflight()` acquires lock successfully
  `install()` starts IPC listener + queue file poller
  Incoming deep link arrives
  Emits `AppEventKind::DeepLinkReceived(link)`
  App handles the event  # navigate, auth callback
```

The request to show the window is sent with or without a deep link.

The primary instance holds the lock through the `single_instance` crate (0.3.3). On macOS the lock is a file in the cache directory. On Linux it is an abstract Unix domain socket. On Windows it is a named mutex. The OS releases the lock when the primary process exits, including after a crash, so a leftover lock file does not block startup.

## Preflight check

`preflight()` runs first in `bootstrap()` in `src/web.rs`, which `src/main.rs` calls. It returns a `Preflight` struct that tells the caller whether to continue:

```rust
let preflight = single_instance::preflight();
if !preflight.should_start {
    // Secondary instance: deep link was forwarded, exit now.
    return;
}
let startup_runtime = preflight.runtime;
let startup_deep_link = preflight.initial_deep_link;

let app_runtime = gpui_kit::application().with_assets(crate::platform::assets::CombinedAssets::new());
app_runtime.run(move |cx| {
    app::init(cx);
    if let Some(runtime) = startup_runtime {
        single_instance::install(runtime, cx);
    }
    if let Some(link) = startup_deep_link {
        events::emit(events::AppEventKind::DeepLinkReceived(link), cx);
    }
    cx.activate(true);
    app::create_new_window("My App", cx);
});
```

The sample omits the tray setup that `bootstrap()` also runs.

The `Preflight` struct has three fields:

| Field | Type | Purpose |
|-------|------|---------|
| `should_start` | `bool` | `false` only for a secondary instance. `true` for the primary instance and when the lock subsystem fails. |
| `runtime` | `Option<SingleInstanceRuntime>` | The lock and IPC resources. `None` for a secondary instance or when the lock subsystem fails. |
| `initial_deep_link` | `Option<String>` | The first command-line argument that starts with `gpui-starter://`, if any. |

If the lock subsystem fails, for example because the lock file cannot be created, the guard fails open. The app starts without single-instance protection instead of refusing to launch.

## IPC forwarding

A secondary instance that finds the lock held sends its deep link to the primary over a local socket:

```rust
fn send_forwarded_link_via_ipc(ipc_name: &str, link: &str) -> Result<(), std::io::Error> {
    let mut stream = connect_verified(ipc_name)?;
    writeln!(stream, "{link}")
}
```

`connect_verified` and the primary's listener both reject peers that belong to another user.

The primary runs a listener thread named `gpui-ipc-forwarder`. It reads one line per connection, capped at 16 KiB, with a 3-second read timeout where the platform supports one (not on Windows named pipes). Deep links go into a channel with 64 slots. When the channel is full, the link is dropped and a warning is logged. The main async task awaits the channel and emits `AppEventKind::DeepLinkReceived` for each link.

The socket name depends on the platform. Where namespaced sockets exist (Linux abstract sockets, Windows named pipes), the name `com.gpui-starter.app.forwarder` is used. Elsewhere, including macOS, the socket is the file `forwarded-deep-links.sock` in the cache runtime directory. Without a cache directory, the socket falls back to `forwarder.sock` in `$TMPDIR/gpui-starter-<uid>/`, a 0700 directory that the app checks for ownership.

## Queue file fallback

If sending a deep link over the socket fails, for example because the listener has not started yet, the secondary instance appends the link to a queue file. On Unix the file is created with mode `0600`. The primary checks the file every 450 ms, takes its contents, and emits an event for each link. A queued link therefore waits up to 450 ms.

The queue file lives in the platform cache directory:

- **macOS:** `~/Library/Caches/com.gpui-starter.GPUI-Starter/runtime/forwarded-deep-links.queue`
- **Linux:** `$XDG_CACHE_HOME/gpuistarter/runtime/forwarded-deep-links.queue`, or `~/.cache/gpuistarter/runtime/forwarded-deep-links.queue` when `XDG_CACHE_HOME` is unset or not absolute
- **Windows:** the per-user cache directory

When the app has no cache directory, `queue_file_path()` returns `None` and the queue fallback is off. The temp-directory fallback still applies to the IPC socket.

## Handling deep link events

The primary emits `AppEventKind::DeepLinkReceived(String)` on the app event queue. The app root handles it in `handle_deep_link` (`src/shell/root/app_root/state.rs`). That function tries auth callback links first when `auth-core` is enabled. It then calls `AppRoute::parse_deep_link` (`src/shell/route.rs`), which sets the route or emits an error.

The module only checks the `gpui-starter://` prefix. Parsing is the handler's job. In the starter, the host names a page, such as `gpui-starter://settings`. A host that matches no page is an error.

## Shutdown

`shutdown(cx)` runs from the quit handler in `src/app/init.rs`. It clears the `ipc_running` flag and sends a `__shutdown__` line to wake the listener's accept loop:

```rust
pub fn shutdown(cx: &mut App) {
    if let Some(runtime) = cx.try_global::<SingleInstanceRuntime>() {
        runtime.ipc_running.store(false, Ordering::SeqCst);
        if let Some(ipc_name) = &runtime.ipc_name {
            let _ = send_forwarded_link_via_ipc(ipc_name, "__shutdown__");
        }
    }
}
```

Dropping the `SingleInstanceRuntime` also removes a leftover filesystem socket file.

## Configuration

| Setting | Default | Purpose |
|---------|---------|---------|
| `INSTANCE_NAME` in `single_instance.rs` | `com.gpui-starter.app.instance` | Lock name. |
| `APP_URL_SCHEME` in `src/foundation/identity.rs` | `gpui-starter` | Scheme prefix for deep link detection, route parsing, and Windows registration. |
| IPC socket name in `ipc_name()` | `com.gpui-starter.app.forwarder` | Socket name on platforms with namespaced sockets. |
| Queue poll interval in `start_forwarded_link_poller()` | 450 ms | How often the primary drains the queue file. |
| `GPUI_STARTER_SINGLE_INSTANCE_DIR` environment variable | Unset | Puts the lock, socket and queue file under this directory. |

To use another scheme, such as `myapp://`:

- Change `APP_URL_SCHEME`.
- On macOS, the starter does not handle links opened by the system. Add `CFBundleURLTypes` with your scheme to the `Info.plist` written by `scripts/create-release-app.sh`. macOS delivers the URL as an event, not as a command-line argument, so also register GPUI's `on_open_urls` callback on the application and emit `DeepLinkReceived` from it.
- On Linux, change `MimeType=x-scheme-handler/gpui-starter` in `resources/com.gpui-starter.app.desktop` and `scripts/gen-pkgbuild.sh`.
- On Windows, the scheme is registered at startup as a per-user handler for the running exe. This happens only in builds with the `platform-pack` feature, which `full` includes and `standard` does not.

## Capability reporting

The module sets two capabilities in the diagnostics system:

- `single_instance`: set once the lock is acquired. Not set when the lock subsystem fails.
- `second_instance_forwarding`: set to degraded when the IPC listener cannot start. Forwarded links then rely on the queue file, which exists only when the app has a cache directory.

Read them on the Diagnostics page or through `crate::capabilities`.

## Disabling the guard

To run a second, isolated copy on macOS or Linux, start it with `GPUI_STARTER_SINGLE_INSTANCE_DIR` set to its own directory. The lock and the socket are then separate:

```bash
GPUI_STARTER_SINGLE_INSTANCE_DIR=/tmp/gpui-second cargo run
```

To remove the guard for good, take the preflight out of `bootstrap()` in `src/web.rs`:

```rust
pub fn bootstrap() {
    let app_runtime = gpui_kit::application().with_assets(crate::platform::assets::CombinedAssets::new());
    app_runtime.run(move |cx| {
        app::init(cx);
        cx.activate(true);
        app::create_new_window("My App", cx);
    });
}
```

Changing `INSTANCE_NAME` only gives the second copy its own lock. Both copies still use the same IPC socket. While the first copy runs, the second cannot bind that socket, and its `second_instance_forwarding` capability is degraded.

## See also

- [Getting started](/docs/getting-started/): project setup and build steps
- [Architecture](/docs/architecture/): how modules connect across the app
- [Routing and navigation](/docs/routing/): how deep link routes are handled
- [Single-instance apps in Rust](/blog/single-instance-rust-app/): a tutorial walkthrough of the pattern
