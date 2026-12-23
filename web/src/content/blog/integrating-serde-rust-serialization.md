---
title: "Serde in Rust desktop apps: config and JSON files"
description: "Use serde to save settings in a Rust desktop app: defaults for new fields, versioned migrations, enum formats, corrupt files, and choosing JSON or TOML."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, serde, serialization]
draft: false
---

For a Rust desktop app, use serde with `serde_json` to store settings and app state. Give new fields a default, store a version number, write the file atomically, and keep a copy of any file you cannot read. Those four steps let old settings files survive an app update.

GPUI Starter does this for `state.json` in `src/state/config_store.rs`. The examples below follow its design.

## Define a config that can grow

```toml
[dependencies]
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

```rust
use serde::{Deserialize, Serialize};

fn default_true() -> bool {
    true
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default)]
    pub version: u32,
    #[serde(default)]
    pub theme: Option<String>,
    #[serde(default = "default_true")]
    pub notifications_enabled: bool,
    #[serde(default)]
    pub recent_files: Vec<std::path::PathBuf>,
}
```

A file written before `notifications_enabled` existed has no such key. Without a default, reading it fails with a missing field error and the user loses all settings. `#[serde(default)]` uses the type's `Default`, and `default = "path"` calls a function, which is what you need when the default is `true`.

`Option` fields already accept a missing key. You can also put `#[serde(default)]` on the struct, which fills every missing field from the struct's own `Default`.

## Decide what to do with unknown fields

Serde ignores unknown keys. That is the right choice for app state, since a user may go back to an older version. The next save drops those keys, though.

`#[serde(deny_unknown_fields)]` turns a misspelled key into an error. Use it for files that people write by hand. It is [not supported together with `flatten`](https://serde.rs/container-attrs.html#deny_unknown_fields).

To keep unknown keys, collect them:

```rust
#[derive(Serialize, Deserialize)]
struct Settings {
    theme: Option<String>,
    #[serde(flatten)]
    other: serde_json::Map<String, serde_json::Value>,
}
```

## Migrate by version

A default handles an added field. A renamed or restructured field needs a step in code. `#[serde(alias = "old_name")]` is enough for a simple rename.

For larger changes, read the version first, then upgrade one step at a time:

```rust
const CURRENT_VERSION: u64 = 2;

fn migrate(mut value: serde_json::Value) -> serde_json::Value {
    let version = value.get("version").and_then(|v| v.as_u64()).unwrap_or(0);
    if version < 2 {
        if let Some(object) = value.as_object_mut() {
            if let Some(dark) = object.remove("dark_mode") {
                let theme = if dark == true { "Dark" } else { "Light" };
                object.insert("theme".into(), theme.into());
            }
        }
    }
    value["version"] = CURRENT_VERSION.into();
    value
}
```

Migrating the untyped `Value` means the old field does not have to stay in your struct. This function expects a JSON object, so check that before you call it. The template's version is `APP_STATE_VERSION`, now 1, and its steps go in `src/state/migrations.rs`.

## Save and load safely

- **Write atomically.** Write to a temporary file in the same folder, then rename it. A crash halfway through then leaves the old file intact. The template uses the `atomic-write-file` crate.
- **Debounce.** Dragging a window edge changes state many times a second. The template waits 300 ms before it saves.
- **Keep a broken file.** If parsing fails, the template renames the file to `state.json.bad` and starts with defaults. It does the same for a file from a newer version, and for one over 1 MiB.
- **Limit access.** The file is written with mode `0600` on Unix. Secrets still belong in the [OS keyring](/docs/secure-storage/), not in JSON.

In GPUI Starter, change settings with `app_state::update_config(cx, |config| ...)`, which schedules the save.

## Choose an enum format

Unit variants serialize as strings. Use `rename_all` to control the case:

```rust
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
enum WindowState {
    Windowed,
    Maximized,
    Fullscreen,
}
```

For variants with data, the attribute decides the JSON shape:

| Attribute | JSON for `Move { x: 1 }` |
|---|---|
| none | `{"Move":{"x":1}}` |
| `tag = "type"` | `{"type":"Move","x":1}` |
| `tag = "type", content = "data"` | `{"type":"Move","data":{"x":1}}` |
| `untagged` | `{"x":1}` |

Prefer a tag. With `untagged`, serde tries each variant in order and takes the first match, and a failure does not say which field was wrong.

Add `#[serde(other)]` to a unit variant to accept names from a newer version:

```rust
#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum EventKind {
    Created,
    Deleted,
    #[serde(other)]
    Unknown,
}
```

## Convert a field

For a type that serde does not cover, or a different format on disk, point one field at a module:

```rust
mod duration_ms {
    use std::time::Duration;

    use serde::{Deserialize as _, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(value: &Duration, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u64(value.as_millis() as u64)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Duration, D::Error> {
        u64::deserialize(deserializer).map(Duration::from_millis)
    }
}

#[derive(Serialize, Deserialize)]
struct SyncSettings {
    #[serde(with = "duration_ms")]
    interval: Duration,
}
```

To reject invalid values, use `#[serde(try_from = "RawSettings")]` and do the checks in `TryFrom`.

## Pick a file format

| Format | Good for | Limits |
|---|---|---|
| JSON | State the app writes itself, IPC, HTTP | No comments |
| TOML | Files people edit by hand | Awkward for deeply nested data, has no null |
| SQLite | Many records, search, partial updates | Needs a schema |

GPUI Starter uses JSON for settings and SQLite for records such as the error history. It has no TOML settings file.

Be careful with binary formats for saved files. Many are not self-describing, so adding a field can make old files unreadable. The widely used `bincode` crate is also [no longer maintained](https://rustsec.org/advisories/RUSTSEC-2025-0141). For large data, SQLite is usually a better answer.

## Report errors that help

`serde_json::Error` includes the line and column. Wrap it with the file path before you log or show it. For deep structures, the [`serde_path_to_error`](https://docs.rs/serde_path_to_error) crate adds the path to the field that failed.

## Related pages

- [Configuration patterns](/blog/rust-desktop-configuration-patterns/)
- [HTTP requests with reqwest](/blog/integrating-reqwest-rust-http/)
- [Architecture](/docs/architecture/)
