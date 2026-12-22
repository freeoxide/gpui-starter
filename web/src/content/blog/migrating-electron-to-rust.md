---
title: "Migrating an Electron app to Rust and GPUI: a guide"
description: "Plan a move from Electron to Rust and GPUI: what maps across, what you must rebuild, how to port data, state, IPC and UI, and when Tauri is a better fit."
date: 2026-06-05
updated: 2026-12-22
tags: [Electron, Rust, migration]
draft: false
---

Moving from Electron to GPUI is a rewrite of the interface: HTML, CSS and React components do not carry over. Your data model, SQL schema, routes and translations do. If you want to keep the frontend and replace only the backend, migrate to Tauri instead.

## Decide whether to migrate

Measure first. Record bundle size, memory across all processes and time to first window, then find out what causes the numbers. Electron's [performance guide](https://www.electronjs.org/docs/latest/tutorial/performance) covers fixes that need no rewrite.

GPUI suits an app whose team writes Rust and which needs custom rendering or wants to drop the webview. It is a poor fit if you rely on npm UI libraries, embed web content or cannot absorb breaking changes: [GPUI is pre-1.0](https://docs.rs/crate/gpui/0.3.0). [Electron vs Tauri vs GPUI](/blog/electron-vs-tauri-vs-gpui/) compares the options.

## What each Electron piece becomes

The right-hand column names files and features in [GPUI Starter](https://github.com/freeoxide/gpui-starter).

| Electron | GPUI and Rust | In GPUI Starter |
|---|---|---|
| `BrowserWindow` | `cx.open_window` | `src/app/window.rs` |
| React component | Struct implementing `Render` | `src/features/pages/` |
| CSS | Style methods on elements | `themes/*.json` for colours |
| Redux or Zustand store | `Entity<T>` or a GPUI global | `src/state/config_store.rs` |
| Router | Enum and `match` | `src/shell/page.rs`, `src/shell/route.rs` |
| `ipcMain` and `ipcRenderer` | Direct function calls | Not needed |
| i18next JSON | rust-i18n YAML | `locales/en.yml` |
| `safeStorage` | `keyring` crate | `src/services/secure_storage.rs` |
| SQLite Node module | `rusqlite` | `src/persistence/sqlite/` |
| Chrome DevTools | Element inspector | `devtools` feature |

## Step 1: port the data layer

Start with storage because you can test it without a UI. Keep the SQL schema, move queries to `rusqlite` and run them against a copy of a real user database.

```rust
use rusqlite::{Connection, Result};

fn migrate(conn: &Connection) -> Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS contacts (
            id INTEGER PRIMARY KEY,
            name TEXT NOT NULL,
            email TEXT NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_contacts_email ON contacts(email);",
    )
}
```

`rusqlite` does not check SQL at compile time, so cover each query with a test. Secrets encrypted by Electron's [`safeStorage`](https://www.electronjs.org/docs/latest/api/safe-storage) are not readable through `keyring`. Export them from the old app or ask users to sign in again.

## Step 2: move state into entities

State lives in structs owned by GPUI and reached through `Entity<T>` handles. Text inputs have their own state entity. This form uses the gpui-kit 1.0 components:

```rust
use gpui_kit::component::button::Button;
use gpui_kit::component::input::{Input, InputState};
use gpui_kit::*;

struct ContactForm {
    name: Entity<InputState>,
    saved_name: Option<SharedString>,
}

impl ContactForm {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            name: cx.new(|cx| InputState::new(window, cx).placeholder("Name")),
            saved_name: None,
        }
    }
}

impl Render for ContactForm {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .gap_3()
            .child(Input::new(&self.name))
            .child(Button::new("save").label("Save").on_click(cx.listener(
                |this, _event, _window, cx| {
                    this.saved_name = Some(this.name.read(cx).value());
                    cx.notify();
                },
            )))
    }
}
```

Unlike a React state setter, changing a field does not redraw anything. Call `cx.notify()` after the change. For validation, see the [forms guide](/docs/forms/).

## Step 3: replace IPC with function calls

There is no renderer boundary, so a click handler can call your service code directly. Keep slow work off the UI thread: use `cx.background_spawn` for the work and `cx.spawn` to bring the result back to the entity.

Removing IPC also removes a security boundary. An Electron renderer is sandboxed; a GPUI view runs with the full rights of the process.

## Step 4: rebuild screens

Port the navigation shell first, then one screen at a time. List the npm widgets you use and check [gpui-component](https://docs.rs/crate/gpui-component/1.0.0) for a match. It has inputs, date pickers, tables, charts, dialogs and a code editor. Budget time for anything missing.

GPUI Starter includes an element inspector: run `cargo run --features devtools` and press Cmd+Alt+I on macOS or Ctrl+Alt+I elsewhere. It does not replace Chrome's profiler or network panel.

## Step 5: packaging and updates

You still need signing, notarization and an installer for each platform. GPUI Starter has a release workflow in `.github/workflows/release.yml` that you can adapt.

It does not include an equivalent of `electron-updater`. The opt-in `updater` feature checks an Ed25519-signed manifest and applies an update that is already staged, but it does not download one. See the [updater docs](/docs/auto-updater/).

## Run both versions during the move

Keep the Electron app as the reference for behaviour. Give the new app its own data directory, import from the old one and leave the original files alone until the release has settled.

## Start from a template

Install the generator and create a project (GPUI Starter pins the toolchain `nightly-2026-10-31`):

```sh
rustup toolchain install nightly-2026-10-31
cargo +nightly-2026-10-31 install --git https://github.com/freeoxide/gpui-starter create-gpui-starter --locked
create-gpui-starter new my-app
cd my-app
cargo +nightly-2026-10-31 run
```

The default `standard` preset has 9 pages, 24 theme files, English and Simplified Chinese through rust-i18n, validated forms, a command launcher and SQLite storage. The tray (`platform-pack`, macOS and Windows) and the updater (`updater`) are opt-in modules. See [Getting started](/docs/getting-started/) and the [CLI reference](/docs/cli/).
