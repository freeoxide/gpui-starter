---
title: "How to test GPUI apps: unit, entity and window tests"
description: "Test a Rust GPUI app without a display: plain unit tests, gpui::test with TestAppContext, fake timers, window tests, hand-written fakes and insta snapshots."
date: 2026-05-11
updated: 2026-12-22
tags: [Rust, GPUI, testing]
draft: false
---

Test a GPUI app at three levels: plain `#[test]` for logic, `#[gpui::test]` with `TestAppContext` for entities and async work, and `VisualTestContext` for behaviour that needs a window. GPUI's test platform is headless, so none of them need a GPU or a display server.

The examples use GPUI 0.3.0, and several come from [gpui-starter](https://github.com/freeoxide/gpui-starter). For its test commands and layout, see the [testing docs](/docs/testing/).

## Set up

Enable GPUI's `test-support` feature for tests only:

```toml
[dependencies]
gpui = "0.3.0"

[dev-dependencies]
gpui = { version = "0.3.0", features = ["test-support"] }
insta = { version = "1", features = ["yaml"] }
tempfile = "3"
```

Then run `cargo test`. If your app uses the `gpui-kit` facade, as gpui-starter does, the attribute is `#[gpui_kit::test]`.

## Test logic without GPUI

Parsing, validation, migrations and undo history do not need a context. Keep them out of `render` and test them as ordinary Rust. This is from `src/shell/route.test.rs`:

```rust
#[test]
fn rejects_unknown_deep_links() {
    assert!(AppRoute::parse_deep_link("https://example.com").is_err());
    assert!(AppRoute::parse_deep_link("gpui-starter://missing").is_err());
}
```

And this is from `src/services/undo_stack.test.rs`:

```rust
#[test]
fn record_clears_redo_history() {
    let mut model = UndoModel {
        future: vec![sample_entry()],
        ..UndoModel::default()
    };
    model.record(sample_entry());
    assert_eq!(model.past.len(), 1);
    assert!(model.future.is_empty());
}
```

Most of your tests should look like these.

## Test entities with TestAppContext

```rust
use gpui::{AppContext as _, TestAppContext};

struct Counter {
    count: usize,
}

#[gpui::test]
fn increments(cx: &mut TestAppContext) {
    let counter = cx.new(|_| Counter { count: 0 });

    counter.update(cx, |counter, cx| {
        counter.count += 1;
        cx.notify();
    });

    assert_eq!(counter.read_with(cx, |counter, _| counter.count), 1);
}
```

Each test gets its own app, so globals do not carry over. Set the ones your code reads with `cx.set_global(...)` or `cx.update(...)`.

To catch a missing `cx.notify()`, observe the entity and count the calls:

```rust
let notified = Rc::new(Cell::new(0));
cx.update(|cx| {
    let notified = notified.clone();
    cx.observe(&counter, move |_, _| notified.set(notified.get() + 1)).detach();
});

counter.update(cx, |counter, cx| counter.increment(cx));
assert_eq!(notified.get(), 1);
```

## Test async code and timers

`cx.run_until_parked()` runs every task that is ready. It does not move time forward. For a debounce or a timeout, advance the fake clock:

```rust
#[gpui::test]
fn saves_after_the_debounce(cx: &mut TestAppContext) {
    let editor = cx.new(Editor::new);
    editor.update(cx, |editor, cx| editor.set_text("hello", cx));

    cx.run_until_parked();
    assert_eq!(editor.read_with(cx, |editor, _| editor.save_count), 0);

    cx.executor().advance_clock(Duration::from_millis(300));
    cx.run_until_parked();
    assert_eq!(editor.read_with(cx, |editor, _| editor.save_count), 1);
}
```

This works only with GPUI timers, such as `cx.background_executor().timer(...)`. A `tokio::time::sleep` or a real network call runs outside the test scheduler.

## Test a window without a display

`add_window_view` opens a test window and returns the view with a `VisualTestContext`:

```rust
#[gpui::test]
fn enter_submits_the_form(cx: &mut TestAppContext) {
    cx.update(|cx| cx.bind_keys([KeyBinding::new("enter", Submit, None)]));
    let (form, cx) = cx.add_window_view(|window, cx| Form::new(window, cx));

    cx.simulate_keystrokes("enter");

    assert!(form.read_with(cx, |form, _| form.submitted));
}
```

`Form::new` has to focus the form, because actions go to the focused element. Other useful methods are `simulate_input`, `simulate_click`, `simulate_resize`, `dispatch_action` and `debug_bounds`.

These tests run real layout and event dispatch but produce no pixels. Use them for focus, key bindings, clicks and layout bounds.

## Test error paths and real files

Use a temporary directory and the real library instead of mocking the filesystem or SQLite. This test from `src/services/storage.test.rs` makes the database impossible to open:

```rust
#[test]
fn init_db_degrades_on_an_unopenable_database() {
    let dir = tempdir().expect("tempdir");
    let db_path = dir.path().join("app.db");
    std::fs::create_dir(&db_path).expect("make db path a directory");
    assert!(init_db(&db_path).is_err());
}
```

Cover the failures users actually hit: a corrupt settings file, a missing directory, an old file version, a database written by a newer build. For migrations, keep the text of an old file in the test. This is shortened from `src/state/migrations.test.rs`:

```rust
#[test]
fn minimal_v0_state_file_loads_and_migrates() {
    let legacy_v0 = r#"{
        "version": 0,
        "theme": "Gruvbox Dark",
        "active_route": { "Page": "Settings" },
        "sidebar_collapsed": true,
        "native_notifications_enabled": true,
        "first_run_completed": true,
        "notification_inbox": []
    }"#;
    let config: AppConfig = serde_json::from_str(legacy_v0).unwrap();
    let migrated = migrate(config);
    assert_eq!(migrated.version, APP_STATE_VERSION);
    assert_eq!(migrated.theme, "Gruvbox Dark");
}
```

## Use fakes for external services

Put the keyring, notifications and network behind a trait, and write a small working version for tests:

```rust
#[derive(Default)]
struct FakeKeyring {
    entries: HashMap<String, String>,
    fail: bool,
}

impl Keyring for FakeKeyring {
    fn set(&mut self, key: &str, value: &str) -> anyhow::Result<()> {
        anyhow::ensure!(!self.fail, "keyring unavailable");
        self.entries.insert(key.into(), value.into());
        Ok(())
    }

    fn get(&self, key: &str) -> anyhow::Result<Option<String>> {
        anyhow::ensure!(!self.fail, "keyring unavailable");
        Ok(self.entries.get(key).cloned())
    }
}
```

A fake lets you assert on the result instead of on which methods were called, and `fail` covers the error path. In gpui-starter, `MockProvider` in `crates/gpui-auth/src/mock.rs` plays this role for sign-in.

## Snapshot structured output

For large serialized values, [`insta`](https://insta.rs) compares output with a stored copy:

```rust
#[test]
fn default_config_is_stable() {
    insta::assert_yaml_snapshot!(AppConfig::default());
}
```

Review changes with `cargo insta review`. A changed default then shows up in the diff. `tests/snapshot_tests.rs` does this for the settings file, with inline snapshots. Avoid snapshots of values that contain times or random IDs.

## Run the tests in CI

GPUI tests do not need `Xvfb` on Linux, but the build needs the system libraries GPUI links against. gpui-starter installs them with `scripts/install-linux-deps.sh`:

```yaml
- name: Install Linux build dependencies
  run: ./scripts/install-linux-deps.sh
- name: Run tests
  run: cargo test --locked
```

Its CI runs the full suite on Linux and the library tests on macOS and Windows. See the [CI/CD guide](/blog/rust-desktop-ci-cd-guide/).

## What to skip

- Colours, spacing and font sizes, which change often and are easier to check by eye
- The behaviour of third-party crates, though your wrapper around one is worth testing
- Plain getters and setters

Automated tests do not replace running the app with a keyboard and a screen reader on each platform before a release.
