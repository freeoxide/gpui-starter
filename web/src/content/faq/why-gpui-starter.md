---
question: "Why use gpui-starter instead of starting from scratch?"
description: "It gives you routing, 24 theme files, i18n, form validation, credential storage and SQLite in the default build, so you start on your own features."
category: "Getting Started"
order: 2
---

Use it to skip writing page routing, theme switching, form validation, credential storage and i18n before your own features. gpui-starter ships these in its default build. The system tray and the auto-updater are not in the default build. Enable them with the `platform-pack` and `updater` features, or use `full`.

## What you get

- **Navigation.** Multi-page routing with a sidebar. See the [routing docs](/docs/routing/).
- **Themes.** 24 built-in themes with live switching. Add a theme by placing a JSON file in `themes/`. Theme files are embedded at build time. When you run from a checkout, edits in `themes/` apply without a restart. See [themes](/docs/themes/).
- **i18n.** English (`en`) and Chinese (`zh-CN`), using rust-i18n and YAML files in `locales/`. A new language needs a YAML file, a locale constant in `src/foundation/identity.rs`, and entries in `KNOWN_LOCALES` (`src/state/config_validation.rs`) and `AppConfig::normalized()` (`src/state/config_store.rs`), plus menu, Settings and first-run buttons. See [adding a language](/faq/internationalization/).
- **Forms.** Validation with `gpui-form` and koruma validators (`form` feature, on by default). The example is `src/features/pages/form_page.rs`. See [forms](/docs/forms/).
- **Command palette.** Cmd+K (macOS) or Ctrl+K (Linux, Windows) opens a fuzzy-search launcher. See [command launcher](/docs/command-launcher/).
- **Secure storage.** Credentials go to the OS credential store through the `keyring` crate. On Linux they are cleared on reboot. See [secure storage](/docs/secure-storage/).
- **SQLite.** Local data through rusqlite (`storage-sqlite`, on by default).
- **Auto-updater** (`updater`, in `full`). Checks a manifest URL that you configure and notifies when a newer version is listed. It does not download updates. It applies an update that is already staged on disk, after its Ed25519 signature verifies. See [auto-updater](/docs/auto-updater/).
- **System tray** (`platform-pack`, in `full`). macOS and Windows only.
- **Global hotkeys.** Alt+Space opens the launcher from any application. macOS and Windows only. See [keyboard shortcuts](/faq/keyboard-shortcuts/).
- **Also included:** custom titlebar, single-instance enforcement, native notifications, undo/redo, AccessKit accessibility, crash reporting, and a diagnostics page (`diagnostics`, on by default).

## Structure

All app code is in `src/`. Every dependency is listed in `Cargo.toml`, and the auth code lives in the separate `crates/gpui-auth` crate. See the [architecture guide](/docs/architecture/).

## When it fits

The starter pays off when you would otherwise rebuild the pieces above. If your app is a single window with no navigation or settings, a bare `cargo init` with the `gpui` crate is lighter. If you are coming from Electron or Tauri, see the [Electron migration guide](/blog/migrating-electron-to-rust/) and [GPUI vs Tauri](/blog/gpui-vs-tauri-framework/).

## Get started

```bash
git clone https://github.com/freeoxide/gpui-starter.git my-app
cd my-app
cargo run
```

`cargo run` builds the standard feature set. Add `--features full` for the tray, the updater and the showcase pages. To leave out parts you do not need, create the project with the [`gpui-starter` project generator](/docs/cli/). The [getting started guide](/docs/getting-started/) covers the first steps.
