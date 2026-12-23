---
title: "Rust GUI best practices for desktop apps in 2026"
description: "A checklist for building desktop apps in Rust: architecture, state, async work, testing, errors, accessibility, translation, themes and dependencies."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, GUI, best-practices]
draft: false
---

The practices that matter most in a Rust GUI app are keeping logic out of views, never blocking the main thread, handling errors without panicking, and planning for keyboard users and translation from the start. This page is a checklist with a short reason for each item and a link to the detail. Code examples use GPUI 0.3.0, but the advice applies to other Rust frameworks too.

## Keep logic out of views

Put rules, parsing and calculations in plain Rust with no GUI imports:

```rust
pub fn parse_port(input: &str) -> Result<u16, PortError> {
    let port: u16 = input.trim().parse().map_err(|_| PortError::NotANumber)?;
    if port < 1024 {
        return Err(PortError::Reserved);
    }
    Ok(port)
}
```

You can test this without a window, reuse it in a CLI, and keep it if you change frameworks. [Project structure](/blog/rust-desktop-project-structure/) shows how to arrange folders around the idea.

## Give each piece of state one owner

- Store a value once. Copies drift apart.
- Compute what you can from existing state instead of storing it.
- Represent loading and failure as types, so a view cannot forget them:

```rust
pub enum Remote<T> {
    Loading,
    Loaded(T),
    Failed(String),
}
```

In GPUI, [state management](/blog/state-management-gpui-entities/) covers when to use an entity, a global or plain data.

## Never block the main thread

File reads, queries and heavy parsing belong on a background thread. Store the task so it is cancelled with its view:

```rust
pub fn refresh_users(&mut self, cx: &mut Context<Self>) {
    self.users = Remote::Loading;
    cx.notify();

    self.refresh_task = Some(cx.spawn(async move |this, cx| {
        let result = cx.background_spawn(async move { load_users() }).await;
        this.update(cx, |this, cx| {
            this.users = match result {
                Ok(users) => Remote::Loaded(users),
                Err(error) => Remote::Failed(error.to_string()),
            };
            cx.notify();
        })
        .ok();
    }));
}
```

[Async patterns](/blog/rust-desktop-async-patterns/) covers timeouts, debouncing and Tokio.

## Measure before optimizing

Profile a release build and fix the largest cost. The usual ones are blocking work, rendering rows that are off screen, and computing data inside `render`. See [how to profile](/blog/rust-desktop-performance-profiling/) and [how to fix what you find](/blog/rust-desktop-performance-guide/).

## Test behaviour, not pixels

Write most tests as plain unit tests. Add framework tests for state changes, timers and key bindings, and use temporary directories with real files for storage. [Testing GPUI applications](/blog/testing-gpui-applications/) has examples of each.

## Handle errors without panicking

- Return `Result` from logic, and decide in the UI how to show a failure.
- Avoid `unwrap()` on anything that depends on the user, the disk or the network.
- Show errors next to what failed, and offer a retry where one makes sense.
- Install a panic hook that writes a report. The hook records the panic but does not recover from it, so save user data as it changes and not only on exit.

See [debugging techniques](/blog/rust-desktop-debugging-techniques/) and [error boundaries](/docs/error-boundaries/).

## Make it work without a mouse

- Every action should be reachable from the keyboard, with a visible focus indicator.
- Give icon-only buttons an accessible name.
- Support reduced motion and system text settings where your framework exposes them.
- Try the main flows with VoiceOver on macOS, Narrator or NVDA on Windows, and Orca on Linux.

Screen reader support differs between Rust GUI frameworks, so check it before you choose one. The [accessibility guide](/blog/rust-desktop-accessibility-guide/) covers the common approach.

## Keep text in translation files

Moving strings out later means touching every view. Start with keys, even for one language. gpui-starter uses `rust-i18n` with YAML files:

```yaml
# locales/en.yml
settings_title: Settings
```

Do not build sentences by joining fragments, because word order differs between languages. Leave room for longer text. If you need detailed plural and gender rules, look at [Fluent](https://projectfluent.org). See the [i18n docs](/docs/i18n/).

## Use semantic theme colours

Refer to roles, such as background or danger, and not to hex values in views:

```rust
fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
    let theme = cx.theme();
    div()
        .bg(theme.background)
        .text_color(theme.foreground)
        .border_color(theme.border)
        .child("Saved")
}
```

`cx.theme()` here is from gpui-component's `ActiveTheme` trait. Dark mode and high-contrast themes then need no view changes. See the [themes docs](/docs/themes/).

## Save data safely

Write settings atomically, version the file format, and set damaged files aside instead of overwriting them. Keep tokens in the OS credential store. See [configuration patterns](/blog/rust-desktop-configuration-patterns/) and [secure storage](/docs/secure-storage/).

## Check what you ship

- Commit `Cargo.lock`.
- Run `cargo audit` or `cargo deny` in CI to find known vulnerabilities and unwanted licences.
- Look at `cargo tree` before adding a crate, and disable default features you do not use.
- Crates that build C or C++ code make cross-compiling harder, so check for them early.
- Test on every OS you support. Fonts, window controls and shortcuts all differ.

## A template that starts here

[gpui-starter](https://github.com/freeoxide/gpui-starter) is a GPUI template with layered modules, themes, translations, notifications, SQLite storage and tests. [Getting started](/docs/getting-started/) covers installation and the pinned toolchain it needs.
