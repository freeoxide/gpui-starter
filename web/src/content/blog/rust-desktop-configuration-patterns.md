---
title: "Rust desktop app configuration: paths, defaults, saves"
description: "Store settings in a Rust desktop app: config paths per OS, TOML vs JSON vs RON, serde defaults, versioned migrations, corrupt files and atomic writes."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, configuration, patterns]
draft: false
---

A desktop app's settings code has to handle five things: the right directory on each OS, defaults for missing fields, older file versions, damaged files, and a crash during a save. In Rust, `directories`, `serde` and an atomic file write cover most of it.

## Where should the config file go?

Use the `directories` crate. Its [documented paths](https://docs.rs/directories/latest/directories/struct.ProjectDirs.html) for `ProjectDirs::from("com", "Foo Corp", "Bar App")` are:

| OS | `config_dir()` |
|---|---|
| macOS | `~/Library/Application Support/com.Foo-Corp.Bar-App` |
| Linux | `$XDG_CONFIG_HOME/barapp`, or `~/.config/barapp` |
| Windows | `%APPDATA%\Foo Corp\Bar App\config` |

```rust
use directories::ProjectDirs;
use std::{fs, io, path::PathBuf};

fn config_path() -> io::Result<PathBuf> {
    let dirs = ProjectDirs::from("com", "Foo Corp", "Bar App")
        .ok_or_else(|| io::Error::other("no home directory"))?;
    fs::create_dir_all(dirs.config_dir())?;
    Ok(dirs.config_dir().join("settings.json"))
}
```

An environment variable that overrides this directory makes tests and portable installs easier. gpui-starter uses `GPUI_STARTER_HOME`.

## TOML, JSON or RON?

- **TOML** supports comments and is familiar from `Cargo.toml`. Choose it when people edit the file by hand.
- **JSON** has no comments, but almost every tool can read it. Choose it when only the app writes the file.
- **RON** maps closely to Rust enums and tuples. Few tools outside Rust read it.

gpui-starter uses JSON, because its settings page is the editor.

## Give every field a default

A new version adds fields that old files lack. Put `#[serde(default)]` on the struct, and serde fills missing fields from its `Default` implementation:

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub version: u32,
    pub theme: String,
    pub font_size: u32,
    pub telemetry_enabled: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            version: CURRENT_VERSION,
            theme: "Default Light".into(),
            font_size: 14,
            telemetry_enabled: false,
        }
    }
}
```

This keeps all defaults in one place. For a single field, `#[serde(default = "function_name")]` does the same job.

One detail matters for migrations: with this struct, a file that has no `version` would be read as current. Read the version from the raw value first, as shown below.

By default serde ignores unknown fields, which lets an older app open a newer file. The cost is that saving drops them. `#[serde(deny_unknown_fields)]` turns a renamed setting into a load failure, so it is rarely right for user settings.

## Migrate older versions step by step

Defaults handle added fields. Renames and restructuring need a migration. Work on the raw JSON and apply each step in turn, so a file from any old version reaches the current one:

```rust
const CURRENT_VERSION: u32 = 2;

fn migrate(mut raw: serde_json::Value) -> serde_json::Value {
    let mut version = raw["version"].as_u64().unwrap_or(0) as u32;

    while version < CURRENT_VERSION {
        raw = match version {
            0 => v0_to_v1(raw),
            1 => v1_to_v2(raw),
            _ => unreachable!("every older version has a step"),
        };
        version += 1;
        raw["version"] = version.into();
    }
    raw
}
```

A `match` without the loop is a common bug: it runs one step and leaves version 0 files at version 1.

Keep a sample file from each released version and test that it loads. [Testing GPUI applications](/blog/testing-gpui-applications/) has an example.

## Handle missing, corrupt and newer files

These are different cases:

- **Missing:** a first launch. Use defaults.
- **Does not parse:** rename the file, for example to `settings.json.bad`, then use defaults. Overwriting it destroys the user's only copy.
- **Newer version than the app knows:** the user downgraded. Set the file aside in the same way instead of guessing.

Validate values after parsing too. A font size of 0 parses correctly.

## Save atomically and debounce

Writing straight over the file risks leaving half of it behind after a crash. Write a temporary file in the same directory, sync it, then rename it over the original. The `atomic-write-file` crate does this:

```rust
use atomic_write_file::AtomicWriteFile;
use std::io::Write as _;

fn save(config: &AppConfig, path: &std::path::Path) -> std::io::Result<()> {
    let json = serde_json::to_vec_pretty(config)?;
    let mut file = AtomicWriteFile::open(path)?;
    file.write_all(&json)?;
    file.commit()
}
```

If you write it by hand, keep both files on the same filesystem, because [`fs::rename`](https://doc.rust-lang.org/std/fs/fn.rename.html) fails across mount points.

Settings such as window size change many times per second during a drag. Wait for a pause before writing, and flush on quit. [Async patterns](/blog/rust-desktop-async-patterns/#debounce-with-a-replaced-task) shows the debounce.

## Do you need layered config?

Servers often merge defaults, files and environment variables. Most desktop apps need only defaults and one file. If you do want environment overrides, the `config` crate supports them, but choose separators with care:

```rust
let settings = config::Config::builder()
    .add_source(config::File::from(path).required(false))
    .add_source(
        config::Environment::with_prefix("MYAPP")
            .prefix_separator("_")
            .separator("__")
            .try_parsing(true),
    )
    .build()?;
```

`MYAPP_APPEARANCE__FONT_SIZE=16` then sets `appearance.font_size`. With a single underscore as the separator, the same setting would be split into `appearance.font.size`.

## Update the UI when a setting changes

Hold the config in memory as the source of truth and write the file from it. In GPUI that can be a `Global` which views observe:

```rust
cx.observe_global::<AppState>(|_this, cx| cx.notify()).detach();
```

Watching the file for outside edits is only worth it if you expect users to edit it.

## Keep secrets out

API keys and tokens belong in the OS credential store, not in a settings file. See [secure storage](/docs/secure-storage/).

## How gpui-starter does it

`src/state/config_store.rs` loads and saves `state.json`. It debounces writes by 300 ms, limits the file to 1 MiB, and sets corrupt or newer files aside with a `.bad` name. Migrations are in `src/state/migrations.rs` and validation is in `src/state/config_validation.rs`. The code is on [GitHub](https://github.com/freeoxide/gpui-starter).
