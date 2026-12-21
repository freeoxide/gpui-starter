---
title: Getting Started
description: Clone, build, and run gpui-starter in under two minutes. Covers prerequisites, project structure, and first steps.
---

## Prerequisites

- **Rust** pinned toolchain `nightly-2026-10-31` ([install via rustup](https://rustup.rs); CI and the justfile use it). The project uses Rust edition 2024.
- **macOS** is the primary target. **Linux** (X11 + Wayland) and **Windows** compile but may have gaps.
- On Linux you need the dev packages from the root README (compiler/pkg-config, fontconfig/freetype, Wayland/X11/XCB development libraries, OpenSSL, Vulkan headers/loader) — or run `./scripts/install-linux-deps.sh`.

## Quick start

```bash
git clone https://github.com/freeoxide/gpui-starter.git gpui-app
cd gpui-app
cargo run
```

First build takes 2-5 minutes because GPUI compiles from source. Subsequent builds are incremental and finish in seconds.

To start with fewer or more modules than the default, generate a project with the [CLI](/docs/cli/) instead of cloning:

```bash
cargo install --git https://github.com/freeoxide/gpui-starter create-gpui-starter --locked
create-gpui-starter new my-app --preset minimal
```

When the default app opens you will see a sidebar with nine pages: **Home**, **Form**, **Settings**, **Notifications**, **Diagnostics**, **Query Playground**, **Error Playground**, **About**, and **Sign In**. Press `Cmd+K` (or `Ctrl+K` on Linux/Windows) to open the command palette. Switch themes from the app menu (Theme submenu) to see all 40 variants across the 24 theme files.

## Project structure

The codebase is split into four layers: shell (UI chrome), features (pages), services (business logic), and platform (OS abstraction).

```
gpui-app/
├── Cargo.toml              # Workspace root: the app crate (gpui-query is an external dependency)
├── build.rs                # Windows icon resource (winresource)
├── src/
│   ├── main.rs             # Entry point
│   ├── lib.rs              # Re-exports
│   ├── app/                # Lifecycle hooks
│   ├── shell/              # UI chrome
│   │   ├── root/            # AppRoot layout: title bar + sidebar + content
│   │   ├── page.rs         # Page enum with titles and icons
│   │   ├── menus.rs         # App menu + title-bar menus
│   │   ├── route.rs        # Page routing
│   │   └── account_menu.rs  # Title-bar account menu
│   ├── features/           # Pages and feature modules
│   │   ├── command_palette.rs  # Cmd+K command palette
│   │   └── pages/
│   │       ├── home.rs         # Welcome page
│   │       ├── form_page.rs    # Registration form with validation
│   │       ├── settings/      # Dark mode, language, notifications
│   │       ├── about.rs        # About page
│   │       ├── diagnostics/   # Runtime diagnostics
│   │       └── notifications.rs # Notification center
│   ├── services/           # Business logic
│   │   ├── i18n.rs         # Localization helpers (rust-i18n)
│   │   ├── notifications/  # Notification backend + inbox
│   │   ├── crash_report.rs # Panic report generation
│   │   ├── telemetry/     # Telemetry with consent gate
│   │   ├── undo_stack.rs   # Generic undo/redo
│   │   └── updater/       # Auto-update with Ed25519 signing
│   ├── platform/           # OS abstraction
│   │   ├── desktop_shell/  # Tray icon (macOS)
│   │   ├── filesystem/     # File system access
│   │   ├── process/        # Single-instance lock
│   ├── persistence/        # SQLite database + migrations
│   ├── state/              # Config store + state migrations
│   ├── ui/                 # Reusable components, widgets, forms
├── themes/                  # 24 JSON theme files (hot-reloadable)
└── locales/
    ├── en.yml               # English translations
    └── zh-CN.yml            # Simplified Chinese translations
```

## What you get

| Feature | Details |
|---------|---------|
| Multi-page navigation | Sidebar with 9 pages, URL-style routing |
| 24 themes | Catppuccin, Tokyo Night, Gruvbox, Solarized, and more. Hot-reload on file save. |
| i18n | English + Simplified Chinese via rust-i18n. Add languages by dropping a YAML file into `locales/`, registering the locale in `KNOWN_LOCALES`, and adding it to `AppConfig::normalized()`. |
| Form validation | gpui-form + koruma with localized error messages |
| Command launcher | Cmd+K / Ctrl+K spotlight search across all actions |
| macOS tray (platform-pack) | Menu bar icon with global hotkey |
| SQLite persistence | Schema migrations, config store, crash reports |
| Secure storage | OS keyring integration for secrets |
| Auto-updater (updater feature) | Update checks against a signed manifest; signed-marker swap at startup |
| Undo/redo | Generic undo stack wired into forms and settings |
| Single-instance | Second launch focuses the existing window |
| Crash reporting | Panic reports saved to disk, viewable in Diagnostics |
| AccessKit | Accessibility tree for screen readers |
| Telemetry | Optional, consent-gated, opt-in from Settings |

## Your first change

Open `src/features/pages/home.rs` and change the welcome text:

```rust
// src/features/pages/home.rs
fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    div()
        .p_4()
        .child("Hello from gpui-starter!") // <- change this line
}
```

Save the file. If you used `cargo watch -x run` or `cargo run`, the recompile finishes in a few seconds and you see the updated text.

To add a new page, create a file in `src/features/pages/`, register it in the `Page` enum inside `src/shell/page.rs`, and add a sidebar entry. The [routing guide](/docs/routing/) walks through the full process.

## Next steps

- [Themes](/docs/themes/) - customize colors or add your own theme with a JSON file
- [Internationalization](/docs/i18n/) - add new languages with YAML locale files
- [Forms](/docs/forms/) - build validated forms with gpui-form and koruma
- [Architecture](/docs/architecture/) - how entities, globals, and subscriptions work in GPUI
- [Command launcher](/docs/command-launcher/) - wire custom actions into the Cmd+K palette
- [Testing](/docs/testing/) - write tests for views, services, and entities

New to GPUI itself? Read the [introduction to GPUI](/blog/getting-started-with-gpui/) on the blog, or compare it against other options in our [Rust GUI frameworks comparison](/blog/rust-gui-frameworks-comparison-2026/).
