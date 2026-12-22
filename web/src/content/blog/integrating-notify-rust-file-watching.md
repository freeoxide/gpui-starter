---
title: "Watch Files in Rust with notify 9"
description: "Watch files and folders in Rust with notify 9: set up a watcher, survive editor saves, debounce events, update a GPUI view, and handle platform limits."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, file-watching, notify]
draft: false
---

Use the [`notify`](https://docs.rs/notify) crate to watch files in Rust. Create a watcher with `notify::recommended_watcher`, keep it alive, watch the parent folder instead of a single file, and treat events as a hint to read the file again. This post uses notify 9, which needs Rust 1.91 or later.

## Create a watcher

```toml
[dependencies]
notify = "9"
```

```rust
use std::{path::Path, sync::mpsc};

use notify::{Event, RecursiveMode, Watcher as _};

fn main() -> notify::Result<()> {
    let (tx, rx) = mpsc::channel::<notify::Result<Event>>();
    let mut watcher = notify::recommended_watcher(tx)?;
    watcher.watch(Path::new("config"), RecursiveMode::NonRecursive)?;

    for result in rx {
        match result {
            Ok(event) => println!("{:?} {:?}", event.kind, event.paths),
            Err(error) => eprintln!("watch error: {error}"),
        }
    }
    Ok(())
}
```

The path must exist when you call `watch`. Events stop when the watcher is dropped, so store it in a struct that lives as long as you need events. This is the usual cause of a watcher that never fires.

## Watch the folder, not the file

Many editors save by writing a temporary file and renaming it over the original. A watch on the original file can end there, because on Linux it follows the old inode. Watch the parent folder without recursion, and filter by path:

```rust
fn concerns(event: &Event, target: &Path) -> bool {
    event.need_rescan()
        || event.paths.iter().any(|path| path.file_name() == target.file_name())
}
```

`need_rescan()` is true when the backend may have lost events. Then you have to assume that anything changed.

Do not rely on exact event kinds. The same save can appear as a modify, a create or a rename, depending on the platform and the editor. Read access events should be ignored: check `event.kind.is_access()`.

## Debounce and update a GPUI view

One save often produces several events. Wait for a short pause, then reload once. In GPUI, forward events through a channel and do the waiting in a task:

```rust
struct ConfigView {
    config: Option<Config>,
    error: Option<String>,
    _watcher: notify::RecommendedWatcher,
    _reload: Task<()>,
}

fn watch(path: PathBuf, cx: &mut Context<ConfigView>) -> notify::Result<ConfigView> {
    let (tx, rx) = flume::unbounded::<()>();
    let target = path.clone();
    let mut watcher =
        notify::recommended_watcher(move |result: notify::Result<notify::Event>| {
            if result.is_ok_and(|event| !event.kind.is_access() && concerns(&event, &target)) {
                tx.send(()).ok();
            }
        })?;
    let folder = path.parent().unwrap_or(Path::new("."));
    watcher.watch(folder, RecursiveMode::NonRecursive)?;

    let reload = cx.spawn(async move |this, cx| {
        while rx.recv_async().await.is_ok() {
            cx.background_executor()
                .timer(Duration::from_millis(200))
                .await;
            rx.drain();
            let file = path.clone();
            let loaded = cx
                .background_executor()
                .spawn(async move { Config::load(&file) })
                .await;
            let updated = this.update(cx, |this, cx| {
                match loaded {
                    Ok(config) => {
                        this.config = Some(config);
                        this.error = None;
                    }
                    Err(error) => this.error = Some(error.to_string()),
                }
                cx.notify();
            });
            if updated.is_err() {
                break;
            }
        }
    });

    Ok(ConfigView { config: None, error: None, _watcher: watcher, _reload: reload })
}
```

`Config` is your own type. Keep the last valid value when a reload fails, because a file can be read halfway through a save. The callback runs on notify's thread, so it only sends a message and does no parsing.

If the app also writes this file, it will see its own change. Compare the loaded content with the current value, and skip the update when they match.

### Use a debouncer crate

The notify project publishes two helpers. Version 0.8 of each is built on notify 9:

- [`notify-debouncer-mini`](https://docs.rs/notify-debouncer-mini) reports that a path changed, without details.
- [`notify-debouncer-full`](https://docs.rs/notify-debouncer-full) keeps event kinds and matches up renames.

Their constructors differ. The mini version takes a timeout and a handler. The full version takes a timeout, an optional tick rate and a handler.

## Know the platform limits

| Platform | Backend | Watch for |
|---|---|---|
| Linux | inotify | One watch per folder in a recursive watch, with a per-user limit |
| macOS | FSEvents | Events for a path can arrive merged |
| Windows | ReadDirectoryChangesW | A burst can overflow the buffer and lose events |
| BSD | kqueue | One file descriptor per watched file |

On Linux, check the limit with `sysctl fs.inotify.max_user_watches`. Reaching it gives `ErrorKind::MaxFilesWatch`. Tell the user, and watch fewer folders. A recursive watch on a project should leave out `target/` and `node_modules/`.

Network shares, and Windows drives mounted in WSL 2, may send no events. Use `PollWatcher` there:

```rust
let config = notify::Config::default()
    .with_poll_interval(Duration::from_secs(2));
let watcher = notify::PollWatcher::new(tx, config)?;
```

Polling reads metadata for every watched file at each interval, so keep the watched set small.

## What GPUI Starter does

The template uses file watching in two places:

- **Themes.** In a development checkout, `src/app/init.rs` calls `ThemeRegistry::watch_dir` on `themes/`, so an edited theme file reloads while the app runs. See [themes](/docs/themes/).
- **Log and config folders.** `watch_log_dir` and `watch_config_dir` in `src/services/desktop_actions.rs` start watchers from buttons in the developer section of Settings. They write each event to the log and do nothing else.

An outside edit to `state.json` is not reloaded. To add that, handle the event where `register_watcher` now logs it.

`register_watcher` stores watchers in a map keyed by canonical path, so a second request for the same folder returns the existing id. `desktop_actions::shutdown` drops them when the app quits.

## Related pages

- [Configuration patterns](/blog/rust-desktop-configuration-patterns/)
- [Structured logging with tracing](/blog/integrating-tracing-rust-logging/)
- [Build a file manager in Rust](/blog/building-file-manager-rust-gpui/)
