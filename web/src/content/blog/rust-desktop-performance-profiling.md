---
title: "How to profile a Rust desktop app: CPU, memory, GPU"
description: "Profile a Rust GUI app with Instruments, perf, flamegraph, DHAT and sanitizers. Which tool to use for slow frames, memory growth and GPU time on each OS."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, performance, profiling]
draft: false
---

To profile a Rust desktop app, build it in release mode with debug symbols, reproduce the slow action, and record it: Instruments on macOS, `perf` or `flamegraph` on Linux. Use a heap profiler for memory growth, and a GPU trace only when the CPU is idle during slow frames.

This post covers the tools. For the fixes, see [how to make a Rust desktop app faster](/blog/rust-desktop-performance-guide/).

## Build with symbols

Debug builds are slow in different places from release builds, so profile a release build. Cargo's release profile [has no debug info by default](https://doc.rust-lang.org/cargo/reference/profiles.html), which leaves profiles without file and line numbers. Add a profile for this:

```toml
[profile.profiling]
inherits = "release"
debug = "line-tables-only"
strip = "none"
```

```bash
cargo build --profile profiling
# binary: target/profiling/your-app
```

gpui-starter's release profile already has these settings.

## Which tool should I use?

| Symptom | macOS | Linux | Windows |
|---|---|---|---|
| Slow action, high CPU | Instruments: Time Profiler | `perf`, `flamegraph` | `flamegraph` |
| Stutter, CPU mostly idle | Instruments: Metal System Trace | GPU vendor tools | GPU vendor tools |
| Memory grows | Instruments: Allocations, Leaks | DHAT, LeakSanitizer | `dhat` crate |

## Profile the CPU

### macOS

Open Instruments, choose **Time Profiler**, pick your binary and record while you repeat the slow action. The same from a terminal:

```bash
xcrun xctrace record --template 'Time Profiler' --launch -- target/profiling/your-app
```

### Linux

```bash
perf record --call-graph dwarf target/profiling/your-app
perf report
```

### Flamegraphs

[`flamegraph`](https://github.com/flamegraph-rs/flamegraph) wraps `perf` on Linux and `xctrace` on macOS, and also runs on Windows:

```bash
cargo install flamegraph

# start the app under the profiler
cargo flamegraph --profile profiling --bin your-app

# or attach to one that is running
flamegraph --pid 12345
```

Width is time on the CPU. Look for wide blocks in your own code, and check the main thread first, because that is where a blocked frame shows up.

What you find usually fits one of these:

- **A file, database or network call on the main thread.** Move it to the background.
- **Sorting, filtering or formatting under a `render` function.** Compute it when the data changes.
- **Layout and paint spread over many elements.** Render only visible rows.

## Measure frame times

A profiler shows where time goes, not how often a frame is late. Record durations and look at a high percentile, since an average hides stutter:

```rust
use std::{collections::VecDeque, time::Duration};

struct FrameTimes {
    samples: VecDeque<Duration>,
}

impl FrameTimes {
    fn record(&mut self, duration: Duration) {
        if self.samples.len() == 300 {
            self.samples.pop_front();
        }
        self.samples.push_back(duration);
    }

    fn p99(&self) -> Option<Duration> {
        let mut sorted: Vec<_> = self.samples.iter().copied().collect();
        sorted.sort_unstable();
        sorted.get(sorted.len().saturating_sub(1) * 99 / 100).copied()
    }
}
```

Record how long the work took, not the gap between frames. GPUI draws only when something changed, so a long gap often means the app was idle.

GPUI 0.3.0 can do this for you. With its `profiler` feature enabled, call `window.set_debug_frame_overlay_mode(DebugFrameOverlayMode::Full)` to draw frame statistics over the window, or read `window.frame_duration_snapshot()`.

gpui-starter does not enable that feature. Its debug builds show one number in the status bar, from `src/runtime/frame_time.rs`: the time spent in the root view's `render`. It does not include layout, paint or GPU time, so a low value does not prove the frame was fast.

## Profile memory

First confirm the growth: repeat one action many times and watch the process in Activity Monitor, `top` or Task Manager. Then find what is retained.

**Instruments (macOS).** The Allocations template shows live memory by call stack. Mark a generation before and after the action to see what survived. The Leaks template finds unreachable memory.

**DHAT.** On Linux:

```bash
valgrind --tool=dhat target/profiling/your-app
```

Valgrind's [supported platforms](https://valgrind.org/info/platforms.html) do not include Apple Silicon Macs. The [`dhat` crate](https://docs.rs/dhat/latest/dhat/) works on any platform, in exchange for a code change:

```rust
#[cfg(feature = "dhat-heap")]
#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

fn main() {
    #[cfg(feature = "dhat-heap")]
    let _profiler = dhat::Profiler::new_heap();

    run_app();
}
```

It writes `dhat-heap.json` when `_profiler` is dropped, so `main` has to return normally.

**LeakSanitizer.** On Linux with a nightly toolchain:

```bash
RUSTFLAGS=-Zsanitizer=leak cargo +nightly run --target x86_64-unknown-linux-gnu
```

The [sanitizer documentation](https://doc.rust-lang.org/nightly/unstable-book/compiler-flags/sanitizer.html) lists the targets. For memory errors in `unsafe` code, use `-Zsanitizer=address` and add `-Zbuild-std`, which it recommends.

Leak tools report memory that nothing points to. An unbounded cache or a forgotten entity handle is still reachable, so they stay silent about it. For that, compare live allocations. [Memory management](/blog/rust-desktop-memory-management/) covers the usual causes.

## Profile the GPU

Do this when frames are late but the main thread is waiting. On macOS, record **Metal System Trace** in Instruments, which shows CPU encoding and GPU work for each frame on one timeline. Large blurred shadows, big images and heavy overdraw are the first things to look at.

GPUI uses Metal on macOS, wgpu on Linux and Direct3D 11 on Windows, so a GPU problem on one platform may not appear on another. [How GPUI renders](/blog/gpui-rendering-pipeline-deep-dive/) describes what reaches the GPU.

## A repeatable process

1. Choose one slow action and a way to repeat it exactly.
2. Record a baseline on a release build.
3. Profile, and pick the largest cost in your own code.
4. Change one thing.
5. Record again under the same conditions, and keep the change only if the number moved.
