---
question: "Does GPUI work on Windows, Linux, and macOS?"
description: "GPUI supports macOS (Metal), Linux (Vulkan), and Windows. gpui-starter runs on every platform GPUI supports, with OS interaction isolated behind cfg-gated platform modules."
category: "Getting Started"
order: 4
---

## Platform support matrix

| Platform | Status | GPU backend | Notes |
|----------|--------|-------------|-------|
| **macOS** | Stable | Metal | Primary target. Tested on every commit. |
| **Linux** | Stable | Vulkan | X11 and Wayland both supported. Requires Vulkan-capable GPU and dev headers. |
| **Windows** | Supported | DirectX-class wgpu backend | Builds and runs; CI builds Windows lanes and releases ship Windows assets. |

## macOS

macOS is where GPUI was born and where it gets the most testing. The Zed editor (the framework's reference app) ships on macOS as its primary platform. Metal rendering is mature and stable. gpui-starter features work here: custom title bar, global hotkeys, keychain integration, and native notifications; the system tray and auto-update are behind their Cargo features (`platform-pack` / `updater`, both in `full`).

Minimum version: macOS 12 Monterey. The Metal feature set GPUI relies on requires it.

## Linux

Linux support is stable. GPUI renders through Vulkan and handles both X11 and Wayland display servers. You need the system development headers installed. On Ubuntu and Debian:

```bash
sudo apt install libx11-dev libwayland-dev libvulkan-dev
```

On Fedora:

```bash
sudo dnf install libX11-devel wayland-devel vulkan-loader-devel
```

If you are running a headless server or a VM without GPU passthrough, you will not get a working window. GPUI needs a real GPU or a software Vulkan renderer like Mesa's lavapipe.

The [getting started guide](/docs/getting-started/) has the full list of prerequisites for each platform.

## Windows

Windows support is shipped upstream: gpui-starter builds and runs on Windows, CI covers Windows lanes, and releases ship Windows assets. The renderer uses a DirectX-class wgpu backend.

gpui-starter builds and runs on Windows; CI covers Windows lanes and releases ship Windows assets.

## What this means for gpui-starter

gpui-starter isolates OS interaction behind cfg-gated platform modules in `src/platform/` (tray, process locking/single-instance, deep-link registration, filesystem paths), so the rest of the codebase does not care which OS it runs on. Platform-specific configuration lives in those modules and in Cargo target dependencies.

## How GPUI compares to other Rust GUI frameworks on platform coverage

If cross-platform day-one support is your top priority, Tauri and egui cover more platforms today. The [Rust GUI frameworks comparison](/blog/rust-gui-frameworks-comparison-2026/) breaks down where each framework stands. GPUI trades broader platform support for rendering performance and a capable retained-mode API. For a deeper look at that tradeoff, see [GPUI vs egui vs iced](/blog/gpui-vs-egui-vs-iced/) and [Electron vs Tauri vs GPUI](/blog/electron-vs-tauri-vs-gpui/).

When you are ready to distribute your app on the platforms GPUI supports, the [distribution guide](/blog/rust-desktop-app-distribution/) covers codesigning, notarization, and packaging for each OS.
