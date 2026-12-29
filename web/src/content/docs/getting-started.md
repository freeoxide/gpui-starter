---
title: "Getting started with gpui-starter: install and run"
label: Getting started
description: "Install the pinned Rust nightly, clone gpui-starter, and run the GPUI desktop app on macOS, Linux or Windows. Covers feature flags and project layout."
---

To run gpui-starter, install the pinned Rust nightly and any system packages your platform needs, clone the repository, and run `cargo run`. The latest published release, v0.2.0, has only a macOS Apple Silicon DMG, so other platforms build from source.

## Prerequisites

- **Rust**: the nightly `nightly-2026-10-31`, installed with `rustup toolchain install nightly-2026-10-31`. CI and the justfile pin it because nightlies from 2026-11-01 on fail to build GPUI with error E0391. Edition 2024.
- **macOS** is the primary target. **Linux** (X11 and Wayland) and **Windows** are built and tested in CI.
- **Linux packages.** On Debian or Ubuntu, run `scripts/install-linux-deps.sh` from the checkout. CI uses it on Ubuntu 24.04. On Fedora and Arch, the script exits and prints the matching `dnf` or `pacman` command. The Nix setup is in [CONTRIBUTING.md](https://github.com/freeoxide/gpui-starter/blob/master/CONTRIBUTING.md#linux).
- **Windows**: Visual Studio Build Tools with the C++ workload. For builds from Git Bash, see the Windows section of [CONTRIBUTING.md](https://github.com/freeoxide/gpui-starter/blob/master/CONTRIBUTING.md#windows).

## Quick start

```bash
git clone https://github.com/freeoxide/gpui-starter.git gpui-app
cd gpui-app
rustup override set nightly-2026-10-31
cargo run
```

The repository has no `rust-toolchain.toml`, so `rustup override` selects the pinned nightly for this directory.

The default build has nine pages. `cargo run --no-default-features` builds the four-page minimal app, and `cargo run --all-features` builds the 25-page showcase.

To choose modules, create a project with the [project generator](/docs/cli/) instead of cloning:

```bash
cargo install gpui-starter --locked
gpui-starter new my-app --preset minimal
```

`cargo install` builds the generator from source. The [project generator page](/docs/cli/#install-the-generator) lists prebuilt binaries, which need no Rust to install. The generated project needs the Rust toolchain from [Prerequisites](#prerequisites) either way.

`--preset` takes `minimal` (4 pages), `standard` (the default, 9 pages), or `full` (25 pages). `--features music,canvas` adds modules. The command asks for confirmation before it writes files. Without a terminal, pass `--yes`.

The default app's sidebar lists nine pages: **Home**, **Form**, **Settings**, **Notifications**, **Diagnostics**, **Query Playground**, **Error Playground**, **About**, and **Sign In**. Press `Cmd+K` (`Ctrl+K` on Linux and Windows) for the command palette. Themes are in the Theme submenu of the app menu.

## Project structure

Each directory under `src/` is a layer, and a layer imports only from the layers below it. `src/CONTEXT.md` lists the order, and `tests/architecture.rs` checks it. The main files:

```text
gpui-app/
├── Cargo.toml              # Workspace root and app crate
├── build.rs                # Windows icon resource (winresource)
├── src/
│   ├── main.rs             # Entry point
│   ├── lib.rs              # Re-exports
│   ├── app/                # Startup, windows, restart
│   ├── foundation/         # Error types, ids, URL scheme, locale codes
│   ├── runtime/            # Capabilities and event queue
│   ├── shell/              # UI chrome
│   │   ├── root/           # AppRoot layout: title bar + sidebar + content
│   │   ├── page.rs         # Page enum with titles and icons
│   │   ├── menus.rs        # App menu + title-bar menus
│   │   ├── tray/           # Tray icon (macOS, Windows)
│   │   ├── route.rs        # Page routing
│   │   └── account_menu.rs # Title-bar account menu
│   ├── features/           # Pages and feature modules
│   │   ├── command_palette.rs  # Command palette (Cmd+K or Ctrl+K)
│   │   └── pages/
│   │       ├── home.rs         # Welcome page
│   │       ├── form_page.rs    # Registration form with validation
│   │       ├── settings/       # Notifications, session and developer sections
│   │       ├── about.rs        # About page
│   │       ├── diagnostics/    # Runtime diagnostics
│   │       └── notifications.rs # Notification center
│   ├── services/           # Business logic
│   │   ├── i18n.rs         # Localization helpers (rust-i18n)
│   │   ├── notifications/  # Notification backend + inbox
│   │   ├── crash_report.rs # Panic report generation
│   │   ├── telemetry/      # Telemetry with consent gate
│   │   ├── undo_stack.rs   # Generic undo/redo
│   │   └── updater/        # Update check and staged swap
│   ├── platform/           # OS abstraction
│   │   ├── filesystem/     # File system access
│   │   └── process/        # Single-instance lock
│   ├── persistence/        # SQLite database + migrations
│   ├── state/              # Config store + state migrations
│   ├── gallery/            # Component gallery (gallery feature)
│   └── ui/                 # Reusable widgets
├── themes/                 # 24 JSON theme files (hot-reloadable)
└── locales/
    ├── en.yml              # English translations
    └── zh-CN.yml           # Simplified Chinese translations
```

## What is in the default build

Rows marked with a feature name are off by default. Enable one with `cargo run --features updater`, for example.

| Feature | Details |
|---------|---------|
| Multi-page navigation | Sidebar with 9 pages, URL-style routing |
| Themes | 40 variants in 24 files, including Catppuccin, Tokyo Night, Gruvbox and Solarized. Files in `themes/` reload on save when you run from the checkout. |
| i18n | English and Simplified Chinese via rust-i18n. See [adding a language](/docs/i18n/). |
| Form validation | gpui-form and koruma, with localized labels and descriptions |
| Command launcher | Cmd+K / Ctrl+K command palette |
| Menu bar tray (`platform-pack`) | Tray icon on macOS and Windows. No tray on Linux. |
| SQLite persistence | Key-value store, error log and crash reports, with schema migrations. Settings are in `state.json`, not SQLite. |
| Secure storage | OS keyring integration for secrets |
| Auto-updater (`updater`) | Checks an update manifest, and at startup applies a staged update after verifying its Ed25519 signature. It does not download updates. |
| Undo/redo | Undo and Redo of light/dark mode changes, in the Edit menu and command palette |
| Single-instance | A second launch raises the existing window |
| Crash reporting | Panic reports saved to disk, listed in Diagnostics |
| AccessKit | Accessibility tree for screen readers |
| Telemetry | Off by default; consent-gated |

## Your first change

Open `locales/en.yml` and change `home_title`, the heading on the Home page:

```yaml
home_title: "Welcome to GPUI Starter"
```

Locale files are compiled into the binary, so run `cargo run` again.

To add a page:

1. Create the module in `src/features/pages/` and export it from `src/features/pages/mod.rs`.
2. Add a variant to `Page` in `src/shell/page.rs`, with arms in `title`, `title_key`, `host` and `icon`, and add it to `all()`. The sidebar reads `Page::all()`.
3. Add an arm to `create_page` in `src/shell/root/app_root/state.rs`.
4. Add a `nav_` key for the title to `locales/en.yml` and `locales/zh-CN.yml`.
5. Add the page to the expected list in `tests/e2e_navigation.rs`.

The [routing guide](/docs/routing/) has code for each step and covers deep links.

## Next steps

- [Themes](/docs/themes/) - customize colors or add your own theme with a JSON file
- [Internationalization](/docs/i18n/) - add new languages with YAML locale files
- [Forms](/docs/forms/) - build validated forms with gpui-form and koruma
- [Architecture](/docs/architecture/) - how entities, globals, and subscriptions work in GPUI
- [Command launcher](/docs/command-launcher/) - add your own commands to the palette
- [Testing](/docs/testing/) - write tests for views, services, and entities

New to GPUI itself? Read the [introduction to GPUI](/blog/getting-started-with-gpui/) on the blog, or compare it against other options in our [Rust GUI frameworks comparison](/blog/rust-gui-frameworks-comparison-2026/).
