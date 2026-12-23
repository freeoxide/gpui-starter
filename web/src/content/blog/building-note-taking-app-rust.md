---
title: "Build a note-taking app in Rust with GPUI and SQLite"
description: "Build an offline note-taking app in Rust: a SQLite schema with FTS5 search and correct triggers, debounced autosave, and Markdown rendering in GPUI."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, notes, desktop]
draft: false
---

An offline note-taking app in Rust needs a SQLite table for notes, an FTS5 index for search, a text editor with autosave, and a Markdown view. GPUI and gpui-component supply the editor and Markdown view, and `rusqlite` supplies the storage. The parts that usually go wrong are the FTS triggers and the autosave timer, so this post covers those in detail.

GPUI Starter has no notes page. Its default build does include `rusqlite` with the `bundled` feature, so you need no system SQLite.

## Schema with full-text search

FTS5 can index a table without storing a second copy of the text. This is an external content table. You must keep it in sync with triggers:

```sql
CREATE TABLE notes (
    id         INTEGER PRIMARY KEY,
    title      TEXT NOT NULL DEFAULT '',
    body       TEXT NOT NULL DEFAULT '',
    updated_at INTEGER NOT NULL
);
CREATE INDEX notes_by_updated ON notes (updated_at DESC);

CREATE VIRTUAL TABLE notes_fts USING fts5(
    title, body, content='notes', content_rowid='id'
);

CREATE TRIGGER notes_after_insert AFTER INSERT ON notes BEGIN
    INSERT INTO notes_fts(rowid, title, body)
    VALUES (new.id, new.title, new.body);
END;

CREATE TRIGGER notes_after_delete AFTER DELETE ON notes BEGIN
    INSERT INTO notes_fts(notes_fts, rowid, title, body)
    VALUES ('delete', old.id, old.title, old.body);
END;

CREATE TRIGGER notes_after_update AFTER UPDATE ON notes BEGIN
    INSERT INTO notes_fts(notes_fts, rowid, title, body)
    VALUES ('delete', old.id, old.title, old.body);
    INSERT INTO notes_fts(rowid, title, body)
    VALUES (new.id, new.title, new.body);
END;
```

The special `'delete'` insert is required. An ordinary `UPDATE` or `DELETE` on `notes_fts` would read the old text from `notes`, which has already changed. The [FTS5 documentation](https://www.sqlite.org/fts5.html#external_content_tables) describes this and the `'rebuild'` command, which you need if you add the index to a table that already has rows.

## Query the index safely

`MATCH` has its own query syntax, so raw user input such as an unclosed quote or a hyphen can return an error. Quote each word, and add `*` to match prefixes:

```rust
fn match_query(input: &str) -> Option<String> {
    let terms: Vec<String> = input
        .split_whitespace()
        .map(|word| format!("\"{}\"*", word.replace('"', "\"\"")))
        .collect();
    (!terms.is_empty()).then(|| terms.join(" "))
}

fn search(conn: &rusqlite::Connection, input: &str) -> rusqlite::Result<Vec<(i64, String)>> {
    let Some(query) = match_query(input) else {
        return Ok(Vec::new());
    };
    let mut statement = conn.prepare_cached(
        "SELECT notes.id, notes.title
         FROM notes_fts
         JOIN notes ON notes.id = notes_fts.rowid
         WHERE notes_fts MATCH ?1
         ORDER BY rank
         LIMIT 50",
    )?;
    let rows = statement.query_map([query], |row| Ok((row.get(0)?, row.get(1)?)))?;
    rows.collect()
}
```

## Keep SQLite off the main thread

`rusqlite` calls block. A `Connection` can move between threads but cannot be shared by reference, so wrap it in `Arc<Mutex<Connection>>` and lock it inside a background task.

In GPUI Starter, `src/services/storage/runtime.rs` opens the database on the background executor with WAL mode and a 5-second busy timeout. Migrations are a numbered list in `src/persistence/sqlite/db_migrations.rs`. Add the schema above as the next version there. `StorageBackend` in `src/services/storage/mod.rs` is specific to the template's own data, so add your own methods or a separate repository type for notes.

## Autosave with a real debounce

Save a short time after typing stops. The previous timer must be cancelled on each change, and GPUI does this when a `Task` is dropped. Store the task in a field:

```rust
fn schedule_save(&mut self, cx: &mut Context<Self>) {
    let note = self.current_note(cx);
    let store = self.store.clone();
    self.save_task = Some(cx.spawn(async move |this, cx| {
        cx.background_executor()
            .timer(Duration::from_millis(400))
            .await;
        let result = cx
            .background_executor()
            .spawn(async move { store.save(&note) })
            .await;
        this.update(cx, |this, cx| {
            this.save_error = result.err().map(|error| error.to_string());
            cx.notify();
        })
        .ok();
    }));
}
```

If you call `.detach()` instead, every keystroke starts a timer that runs to completion, and the note is saved once per keystroke.

Also save at once when the user switches notes or quits. In the template, shutdown work goes in the `on_app_quit` handler in `src/app/init.rs`. GPUI gives those futures only 200 ms, so keep the last write small. Show `save_error` in the UI, since a silent failure loses text.

Use the same pattern for search as you type, with a shorter delay.

## Edit and preview Markdown

Create the editor state once, then subscribe to its changes:

```rust
use gpui_kit::component::input::{Editor, EditorState, InputEvent};

let editor = cx.new(|cx| EditorState::new(window, cx).language("markdown"));
let subscription = cx.subscribe(&editor, |this: &mut Self, _, event: &InputEvent, cx| {
    if matches!(event, InputEvent::Change) {
        this.schedule_save(cx);
    }
});
```

Keep `subscription` in a field, because dropping it stops the events. Render the editor with `Editor::new(&self.editor)` and the preview with `TextView::markdown("preview", text)` from `gpui_kit::component::text`. Syntax colors for Markdown need gpui-kit's `tree-sitter-markdown` feature, which the template turns on with `--features gallery`.

There is a working split editor and preview in `src/gallery/sections/markdown/editor.rs`.

## Backups and sync

With WAL mode, recent changes can sit in the `-wal` file, so copying only the `.db` file can lose them. Use `VACUUM INTO 'backup.db'` or SQLite's [backup API](https://www.sqlite.org/backup.html).

Do not sync the live database through a shared folder. Two machines that write to it can corrupt it or overwrite each other. Sync individual notes instead, with a version per note and a rule for conflicts. An export to plain `.md` files also gives users a way out of your format.

## Related pages

- [SQLite in a Rust desktop app](/blog/sqlite-rust-desktop-tutorial/)
- [Build a text editor in Rust](/blog/building-text-editor-rust-gpui/)
- [Getting started](/docs/getting-started/)
