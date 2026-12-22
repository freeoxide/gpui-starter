---
question: "Where does gpui-starter store app data on disk?"
description: "gpui-starter keeps SQLite data in app.db and settings in state.json, both in per-user platform directories. Secrets go to the OS credential store."
category: "Advanced"
order: 16
---

The database is `app.db` in the data directory. Preferences are `state.json` in the config directory. Secrets go to the OS credential store instead. On macOS both directories are `~/Library/Application Support/com.gpui-starter.GPUI-Starter`. Set `GPUI_STARTER_HOME` to put every directory under one folder instead. The directories are created on first launch.

## Platform data directories

The `AppPaths` struct in `src/platform/filesystem/paths.rs` resolves these with the `directories` crate.

| Directory | macOS | Linux | Windows |
|---|---|---|---|
| `config_dir` | `~/Library/Application Support/com.gpui-starter.GPUI-Starter` | `~/.config/gpuistarter` | `%APPDATA%\gpui-starter\GPUI Starter\config` |
| `data_dir` | `~/Library/Application Support/com.gpui-starter.GPUI-Starter` | `~/.local/share/gpuistarter` | `%APPDATA%\gpui-starter\GPUI Starter\data` |
| `cache_dir` | `~/Library/Caches/com.gpui-starter.GPUI-Starter` | `~/.cache/gpuistarter` | `%LOCALAPPDATA%\gpui-starter\GPUI Starter\cache` |

- `config_dir` holds `state.json`.
- `data_dir` holds `app.db`, `logs/` (one `gpui-starter.log.<date>` file per day) and `crash_reports/` (panic files waiting to be imported into SQLite).
- `cache_dir/runtime` holds the deep-link queue, plus the single-instance lock and socket on macOS.

On Linux, `XDG_CONFIG_HOME`, `XDG_DATA_HOME` and `XDG_CACHE_HOME` override the defaults.

## SQLite database

SQLite storage needs the `storage-sqlite` feature, which the default build enables. Without it, records stay in memory and are lost on exit.

`app.db` opens in WAL mode with a 5-second busy timeout. `SqliteStorage` in `src/services/storage/backend.rs` keeps one connection behind a mutex, so every read and write goes through it.

The schema comes from numbered migrations in `src/persistence/sqlite/db_migrations.rs`:

- `kv_store` (version 1): `key`, `value`, `updated_at`. Small values that need no table of their own.
- `error_log` (version 2): records from the error surface, indexed on `occurred_at`.
- `crash_reports` (version 3): panic reports, indexed on `timestamp` and `uploaded`.

To add a table, append a `Migration` with the next version number to `MIGRATIONS`. A build refuses to open a database whose schema version is newer than its newest migration.

Maintenance runs `PRAGMA optimize`, keeps the newest 200 rows in `error_log`, and deletes uploaded crash reports older than 30 days. It runs only when you press **Run Maintenance** in the Storage section of Settings. Nothing runs it at startup or shutdown.

## Config file (state.json)

`state.json` holds the `AppConfig` fields: theme, locale, window bounds, sidebar state, the notification inbox, and others. It is pretty-printed JSON, so you can open it in a text editor.

The app writes through the `atomic_write_file` crate, so a crash mid-write does not leave a half-written file. If `state.json` fails to parse, exceeds 1 MiB, or has a `version` newer than this build, the app renames it to `state.json.bad` and starts from defaults.

## Where secrets go

The app keeps its auth tokens in the OS credential store through the `keyring` crate: Keychain on macOS, Credential Manager on Windows, kernel keyutils on Linux. Keyutils is in memory, so Linux secrets are lost on reboot. Store your own API keys and passwords the same way. See the [secure storage docs](/docs/secure-storage/).

## Large files

Store large binary files in the data directory and keep only the path in SQLite. `ensure_parent_dir` in `src/platform/filesystem/paths.rs` creates missing parent folders before you write.

## Backing up user data

Quit the app, then copy:

1. `{data_dir}/app.db`, plus `app.db-wal` and `app.db-shm` if they exist.
2. `{config_dir}/state.json`.

Secrets are not in these files.

## Related

- [Architecture guide](/docs/architecture/): how storage fits into the app.
- [SQLite in Rust desktop apps](/blog/sqlite-rust-desktop-tutorial/): rusqlite patterns.
- [Diagnostics FAQ](/faq/diagnostics/): how `error_log` appears in the UI.
