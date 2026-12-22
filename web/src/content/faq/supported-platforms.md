---
question: "Does GPUI work on Windows, Linux, and macOS?"
description: "Yes. GPUI runs on macOS (Metal), Linux (Vulkan or OpenGL) and Windows (DirectX 11). gpui-starter builds on all three, with macOS as the primary target."
category: "Getting Started"
order: 4
---

Yes. GPUI runs on macOS, Linux and Windows, and gpui-starter builds on all three. macOS is the primary target. Linux has no tray icon and no system-wide hotkeys.

## Platform support matrix

| Platform | Role | GPU backend | Notes |
|----------|------|-------------|-------|
| **macOS** | Primary | Metal | CI runs the library tests. |
| **Linux** | Supported | Vulkan or OpenGL, through wgpu | X11 and Wayland. CI runs the library and integration tests. |
| **Windows** | Supported | DirectX 11 | CI runs the library tests. |

CI runs on each push to master and each pull request (`.github/workflows/ci.yml`).

## Downloads

The latest release, [v0.2.0](https://github.com/freeoxide/gpui-starter/releases), has one file: a macOS DMG for Apple Silicon. Build from source on Linux, Windows and Intel Macs. The release workflow builds Linux and Windows packages, but no release includes them yet.

## macOS

The tray and the updater sit behind the `platform-pack` and `updater` Cargo features, both enabled by `full` and off by default. Global hotkeys, Keychain storage and native notifications are available on macOS.

## Linux

GPUI renders through wgpu, using Vulkan or OpenGL, and handles both X11 and Wayland. Install the build dependencies first. On Debian and Ubuntu:

```bash
./scripts/install-linux-deps.sh
```

On Fedora:

```bash
sudo dnf install gcc-c++ clang pkgconf-pkg-config fontconfig-devel freetype-devel wayland-devel wayland-protocols-devel libxkbcommon-x11-devel libxcb-devel openssl-devel vulkan-headers vulkan-loader
```

GPUI needs a display server and a graphics adapter. A headless server has neither, so the app cannot open a window there.

There is no tray icon on Linux. The `tray-icon` crate needs a GTK event loop there, and GPUI does not run one. The Alt+Space hotkey is not registered on Linux either.

The [getting started guide](/docs/getting-started/) lists the prerequisites for each platform.

## Windows

Toast notifications and system-wide hotkeys are in the default build. The tray and deep-link registration need the `platform-pack` feature. Building needs Visual Studio Build Tools with the C++ workload. See [how to install](/faq/how-to-install/).

## Platform code in gpui-starter

Most code that compiles on only one OS is in `src/platform/`, gated with `cfg`. The tray lives in `src/shell/tray/`, and notification backends live in `src/services/notifications/backend/`. Platform-specific dependencies sit under `[target.'cfg(...)'.dependencies]` in `Cargo.toml`.

For codesigning, notarization and installers, see the [distribution guide](/blog/rust-desktop-app-distribution/). For how GPUI compares with other Rust GUI frameworks, see the [Rust GUI frameworks comparison](/blog/rust-gui-frameworks-comparison-2026/).
