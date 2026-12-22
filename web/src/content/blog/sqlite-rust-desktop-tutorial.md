---
title: "Rust SQLite tutorial for desktop apps with rusqlite"
description: "Use SQLite in a Rust desktop app with rusqlite: bundled builds, WAL mode, versioned migrations, parameterized queries, and running queries off the UI thread."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, SQLite, tutorial]
draft: false
---

For a desktop app with one user, SQLite through `rusqlite` is a good default: one file, no server, and real queries. Compile SQLite into your binary, open one connection behind a mutex, run versioned migrations at startup, and keep every query off the UI thread.

The examples follow [gpui-starter](https://github.com/freeoxide/gpui-starter), a GPUI app template. Its storage code is in `src/services/storage/` and `src/persistence/sqlite/`, behind the `storage-sqlite` feature, which is on by default.

## Add rusqlite with bundled SQLite

```toml
[dependencies]
rusqlite = { version = "0.32", features = ["bundled"] }
```

`bundled` compiles SQLite from C source, so users do not need it installed and every platform gets the same version. You need a C compiler to build. The bundled build already includes FTS5 full-text search and the JSON functions. For an encrypted database, use the `bundled-sqlcipher` feature instead.

## Open the database

```rust
pub(crate) fn open_storage_db(path: &Path) -> anyhow::Result<rusqlite::Connection> {
    let conn = rusqlite::Connection::open(path)?;
    conn.execute_batch("PRAGMA journal_mode = WAL;\nPRAGMA busy_timeout = 5000;")?;
    Ok(conn)
}
```

Put the file in the platform's data directory, not next to the executable. The starter uses the `directories` crate and names the file `app.db`.

- `journal_mode = WAL` lets readers continue while another connection writes. The setting is stored in the file.
- `busy_timeout` waits up to five seconds for a lock instead of failing at once. It applies to one connection, so set it every time.
- `foreign_keys = ON` also applies to one connection. The starter has no foreign keys and does not set it. Add it if your schema does.

With WAL, SQLite keeps `-wal` and `-shm` files beside the database. Copying only `app.db` while the app runs can miss recent writes, so use `VACUUM INTO` or the backup API. WAL [does not work on a network filesystem](https://www.sqlite.org/wal.html).

## Share one connection safely

`Connection` is `Send` but not `Sync`, so put it behind a mutex:

```rust
pub(crate) struct SqliteStorage {
    conn: Arc<Mutex<Connection>>,
}

impl SqliteStorage {
    fn conn(&self) -> std::sync::MutexGuard<'_, Connection> {
        self.conn
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}
```

`into_inner` recovers from a poisoned mutex. If a thread panics in the middle of a transaction, `rusqlite` rolls it back when the `Transaction` drops, so the connection stays usable. Calling `expect` here would turn one panic into a failure of all storage.

One connection means reads and writes inside your app take turns, with or without WAL. That is enough for settings, logs and lists. If a long query blocks others, open a second read-only connection.

## Write versioned migrations

Each migration has a number and its SQL. Never edit one that has shipped; add another.

```rust
struct Migration {
    version: u32,
    name: &'static str,
    up_sql: &'static str,
}

const MIGRATIONS: &[Migration] = &[Migration {
    version: 1,
    name: "kv_store",
    up_sql: r#"
        CREATE TABLE IF NOT EXISTS kv_store (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL,
            updated_at TEXT NOT NULL
        );
    "#,
}];
```

The runner, shortened from `src/persistence/sqlite/db_migrations.rs`:

```rust
pub fn run_migrations(conn: &Connection) -> anyhow::Result<u32> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS schema_migrations (
            version INTEGER PRIMARY KEY,
            applied_at TEXT NOT NULL
        );",
    )?;

    let current: u32 = conn.query_row(
        "SELECT COALESCE(MAX(version), 0) FROM schema_migrations",
        [],
        |row| row.get(0),
    )?;
    let latest = MIGRATIONS.last().map(|m| m.version).unwrap_or(0);
    if current > latest {
        anyhow::bail!("schema version {current} is newer than this build ({latest})");
    }

    let mut applied = current;
    for migration in MIGRATIONS.iter().filter(|m| m.version > current) {
        let tx = conn.unchecked_transaction()?;
        tx.execute_batch(migration.up_sql)?;
        tx.execute(
            "INSERT INTO schema_migrations (version, applied_at) VALUES (?1, datetime('now'))",
            [migration.version],
        )?;
        tx.commit()?;
        applied = migration.version;
    }
    Ok(applied)
}
```

Three details matter:

- Each migration and its version row commit together, so a failed one leaves no trace and runs again next time.
- An error reading the version is returned. Treating it as version 0 would run every migration against a damaged database.
- A database from a newer build is refused, which protects users who downgrade.

`unchecked_transaction` takes `&self` rather than `&mut self`. The cost is that nesting transactions becomes a runtime error instead of a compile error.

## Query with parameters

```rust
conn.execute(
    "INSERT INTO kv_store (key, value, updated_at)
     VALUES (?1, ?2, datetime('now'))
     ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at = excluded.updated_at",
    rusqlite::params![key, value],
)?;
```

Always bind values. Building SQL with `format!` is unsafe in a local database too, because values can come from imported files or deep links.

Read one row with `query_row`. `optional()` turns "no rows" into `None`:

```rust
use rusqlite::OptionalExtension;

let value: Option<String> = conn
    .query_row("SELECT value FROM kv_store WHERE key = ?1", [key], |row| row.get(0))
    .optional()?;
```

Read many with `query_map`, and collect into a `Result` so one bad row is reported:

```rust
let mut stmt = conn.prepare("SELECT key, value FROM kv_store ORDER BY key LIMIT ?1")?;
let rows = stmt
    .query_map([100], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))?
    .collect::<rusqlite::Result<Vec<(String, String)>>>()?;
```

The starter creates `kv_store` but nothing in the app uses it yet, so you can.

Lists that you always read and write whole can be stored as JSON text. The `actions` column of `error_log` works this way. If you filter by a value often, give it its own column and index.

## Keep queries off the UI thread

`rusqlite` blocks. In GPUI, run the query on the background executor and return to the main thread with the result:

```rust
let bg = cx.background_executor().clone();
cx.spawn(async move |cx| {
    let result = bg.spawn(async move { backend.health_check().await }).await;
    let _ = cx.update(|cx| {
        cx.update_global::<StorageSnapshot, _>(|snapshot, _| {
            snapshot.healthy = result.is_ok();
        });
    });
})
.detach();
```

The starter also opens the database and runs migrations this way, so a slow disk does not delay the first window.

## Run maintenance

`PRAGMA optimize` refreshes query planner statistics when needed. SQLite [recommends](https://www.sqlite.org/pragma.html#pragma_optimize) running it before closing a short-lived connection, and periodically on a long-lived one. Delete old log rows too, or the file grows forever.

The starter's `maintenance()` does both: it keeps the newest 200 `error_log` rows and removes crash reports 30 days after upload. Nothing schedules it. It runs from a button in the developer section of Settings.

## Test against a real file

Open a database in a temporary directory, run the migrations, and use the real queries. Run the migrations twice to prove the second run does nothing. The starter's tests in `src/persistence/sqlite/db_migrations.test.rs` also cover a failing migration and a schema from a newer build.

Do not store passwords or tokens in this file. Use the [OS keychain](/blog/secure-credential-storage/).
