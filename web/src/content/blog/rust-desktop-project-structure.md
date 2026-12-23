---
title: "How to structure a Rust desktop app: folders and layers"
description: "A folder structure for Rust desktop apps: a thin main.rs, eleven layered modules, import rules enforced by a test, and when to split code into crates."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, architecture, guide]
draft: false
---

Put the code in a library crate with a thin `main.rs`, group modules by responsibility, and let each layer import only from the layers below it. A test can enforce that last rule. This post shows the layout [gpui-starter](https://github.com/freeoxide/gpui-starter) uses, a GPUI template with several hundred source files, and what to keep for a smaller app.

## The folder layout

```tree
src/
  main.rs         calls into the library
  lib.rs          declares the modules
  app/            startup, windows, reload
  shell/          title bar, sidebar, status bar, menus, routes
  gallery/        component showcase
  features/       pages, command launcher, larger features
  services/       notifications, storage, telemetry, i18n, tasks
  state/          saved settings, migrations, validation
  persistence/    SQLite migrations
  ui/             reusable widgets, canvas, floating windows
  platform/       files, processes, IPC, input per OS
  runtime/        event queue, capabilities, frame timing
  foundation/     errors, IDs, time
tests/            integration tests
crates/           code with its own API and tests
```

## Which layer can import which?

From lowest to highest:

```text
foundation, runtime, platform, ui, persistence, state,
services, features, gallery, shell, app
```

A module may import from any layer to its left. `services` can use `state`, but `state` cannot use `services`. There is one exception: any layer may use the page and route types in `shell/page.rs` and `shell/route.rs`.

When a lower layer has to trigger something above it, the upper layer registers a handler. In gpui-starter, `app/init.rs` calls `commands::set_handler`, so `services/commands.rs` can run a command without importing the shell.

## Enforce the rule with a test

Import rules that live only in a document get broken. `tests/architecture.rs` scans the source and fails on an upward import. The idea fits in a few lines:

```rust
const LAYERS: &[&str] = &["foundation", "platform", "state", "services", "features", "app"];

#[test]
fn layers_only_import_downward() {
    for (rank, layer) in LAYERS.iter().enumerate() {
        for file in rust_files(&format!("src/{layer}")) {
            let source = std::fs::read_to_string(&file).unwrap();
            for upper in &LAYERS[rank + 1..] {
                assert!(
                    !source.contains(&format!("crate::{upper}::")),
                    "{} imports from {upper}",
                    file.display()
                );
            }
        }
    }
}
```

`rust_files` is a small helper that lists `.rs` files under a directory.

## What goes in each folder

**`main.rs` and `lib.rs`.** Integration tests in `tests/` can only use a library crate, so real code belongs in `lib.rs` and its modules. In gpui-starter, `main.rs` has one call, `gpui_starter::web::bootstrap()`, which checks for another instance, starts GPUI and opens the window.

**`shell/`** is what stays on screen whichever page is open. Routing lives here because the shell switches pages.

**`features/`** holds what users would name: a page, the command launcher, the menu bar charts. State used by two features moves down to `services/` or `state/`.

**`services/`** is app logic without pages: storage, notifications, telemetry, undo. Many are a GPUI `Global` plus functions that take `cx`. [GPUI state management](/blog/state-management-gpui-entities/) explains when a global fits.

**`state/`** defines the saved settings and how to load, validate and migrate them. See [configuration patterns](/blog/rust-desktop-configuration-patterns/).

**`platform/`** isolates OS differences, so `#[cfg(target_os = "...")]` does not spread through the app.

**`ui/`** has widgets that know nothing about the app. If a widget needs a settings type, pass it a plain value instead.

**`foundation/`** replaces `utils.rs`. It has error types, typed IDs and time helpers, and imports nothing from the app.

## Start smaller

A new app does not need eleven folders. Four cover most of it:

```tree
src/
  main.rs
  lib.rs
  app.rs          startup and windows
  pages/          one file per page
  services/       storage, network
  ui/             shared widgets
```

Add a layer when you have code that does not fit, not before. The gpui-starter [generator](/docs/cli/) can also create a smaller project with only the modules you choose.

## When to split into crates

Split a module into its own crate when it has a clear API, does not depend on the app, and is worth testing alone. In gpui-starter that is `crates/gpui-auth`, the sign-in library, along with the collaboration demo's protocol and server:

```toml
[workspace]
members = [
    "demo/collab-protocol",
    "demo/collab-server",
    "demo/full",
    "demo/simple",
    "crates/gpui-auth",
]
default-members = ["."]
```

Smaller crates can also shorten rebuilds, because Cargo does not recompile crates that did not change. The cost is more `Cargo.toml` files and public APIs to maintain. Splitting before the boundaries are stable means moving code across crates repeatedly.

## Put tests next to the code

gpui-starter keeps unit tests in a sibling file, so source files stay short while tests can still reach private items:

```rust
#[cfg(test)]
#[path = "undo_stack.test.rs"]
mod undo_stack_test;
```

[Testing GPUI applications](/blog/testing-gpui-applications/) covers what to test at each level.

## Common mistakes

- **HTTP calls inside pages.** Each page ends up with its own client and error handling. Put the client in a service.
- **A `state/` folder for everything.** State used by one page belongs to that page.
- **A plugin system for three plugins.** Call the modules directly until there is a real second use.

The full layer rules are in `src/CONTEXT.md` in the repository, and the [architecture docs](/docs/architecture/) cover state and performance.
