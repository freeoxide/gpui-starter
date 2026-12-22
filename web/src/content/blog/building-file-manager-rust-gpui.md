---
title: "Build a File Manager in Rust with GPUI"
description: "Build a Rust file manager with GPUI: background directory scans, a lazy-loading tree, drag and drop, safe moves across filesystems, and live refresh."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, file-manager, GPUI]
draft: false
---

A file manager in GPUI combines four pieces: directory scans on the background executor, gpui-component's `tree` for navigation, GPUI's drag-and-drop handlers, and the `notify` crate for live refresh. The UI is the smaller part of the work. Most bugs come from filesystem edge cases such as symlinks, permission errors and moves between disks.

GPUI Starter does not include a file manager. It provides the tree and list components, file pickers in `src/services/desktop_actions.rs`, and a crate setup with `notify` already added.

## Model an entry

Keep only what a row shows. Read other metadata when the user selects an item.

```rust
use std::{path::PathBuf, time::SystemTime};

#[derive(Clone, Debug)]
pub enum EntryKind {
    File { size: u64 },
    Directory,
    Symlink,
    Other,
}

#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    pub path: PathBuf,
    pub kind: EntryKind,
    pub modified: Option<SystemTime>,
}
```

`name` is for display only. File names are not always valid UTF-8, so do every operation on `path`.

## Scan directories in the background

Read one directory at a time, when the user opens it. A recursive scan of a home directory is slow and mostly wasted.

```rust
fn read_dir(path: &std::path::Path) -> std::io::Result<Vec<Entry>> {
    let mut entries = Vec::new();
    for item in std::fs::read_dir(path)? {
        let Ok(item) = item else { continue };
        let Ok(metadata) = item.metadata() else { continue };
        let file_type = metadata.file_type();
        let kind = if file_type.is_symlink() {
            EntryKind::Symlink
        } else if file_type.is_dir() {
            EntryKind::Directory
        } else if file_type.is_file() {
            EntryKind::File { size: metadata.len() }
        } else {
            EntryKind::Other
        };
        entries.push(Entry {
            name: item.file_name().to_string_lossy().into_owned(),
            path: item.path(),
            kind,
            modified: metadata.modified().ok(),
        });
    }
    entries.sort_by_key(|entry| {
        (!matches!(entry.kind, EntryKind::Directory), entry.name.to_lowercase())
    });
    Ok(entries)
}
```

[`DirEntry::metadata`](https://doc.rust-lang.org/std/fs/struct.DirEntry.html#method.metadata) does not follow symlinks, so a link to a directory shows up as a link. This avoids endless loops in recursive code.

Call it from the view:

```rust
fn open_dir(&mut self, path: PathBuf, cx: &mut Context<Self>) {
    self.scan = Some(cx.spawn(async move |this, cx| {
        let target = path.clone();
        let result = cx
            .background_executor()
            .spawn(async move { read_dir(&path) })
            .await;
        this.update(cx, |this, cx| {
            this.apply_scan(target, result);
            cx.notify();
        })
        .ok();
    }));
}
```

Storing the task in `scan` means that opening another folder drops the previous scan's result. `std::fs` is fine here because it already runs off the main thread. `tokio::fs` would need a Tokio runtime, which GPUI's executor is not.

## Show a tree

gpui-component's `tree` handles expansion, selection, keyboard navigation and virtualization:

```rust
use gpui_kit::component::{
    list::ListItem,
    tree::{TreeItem, TreeState, tree},
};

let state = cx.new(|cx| {
    TreeState::new(cx).items(vec![
        TreeItem::new("/home/me/src", "src")
            .expanded(true)
            .child(TreeItem::new("/home/me/src/main.rs", "main.rs")),
        TreeItem::new("/home/me/Cargo.toml", "Cargo.toml"),
    ])
});

tree(&state, |index, entry, _selected, _window, _cx| {
    ListItem::new(index)
        .pl(px(16. * entry.depth() as f32 + 12.))
        .child(entry.item().label.clone())
})
```

Use the path as the item id. To load children on demand, scan a folder when it is first expanded, then call `set_items` with the new tree. That call clears the selection, so restore it afterwards.

For the main pane, use `DataTable` for columns with sorting, or `uniform_list` for a plain list. Both draw only visible rows.

## Handle drag and drop

GPUI's drag handlers are typed. The value passed to `on_drag` reaches the `on_drop` handler for the same type:

```rust
#[derive(Clone)]
struct DraggedPath(PathBuf);

div()
    .id("target-folder")
    .on_drop(cx.listener(|this, dragged: &DraggedPath, _, cx| {
        this.move_into_folder(vec![dragged.0.clone()], cx);
    }))
    .on_drop(cx.listener(|this, files: &ExternalPaths, _, cx| {
        this.copy_into_folder(files.paths().to_vec(), cx);
    }))
```

`ExternalPaths` is what GPUI delivers when files are dropped from Finder, Explorer or another app. On the row being dragged, `on_drag` takes the value and a closure that builds the preview view.

Dragging files out of the window to another app is separate. In GPUI 0.3.0 only the macOS platform crate implements it.

## Move and delete safely

- **Moves:** [`std::fs::rename`](https://doc.rust-lang.org/std/fs/fn.rename.html) fails when source and destination are on different filesystems. Fall back to copy, verify, then delete the source.
- **Overwrites:** `rename` can replace an existing file. Check for a conflict and ask first. Another process can still create the file between the check and the rename.
- **Moving into itself:** reject a drop where the target is inside the dragged folder.
- **Deletes:** use the system trash, for example through the [`trash`](https://docs.rs/trash) crate. `std::fs::remove_dir_all` is permanent.
- **Progress:** report copied bytes through a channel, and check a cancel flag between chunks.

## Refresh when the disk changes

Watch only the open folder, without recursion. When an event arrives, wait briefly for others, then scan the folder again. A new scan is simpler and more reliable than patching the list from individual events. [Watching files with notify](/blog/integrating-notify-rust-file-watching/) has the code and the platform limits.

## Open and reveal files

`desktop_actions::open_path` opens a file in its default app. `cx.reveal_path(&path)` shows it in the system file manager. `pick_file`, `pick_folder` and `save_file` open native dialogs.

## Related pages

- [Getting started](/docs/getting-started/)
- [Undo and redo](/docs/undo-redo/)
- [Async patterns](/blog/rust-desktop-async-patterns/)
