---
title: "gpui-starter docs: Rust desktop app template for GPUI"
label: Overview
description: "Documentation index for gpui-starter, a Rust desktop app template on GPUI: build commands, feature flags, key source files, and a guide for each subsystem."
---

## What is gpui-starter

gpui-starter is a Rust starter for [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui), the GPU-accelerated UI framework behind the Zed editor. The default build includes multi-page navigation, 40 theme variants, English and Simplified Chinese, form validation, a command launcher, SQLite storage, secure storage in the OS keyring, crash reports, and AccessKit support.

The `full` feature adds the 25-page showcase, the tray (macOS and Windows), Windows deep-link registration, and the updater. The app crate is not on crates.io. Clone the [repository](https://github.com/freeoxide/gpui-starter) or create a project with the [project generator](/docs/cli/).

## Quick start

```bash
git clone https://github.com/freeoxide/gpui-starter.git gpui-app
cd gpui-app
rustup toolchain install nightly-2026-10-31
rustup override set nightly-2026-10-31
cargo run
```

The default build (`standard` feature) opens nine pages: Home, Form, Settings, Notifications, Diagnostics, Query Playground, Error Playground, About, and Sign In. `cargo run --no-default-features` builds a minimal app with four core pages: Home, Settings, Error Playground, and About. `cargo run --all-features` builds all 25 pages.

Prerequisites are in the [getting started guide](/docs/getting-started/). To generate a project with only the modules you want, use the [project generator](/docs/cli/).

## Where to find things in the repository

| Path | What it holds |
|------|---------------|
| `AGENTS.md` | Task index and repository rules for coding agents |
| `src/CONTEXT.md` | Source layers and import rules |
| `Cargo.toml` | Feature flags: `standard` (default), `full`, and one per optional module |
| `modules.toml` | Files, feature, pages and locale keys of each module, read by the generator |
| `src/app/init.rs` | Startup order, global actions and key bindings |
| `src/shell/page.rs`, `src/shell/route.rs` | Pages and deep links |
| `src/services/commands.rs` | Command registry |
| `src/state/config_store.rs` | `AppConfig`, saved as `state.json` |
| `CONTRIBUTING.md` | Checks to run, and steps for adding a page, command, theme or locale |

## Feature overview

### Navigation

The sidebar lists the pages and highlights the active one. See [routing](/docs/routing/) for the `Page` enum and deep links.

### Themes

The 40 theme variants are stored in 24 JSON files in `themes/`, which are compiled into the binary. Examples include Catppuccin Mocha, Ayu Dark, and Gruvbox Dark. In a source checkout, the app also watches `themes/` and reloads a theme when its file changes. See the [themes guide](/docs/themes/) for the JSON format.

### Internationalization

Translations are YAML files in `locales/`, loaded by rust-i18n with `en` as the fallback. Builds from the repository include English and Simplified Chinese (`zh-CN`). Generated projects get `zh-CN` through the `locale-zh` module, which the `minimal` preset leaves out. A message id with no translation renders as the id itself. See the [i18n guide](/docs/i18n/).

### Form validation

Forms are built on gpui-form and koruma. A model struct derives `GpuiForm` and `Koruma`; the form page in `src/features/pages/form_page.rs` is a working example. See the [forms guide](/docs/forms/).

### Command launcher

Press **Cmd+K** (**Ctrl+K** on Linux and Windows) to open the search overlay. It filters the entries in `REGISTRY` in `src/services/commands.rs`. See the [command launcher guide](/docs/command-launcher/) for adding a command.

### Data persistence

SQLite through rusqlite, with SQLite compiled in. The `storage-sqlite` feature is part of the standard build. Migrations run at startup and create the `kv_store`, `error_log`, and `crash_reports` tables.

### Secure storage

Tokens and credentials go in the OS keyring: macOS Keychain, Linux kernel keyutils, or Windows Credential Manager. Keep them out of SQLite. The [secure storage guide](/docs/secure-storage/) describes the pattern of storing opaque IDs in SQLite.

### Updater

The updater needs the `updater` feature, which is part of `full` and not the standard build. It checks a manifest and reports a newer version. It does not download the update.

Automatic checks run five seconds after startup and every four hours, and are off by default. They need `update_check_on_startup` set to `true` in the config and a manifest URL from the `GPUI_UPDATE_MANIFEST_URL` environment variable at build time.

At launch, the app applies an update that something else has staged through `pending-swap.json` in the updates directory. It verifies the file's Ed25519 signature against `src/services/updater_public_key.bin`, and refuses a marker that has no signature or is not newer than the running build. See the [auto-updater guide](/docs/auto-updater/).

### Crash reports

A panic writes a JSON report to `crash_reports/` in the app data directory. The report holds the panic message, backtrace, recent errors, app version, OS, and architecture. Home directory paths are scrubbed. See the [crash reporting guide](/docs/crash-reporting/).

### Notifications

Desktop notifications, plus an in-app inbox. The inbox is saved to `state.json` and is restored at launch. See the [notifications guide](/docs/notifications/).

### Accessibility and testing

Accessibility uses AccessKit through gpui-kit. The [testing guide](/docs/testing/) covers unit tests, `TestAppContext`, and snapshot tests.

## Documentation pages

| Page | What it covers |
|------|---------------|
| [Getting started](/docs/getting-started/) | Prerequisites, quick start, project structure |
| [Project generator](/docs/cli/) | Installing the generator, creating projects, modules |
| [Architecture](/docs/architecture/) | GPUI API patterns, state, ownership, task lifecycle |
| [Routing](/docs/routing/) | The `Page` enum, render dispatch, deep links, adding a page |
| [Themes](/docs/themes/) | Theme families, theme JSON, hot-reload, runtime switching |
| [i18n](/docs/i18n/) | Locale files, adding a language, translations in views |
| [Forms](/docs/forms/) | Form models, validation rules, localized messages, submission |
| [Command launcher](/docs/command-launcher/) | Command registry, availability, execution, adding a command |
| [Secure storage](/docs/secure-storage/) | Platform credential stores, API, redaction |
| [Notifications](/docs/notifications/) | Backends, permissions, inbox, sending |
| [Testing](/docs/testing/) | Unit tests, `TestAppContext`, async and snapshot tests |
| [Performance](/docs/performance/) | Render and notify patterns for GPUI views |
| [Undo and redo](/docs/undo-redo/) | The undo stack and adding a reversible action |
| [Auto-updater](/docs/auto-updater/) | Update manifest, signatures, staged swap |
| [Crash reporting](/docs/crash-reporting/) | Panic reports and what they contain |
| [Error handling](/docs/error-boundaries/) | The error surface, the fallback page, and what a panic does |
| [Diagnostics](/docs/diagnostics/) | The runtime diagnostics page |
| [Single instance](/docs/single-instance/) | Instance lock and link forwarding |
| [Telemetry](/docs/telemetry/) | Telemetry and its consent setting |
| [gpui-query](/docs/gpui-query/) | Query caching with gpui-query |
| [Real-time collaboration](/docs/websocket/) | The Socket.IO shared canvas demo |

## Blog

- [Getting started with GPUI: Hello World to async](/blog/getting-started-with-gpui/)
- [From GPUI prototype to production: what to change](/blog/scaling-gpui-prototype-to-production/)
- [GPUI themes: JSON files, custom colors and hot reload](/blog/theme-system-gpui-tutorial/)
- [Build a command palette in Rust with GPUI](/blog/command-palette-rust-tutorial/)
