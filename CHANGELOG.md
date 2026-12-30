# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Breaking

- `cargo run` builds the 9-page standard starter. The 25-page showcase moved behind `--features full`, and `--no-default-features` builds 4 core pages.
- The app builds on gpui-kit 1.1.0 and `gpui` 0.3.0. It needs a nightly toolchain; `nightly-2026-10-31` is the tested one.
- Translations moved from `es-fluent` to `rust-i18n` 4, with one YAML file per locale in `locales/`.
- `regen` on a project made by an earlier generator build moves it to its own data folder, link scheme and keychain entry. Saved data and sign-ins are not moved. A project name with characters outside the [app name rules](docs/cli.md#app-name) is now refused.

### Added

- The `gpui-starter` CLI, a generator that builds a project from 41 modules and can add or remove them later. Run it with no arguments to open the terminal wizard, or run `gpui-starter app` for the desktop app.
- `--app-id` and `--icon` give a generated project its bundle ID and platform icons, and the wizard asks for both along with the name. See [app identity](docs/cli.md#app-identity).
- Generated projects have `just macos-app` and `just linux-install` to build a macOS bundle or install on Linux.
- Pages: Gallery, Infinite Canvas, Shared Canvas, Floating UI, Image Editor, Microphone, Music, Analytics, System Controls, Desktop Widgets, WGPU, Shader Canvas, Model Viewer and Sign In.
- A macOS notch floater, menu-bar charts and a guided tour.
- Sign-in with email and password or social providers, in the `gpui-auth` crate.
- Windows support, and packaging for Windows, `.deb`, `.rpm`, AppImage and Flatpak.
- A browser build with SQLite storage, notifications, clipboard and hash deep links.
- Screen reader support for the shell, pages and command palette.

### Changed

- The app starts faster. Gallery and Infinite Canvas are built the first time you open them, unless the app reopens on that page.
- Panning and zooming a canvas with many rectangles takes less work per frame.
- The Model Viewer and Image Editor convert pixels in the background, so large images no longer hold up the window.
- Forms use koruma 0.16.1, because 0.9 was yanked from crates.io. It needs Rust 1.101 or newer. In your own forms, drop `::builder()` from validators, rename `...KorumaValidator` to `...KorumaValidatorRef` and read `all()` as an iterator.
- An idle app wakes less often. The music player and the canvas HUD run their timers only while they are in use, and the clock and battery widgets repaint only when their text changes.
- The generator writes projects faster, most of all on macOS, where it emptied the drive's cache after every file.

### Fixed

- The updater verifies Ed25519 signatures strictly. With the placeholder all-zero public key, it accepted forged signatures.
- Navigate in the sidebar context menu opens the page you clicked. In the default build, Error Playground opened About.
- After a crash on macOS, a second launch can forward its deep link again. The forwarding socket moved from `/tmp` to a private per-user directory.
- The single-instance socket refuses a peer whose account it cannot read. It used to accept one.
- A telemetry mode set without consent is no longer enabled at the next launch.
- Crash reports include a backtrace without `RUST_BACKTRACE`.
- `wasm/build.sh --standard` passes `--features standard` instead of a flag Cargo does not have.
- The generator reports rollback failures and recovers from interrupted runs.
- Generated apps no longer share GPUI Starter's single-instance lock, data folder, keychain entry, link scheme, name and icon.
- `gpui-starter app` shows its window on macOS. It ran with an invisible window.
- `gpui-starter app` renders real OS controls (`NSButton`, `NSSegmentedControl`, `NSTextField` on macOS; GTK 4 widgets on Linux; Win32 controls on Windows) instead of `shadcn-nsh`.
- The wizard cursor no longer starts on a locked row where Space did nothing.
- `gpui-starter app` shows an alert when a file dialog or "Show in folder" fails. It only wrote to the terminal.
- Opening an image in the Image Editor while a filter is still running no longer shows the previous image.

## [0.2.0] - 2026-06-18

### Added

- Auto-updater with signed manifests and Ed25519 verification
- Crash report generation and storage for application panics
- Frame-time debugger for performance profiling
- Background WebSocket support (optional feature)
- gpui-query async data fetching library (TanStack Query-inspired)
- gpui-query-v2 next-gen async state management
- Vendored gpui-component library from longbridge
- Vendored gpui-form for declarative form handling
- Error boundary with action-based triggers
- Release workflow with codesigning and notarization
- Desktop notification system with native OS backends, in-app toast fallback, and persistent inbox
- Diagnostics page showing live app state, subsystem status, and debug actions
- Telemetry module with disabled/local/remote modes and consent gate
- Secure storage module with OS keyring integration (macOS Keychain, Windows Credential Manager, Linux Secret Service)
- Single-instance guard with IPC forwarding for deep links
- First-run detection and setup experience
- Undo/redo stack with command pattern and keyboard shortcuts (Cmd+Z/Cmd+Y)
- Custom title bar replacing native window chrome with drag regions and traffic light support
- Global keyboard shortcuts (Alt+Space hotkey, Cmd+K launcher)
- Background task manager for async operations
- Connectivity state monitoring with network probes
- File logging with tracing-appender
- Capabilities registry for runtime feature detection
- Lifecycle state machine for app startup/shutdown/crash handling
- Configuration migration system for schema changes

## [0.1.0] - 2026-05-15

### Added

- **Multi-page architecture** with sidebar navigation and page routing via GPUI
- **21 built-in themes** with live hot-reloading and custom theme support
- **Internationalization (i18n)** supporting English and Chinese (zh-CN) via `es-fluent`
- **Form validation** with `gpui-form` derive macros and `koruma` validation rules
- **Command launcher** (Cmd+K) with fuzzy search across all app actions
- **macOS system tray** integration with app icon and quick-access menu
- **Secure credential storage** via OS keychain (`keyring` crate)
- **SQLite database** integration with `rusqlite` for local data persistence
- **Animated app preview** component with Three.js wireframe scenes
- **Documentation site** built with Astro Starlight
- **Custom marketing landing page** with 3D animations and glassmorphism design
- **Privacy policy** and **terms of use** pages

### Changed

- Moved web sources from `src/web` to `web` directory for cleaner project structure
- Enabled `apple-native` feature for keyring on macOS
- Switched to blocking `reqwest` for connectivity checks

### Fixed

- Animation now pauses on hover for better UX
- Added logging to secure storage operations for debugging
