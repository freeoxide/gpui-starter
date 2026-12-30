---
title: "Generate a custom GPUI desktop app with gpui-starter"
description: "How the gpui-starter project generator builds a Rust desktop app from 41 selectable modules, protects local edits with SHA-256 hashes, and ships as a CLI, TUI, and native desktop app."
date: 2026-12-13
tags: [Rust, GPUI, CLI, generator, tutorial]
draft: false
---

Copying a 25-page desktop app template works until you start deleting pages. Old dependencies, locale keys, navigation entries, and database migrations stick around. Copy the template twice and both apps collide on the same data folder, deep-link scheme, keychain entry, and single-instance lock.

The `gpui-starter` generator splits the starter into 41 selectable modules in `modules.toml`. Source files live inside the binary, so no git clone or network access is needed. You still need Rust to build the generated app. See [getting started](/docs/getting-started/) for the toolchain and system packages.

## Presets and dependency resolution

Every generated project begins from a preset or a list of modules:

| Preset | Requested | Resolved | Pages |
|---|---|---|---|
| `minimal` | 5 core-tier modules | 5 | 4: Home, Settings, About, Error Playground |
| `standard` (default, alias `default`) | 15 core and standard-tier modules | 16 | 9 |
| `full` (alias `all`) | All 41 modules | 41 | 25 |

`minimal` only ships the English locale. Add `locale-zh` if you need Simplified Chinese.

Picking a module automatically pulls in its `requires` dependencies. In `standard`, 15 requested modules expand to 16 because `sign-in` needs `auth-social`. Passing `--features music,canvas-showcase` adds `canvas` too.

Two modules also copy separate crates into the generated workspace. `auth-core` vendors `crates/gpui-auth`. `collab-canvas` vendors `demo/collab-protocol` and `demo/collab-server`, then adds a `collab-server` recipe to the generated `justfile`. That relay binds to `127.0.0.1` by default with no auth, so keep it off public networks.

Three modules have Cargo feature names that do not match their module id:

| Module id | Cargo feature |
|---|---|
| `query-playground` | `query` |
| `query-devtools-v2` | `query-devtools` |
| `telemetry-otlp` | `otlp` |

Both spellings work in every command. To locate the source tree, the generator checks `--source PATH`, then walks up looking for a folder with `modules.toml` and `src/` (without `.gpui-starter.json`), and falls back to the copy embedded in the binary.

## App identity and icons

Each generated app gets its own runtime identity. `tools/cli/src/identity.rs` rewrites every form of GPUI Starter's name inside copied `src/` files, `build.rs`, and icon filenames:

| Item | Value |
|---|---|
| Bundle ID | `--app-id`, or `com.example.<crate name>` |
| Link scheme | `<crate name>://` |
| Data folder | Derived from the app name (includes the bundle ID on macOS and Windows) |
| Home override env var | `<CRATE_NAME>_HOME` |
| Keychain entry | `<crate name>.auth` |
| Single-instance lock | `<bundle ID>.instance` |

Pass `--app-id` and `--icon` to `new`, `regen`, `wizard`, or `app`:

```bash
gpui-starter new my-app --preset standard --app-id org.example.myapp --icon ./logo.svg --yes
```

A bundle ID needs two or more dot-separated labels, each starting with an ASCII letter. `--icon` accepts a square SVG or a square PNG (at least 512 pixels). The generator writes `<crate name>.icns` for macOS, `<crate name>.ico` for Windows (`build.rs` embeds it), and hicolor PNGs for Linux (plus a scalable SVG if given one) into `assets/app-icon/`.

Every generated project includes `just macos-app` to build and ad-hoc sign a `.app` bundle, and `just linux-install` to install the binary, icons, and desktop entry under `~/.local` or `PREFIX` with the link scheme registered.

## Protecting local edits with SHA-256 tracking

Generated projects store `.gpui-starter.json` (schema version 1, no timestamps) at the root. It holds requested and resolved modules, migration tombstones, and a SHA-256 hash for every tracked file. `Cargo.lock` is never tracked.

Before `add`, `remove`, or `regen` writes or deletes a tracked file, it checks the disk copy against its saved hash. Edited, deleted, symlinked, or unreadable files trigger exit code `3` and leave the folder untouched. Untracked files stay put. Use `--force` only to overwrite or delete tracked edits.

Changes run as journaled transactions using `.gpui-starter.lock`, `<project>.gpui-starter-staging/`, and `.gpui-starter.journal.json`. Failed writes roll back, and the next mutating command recovers interrupted runs.

```bash
gpui-starter add music canvas-showcase --project my-app --dry-run --json
gpui-starter add music canvas-showcase --project my-app --yes
gpui-starter remove canvas --project my-app --with-dependents --yes
gpui-starter regen --project my-app --yes
```

| Flag or command | What it does |
|---|---|
| `--dry-run` | Prints planned changes without writing files or recovering a pending transaction |
| `--json` | Outputs JSON. Mutating commands with `--json` need `--yes` or `--dry-run` |
| `--yes` | Skips the `Apply? [y/N]` prompt (required when stdin is non-interactive) |
| `remove` | Refuses core-tier modules and modules needed by another selected module unless `--with-dependents` is passed. Saves removed migration versions in `migration_tombstones` |
| `regen` | Re-resolves stored `requested_modules` against the current source and manifest, and accepts `--app-id` and `--icon` |

`list` and `status` are read-only. See the [generator documentation](/docs/cli/) for all flags and exit codes, and the [architecture overview](/docs/architecture/) for how the generated app is layered.

## Three interfaces in one binary

Prebuilt binaries from [download](/download/) (along with `cargo binstall gpui-starter`, `npx gpui-starter@latest`, and the install scripts) include a CLI, a TUI wizard, and a desktop app in one file.

The CLI provides `new`, `add`, `remove`, `list`, `status`, and `regen`:

| Exit code | Meaning |
|---|---|
| `0` | Ok |
| `1` | I/O failure |
| `2` | Usage or resolution error |
| `3` | Modified tracked file |

`gpui-starter wizard [name]` (alias `tui`, or `gpui-starter` with no arguments) opens a two-step terminal picker with mouse support. Step one asks for app name, bundle ID, and icon. Step two groups modules from the manifest below a `Minimal` / `Standard` / `Full` preset bar (`1`, `2`, `3`, or click a preset pill). Click a row or press `Space` to toggle a module, scroll with the mouse wheel, press `Enter` to apply without a second prompt, and press `q` or `Esc` to quit.

`gpui-starter app [name]` launches the native desktop app, built with NSH (`ui/App.tsx` and an embedded `ui/bundle.js`) and `nsh-form`. It uses native OS controls:

| Platform | Minimum version | Controls |
|---|---|---|
| macOS | 14+ | `NSButton`, `NSSegmentedControl`, `NSTextField` |
| Linux | GTK 4.14, glibc 2.39+ | `gtk::Button`, `gtk::CheckButton`, `gtk::ToggleButton`, `gtk::Entry` |
| Windows | 10 1809+ | Win32 `BUTTON`, `EDIT` |

Edited tracked files block changes in the desktop app because it has no `--force` flag. When compiling from source, pass `--no-default-features` to drop the wizard and desktop app.
