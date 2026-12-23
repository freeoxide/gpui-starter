---
title: "Tauri vs Electron performance: size, memory and startup"
description: "Published Tauri vs Electron benchmarks for bundle size, memory and startup, with test methods, caveats and steps to measure your own app fairly."
date: 2026-06-05
updated: 2026-12-22
tags: [Tauri, Electron, performance]
draft: false
---

Tauri apps are much smaller than Electron apps because they do not bundle Chromium. The memory gap is smaller and depends on the app and window count. Neither test below found a meaningful startup advantage for Tauri.

## Published benchmark results

| Measurement | Tauri | Electron | Source |
|---|---|---|---|
| Bundle, small demo app | 8.6 MiB | 244 MiB | [Hopp](https://www.gethopp.app/blog/tauri-vs-electron) |
| Bundle, screen recorder | 57 MB | 323 MB | [Better Stack](https://betterstack.com/community/guides/scaling-nodejs/tauri-vs-electron-vs-deno-vs-electrobun/) |
| Memory, six windows | about 172 MB | about 409 MB | Hopp |
| Memory, idle screen recorder | 109 MB | 128 MB | Better Stack |
| Startup, median of 10 launches | 311 ms | 273 ms | Better Stack |
| Initial release build | 81 s | 16 s | Hopp |

Both tests ran on macOS. Hopp's was a single run published in April 2025, and the author calls it a basic benchmark. Better Stack built the same screen recorder in each framework but does not state the hardware. Do not assume the results carry over to Windows or Linux, where Tauri uses a different webview.

## Why the bundle size differs

Electron ships Chromium and Node.js in every app. Tauri uses the [webview installed on the system](https://v2.tauri.app/reference/webview-versions/): WebView2 on Windows, WKWebView on macOS and WebKitGTK on Linux. Its docs put a minimal app [under 600 KB](https://v2.tauri.app/start/). Your assets and Rust dependencies add to that.

If a Windows machine lacks WebView2, the installer has to provide it.

## Why memory comparisons mislead

A Tauri app also runs a browser engine. It lives in separate webview processes, so the main process looks small. In Better Stack's test the Tauri main process used about 36 MB, but the total with webview helpers was 109 MB.

Count every process that belongs to the app. The frontend matters too: a heavy DOM or a large JavaScript heap costs memory in both frameworks.

## Startup and background work

Startup depends on what the app does before its first paint. Electron's [performance guide](https://www.electronjs.org/docs/latest/tutorial/performance) recommends bundling code, deferring `require()` calls and keeping the main process unblocked. In Tauri, keep `setup` short for the same reason.

For background work, Tauri runs Rust without a garbage collector, and Electron can use worker threads or a utility process. We found no controlled CPU or battery comparison worth citing. A Tauri background task looks like this:

```rust
use std::time::Duration;
use tauri::{AppHandle, Emitter};

#[tauri::command]
fn start_sync(app: AppHandle) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(Duration::from_secs(30));
            if app.emit("sync-tick", ()).is_err() {
                break;
            }
        }
    });
}
```

## How to measure your own app

1. Build the same representative screen in both frameworks, in release mode.
2. Test on the slowest machine you support, on each operating system.
3. Record installer size and installed size separately.
4. Sum memory across the main, renderer, GPU and webview processes.
5. Time from launch to first usable window. Take the median of at least ten runs, with cold and warm starts kept apart.
6. Repeat with your real window count and data size.

## When performance should decide

Choose Tauri when download size matters or users open many windows. If size is not a constraint, developer experience may matter more: Electron renders with one Chromium version everywhere and builds without a Rust toolchain. Tauri needs testing on each webview.

Security defaults also differ. [Electron vs Tauri vs GPUI](/blog/electron-vs-tauri-vs-gpui/) covers those and an option with no webview. For more choices, see [Electron alternatives](/blog/electron-alternatives-2026/).
