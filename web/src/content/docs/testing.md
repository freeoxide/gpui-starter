---
title: "Testing GPUI apps with TestAppContext"
label: Testing
description: "Test GPUI apps in Rust: plain unit tests, entity and window tests with TestAppContext, async tasks, insta snapshots, and the gpui-starter test commands."
---

Logic that does not use GPUI gets a plain `#[test]`. Code that creates entities, reads globals, opens windows, or runs background tasks uses `#[gpui_kit::test]`. To run the starter's tests, use `cargo test -p gpui-starter --all-features`. For how the layers fit together, see [architecture](/docs/architecture/).

## Choosing the test attribute

| Attribute | Use for | Test receives |
|-----------|---------|---------------|
| `#[test]` | Parsing, validation, data models, state machines without GPUI types | Nothing extra |
| `#[gpui_kit::test]` | Entities (`cx.new()`), globals, windows | `&mut TestAppContext` |
| `#[gpui_kit::test] async fn` | Tasks, timers, channels | `&mut TestAppContext`, and `cx.run_until_parked()` to run pending work |

A glob import of `gpui_kit` in a test module brings GPUI's own `test` macro into scope and shadows `#[gpui_kit::test]`. Import items by name.

## Unit tests

`UndoModel` in the undo stack holds plain data with no GPUI dependency, so its tests are plain `#[test]` functions. `src/services/undo_stack.test.rs` contains:

```rust
use super::*;

fn sample_entry() -> UndoEntry {
    UndoEntry {
        label: "Switch Theme".to_string(),
        undo_label: "Undo Theme Switch".to_string(),
        redo_label: "Redo Theme Switch".to_string(),
        created_at: AppTimestamp::now(),
        kind: UndoKind::ThemeMode {
            before: ThemeMode::Light,
            after: ThemeMode::Dark,
        },
    }
}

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

#[test]
fn pop_undo_sets_rejected_reason_when_empty() {
    let mut model = UndoModel::default();
    assert!(model.pop_undo().is_none());
    assert_eq!(model.last_rejected.as_deref(), Some("nothing to undo"));
}
```

## Filesystem tests

Use `tempfile::tempdir()` for tests that touch disk. The directory is removed when the `TempDir` is dropped. `tests/e2e_lifecycle.rs` uses this for SQLite migrations:

```rust
#[test]
fn test_storage_initializes() {
    let dir = tempfile::tempdir().expect("tempdir");
    let db_path = dir.path().join("app.db");

    let conn = rusqlite::Connection::open(&db_path).expect("open connection");
    let version = gpui_starter::db_migrations::run_migrations(&conn).expect("run migrations");
    assert_eq!(version, 3, "migrations should bring schema to version 3");
    // ... more assertions in the source file
}
```

## Testing with TestAppContext

`TestAppContext` runs tasks on a single-threaded, deterministic executor. It needs GPUI's `test-support` feature, which `[dev-dependencies]` in `Cargo.toml` enables. The view types in this section, such as `Counter` and `MyView`, are examples.

### Entity state

```rust
use gpui_kit::{AppContext as _, TestAppContext};

#[gpui_kit::test]
fn test_entity_state(cx: &mut TestAppContext) {
    let entity = cx.new(|cx| Counter::new(cx));

    let initial = entity.read_with(cx, |counter, _| counter.count);
    assert_eq!(initial, 0);

    entity.update(cx, |counter, cx| {
        counter.count = 42;
        cx.notify();
    });

    let updated = entity.read_with(cx, |counter, _| counter.count);
    assert_eq!(updated, 42);
}
```

### Windows

Tests that render views or dispatch input need a window. Open one, then wrap the context in a `VisualTestContext`. The `open_window` closure returns the view itself, not an `Entity`:

```rust
use gpui_kit::{px, size, TestAppContext, VisualTestContext};

#[gpui_kit::test]
fn test_with_window(cx: &mut TestAppContext) {
    let handle = cx.open_window(size(px(600.), px(400.)), |_, cx| MyView::new(cx));
    let mut cx = VisualTestContext::from_window(handle.into(), cx);
    // send input or read state through `cx`
}
```

### Async tests

Async tests use `#[gpui_kit::test]` on an `async fn`. Spawned tasks do not run until the test awaits or calls `cx.run_until_parked()`:

```rust
#[gpui_kit::test]
async fn test_async_task(cx: &mut TestAppContext) {
    let entity = cx.new(|cx| MyComponent::new(cx));

    entity.update(cx, |comp, cx| comp.start_background_update(cx));

    let before = entity.read_with(cx, |comp, _| comp.value);
    assert_eq!(before, 0);

    cx.run_until_parked();

    let after = entity.read_with(cx, |comp, _| comp.value);
    assert_eq!(after, 10);
}
```

If an assertion sees a value that a spawned task should have set, add `cx.run_until_parked()` before it.

For tests that wait on real threads or OS sockets, call `cx.executor().allow_parking()` first so the executor can wait on external events.

## Mocking external services

Shared helpers live in `tests/common/mod.rs`. The `qa_*` files and `snapshot_tests.rs` declare it with `mod common;`. `manifest_path()` resolves a path from the crate root, `read_file()` reads a path, and `repo_file()` reads a file from the repo as a string.

For SQLite, open a database in a temporary directory, as in the filesystem test above. `MemoryStorage` in `src/services/storage/memory.rs` is compiled only when `storage-sqlite` is off, so tests in the default build cannot use it. For auth tokens, `gpui_auth::InMemoryStore` implements `TokenStore`.

For GPUI globals, install a value with `cx.set_global(value)`. `TestAppContext` has no `remove_global`, so remove one with `cx.update(|cx| cx.remove_global::<T>())`. Tests that use GPUI components call `cx.update(gpui_kit::init)` first.

## Testing form validation

Form structs derive `GpuiForm` and `Koruma`. Each field with a `#[koruma(...)]` attribute is checked by `validate()`, which returns a `Result`. The example form is `RegistrationForm` in `src/features/pages/form_page.rs`. Validation runs on plain values, so it needs no GPUI context:

```rust
#[test]
fn empty_name_fails_validation() {
    let form = RegistrationForm {
        name: String::new(),
        email: "ada@example.com".to_string(),
        password: "secret".to_string(),
        phone: "+1 415 555 2671".to_string(),
        website: None,
    };
    assert!(form.validate().is_err());
}

#[test]
fn valid_form_passes() {
    let form = RegistrationForm {
        name: "Ada Lovelace".to_string(),
        email: "ada@example.com".to_string(),
        password: "secret".to_string(),
        phone: "+1 415 555 2671".to_string(),
        website: Some("https://example.com".to_string()),
    };
    assert!(form.validate().is_ok());
}
```

These samples show the pattern. They are not copied from the test suite. See [forms](/docs/forms/) for field setup.

## Snapshot tests

gpui-starter uses `insta` with YAML output. `tests/snapshot_tests.rs` covers config defaults, theme file structure, and update manifests. Snapshots are inline, so the expected output sits in the test:

```rust
#[test]
fn test_config_default_serialization() {
    let config = AppConfig::default();
    insta::assert_yaml_snapshot!(
        &config,
        @r#"
        version: 1
        theme: Default Light
        scrollbar_show: ~
        locale: ~
        active_route:
          Page: Home
        # remaining fields
        "#
    );
}
```

The sample is shortened. `tests/snapshot_tests.rs` imports the `updater` module, so it does not compile with default features. Run it with `--all-features`.

Run `cargo insta review` to accept or reject changes. Install that command with `cargo install cargo-insta`. Pending changes are written to `*.pending-snap` files, which git ignores.

## Integration tests

Files in `tests/` are integration targets. They cover behavior across modules that unit tests cannot reach.

### Documentation and QA checks

`tests/qa_docs.rs` checks that QA documents exist and contain the sections the QA process needs:

```rust
#[test]
fn qa_matrix_contains_core_cases() {
    let content = repo_file("docs/qa-matrix.md");
    let normalized = content.to_lowercase();
    assert!(normalized.contains("second-instance forwarding"));
    assert!(normalized.contains("open logs folder"));
    assert!(normalized.contains("secure storage unavailable path"));
}
```

### Navigation

`tests/e2e_navigation.rs` checks deep-link parsing and sidebar page registration without a GPUI context. The [routing](/docs/routing/) page covers the deep-link scheme.

```rust
#[test]
fn test_route_parsing() {
    let cases = &[
        ("gpui-starter://home", AppRoute::Page(Page::Home)),
        ("gpui-starter://form", AppRoute::Page(Page::Form)),
        ("gpui-starter://settings", AppRoute::Page(Page::Settings)),
    ];

    for (url, expected) in cases {
        let parsed = AppRoute::parse_deep_link(url)
            .unwrap_or_else(|e| panic!("failed to parse {url}: {e}"));
        assert_eq!(parsed, *expected);
    }
}
```

### Lifecycle

`tests/e2e_lifecycle.rs` covers the panic hook, the crash marker, single-instance enforcement, command-line preflight, config loading, and storage migrations.

## Running tests

Pass `--all-features` whenever Cargo builds the integration tests. A plain `cargo test` fails to compile `tests/snapshot_tests.rs`.

```bash
# Root package, all features
cargo test -p gpui-starter --all-features

# Root package plus gpui-auth and the collab crates
just test

# Generator workspace, default and --features tui
just gen-test

# Tests in one module
cargo test -p gpui-starter --lib route

# One test by name
cargo test -p gpui-starter --lib pop_undo_sets_rejected_reason

# Print output from passing tests
cargo test -p gpui-starter --all-features -- --nocapture

# Backtrace on failure
RUST_BACKTRACE=1 cargo test -p gpui-starter --all-features

# Snapshot tests, then review changes
cargo test -p gpui-starter --all-features --test snapshot_tests
cargo insta review

# Integration targets
cargo test -p gpui-starter --all-features --test e2e_lifecycle --test e2e_navigation --test qa_docs
```

## Test organization

Put unit tests in a sibling `*.test.rs` file and declare it from the module:

```rust
// src/services/undo_stack.rs
#[cfg(test)]
#[path = "undo_stack.test.rs"]
mod undo_stack_test;
```

The test file starts with `use super::*;` to reach the module's items.
