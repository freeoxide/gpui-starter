---
title: "Rust desktop app lifecycle: startup, quit and crashes"
description: "Structure startup, shutdown and crash detection in a Rust desktop app: timed init steps, a crash marker file, ordered flushing and a bounded quit in GPUI."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, lifecycle, architecture]
draft: false
---

A desktop app needs a fixed startup order, a quit path that saves everything within a time limit, and a way to notice that the last run crashed. This post shows one design for all three, using code from [gpui-starter](https://github.com/freeoxide/gpui-starter), a GPUI app template. The files are `src/web.rs`, `src/app/init.rs` and `src/services/lifecycle.rs`.

## Track the lifecycle stage

Four stages are enough:

```rust
pub enum LifecycleStage {
    Starting,
    Running,
    ShuttingDown,
    Crashed,
}

pub struct LifecycleState {
    pub stage: LifecycleStage,
    pub updated_at: AppTimestamp,
    pub startup_step: Option<String>,
    pub shutdown_step: Option<String>,
    pub last_startup_error: Option<String>,
}
```

`LifecycleState` is a GPUI `Global`, so any code with a context can read it. The step names make a stuck launch or quit easier to diagnose.

## Order the startup steps

`src/app/init.rs` runs in this order:

1. Install the panic hook, so failures in later steps are recorded.
2. Start logging.
3. Initialize the UI component library.
4. Load saved settings.
5. Check for a crash marker from the previous run, then write a new one.
6. Load the locale and themes.
7. Start services: tasks, the Tokio runtime, secure storage, SQLite, sign-in and telemetry.
8. Register key bindings, quit handlers and actions.

Database migrations run on a background thread, so they do not delay the window.

## Time each step

A macro wraps each step, records its name and logs its duration. This is the desktop version of it, slightly simplified:

```rust
macro_rules! startup_step {
    ($cx:expr, $name:expr, $body:block) => {{
        crate::lifecycle::set_startup_step($name, $cx);
        let started = std::time::Instant::now();
        $body;
        tracing::info!(
            target: "gpui_starter::startup",
            elapsed_ms = started.elapsed().as_millis() as u64,
            "{} done",
            $name
        );
    }};
}
```

A final "startup complete" line has the total. When a user reports a slow launch, the log shows which step took the time.

## Check for another instance first

The single-instance check runs before the UI starts. A second launch passes its deep link to the first and exits:

```rust
pub fn bootstrap() {
    let preflight = single_instance::preflight();
    if !preflight.should_start {
        return;
    }
    let runtime = preflight.runtime;
    let deep_link = preflight.initial_deep_link;

    gpui_kit::application()
        .with_assets(CombinedAssets::new())
        .run(move |cx| {
            app::init(cx);
            if let Some(runtime) = runtime {
                single_instance::install(runtime, cx);
            }
            if let Some(link) = deep_link {
                events::emit(AppEventKind::DeepLinkReceived(link), cx);
            }
            cx.activate(true);
            app::create_new_window("My App", cx);
        });
}
```

This is shortened from `src/web.rs`, and `main.rs` only calls it. See [single instance](/docs/single-instance/).

## Detect a crash with a marker file

Write a file at startup and delete it at the end of a clean quit. If it exists at launch, the last run did not finish:

```rust
fn write_crash_marker(data_dir: &Path) -> io::Result<()> {
    let path = data_dir.join("crash-marker");
    let _ = fs::remove_file(&path);

    let mut options = fs::File::options();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt as _;
        options.mode(0o600);
    }
    let mut file = options.open(&path)?;
    writeln!(file, "pid={}", std::process::id())
}
```

Put it in the app's data directory, not the temp directory. Temp directories are often shared, and another user could plant a symlink at a predictable name. Removing the file and using `create_new` means the write never follows an existing link.

The marker also catches what a panic hook cannot: a segfault, a kill or a power loss.

## What a panic hook can and cannot do

A panic hook records a panic. It does not stop it. gpui-starter's hook saves the message, writes a JSON report to `crash_reports/` in the data directory, then calls the previous hook. [Debugging techniques](/blog/rust-desktop-debugging-techniques/) shows a standalone version.

To treat rendering panics differently, a hook needs to know where it was called from. A thread-local flag works:

```rust
std::thread_local! {
    static IN_RENDER_PATH: Cell<bool> = const { Cell::new(false) };
}
```

Set it with a guard that clears it on drop. In GPUI, the guard has to be active while the view's `render` runs. Building an `AnyView` or returning a child element does not run that child's `render`, which happens later during the draw. The [error boundaries docs](/docs/error-boundaries/) cover showing errors in the UI.

## Quit in two phases

GPUI gives futures from `on_app_quit` 200 ms. Anything slower has to happen before `cx.quit()`.

**Phase one** runs in the `Quit` action, while the app is still alive:

```rust
cx.on_action(|_: &Quit, cx| {
    lifecycle::set_stage(LifecycleStage::ShuttingDown, cx);
    let drain = tasks::drain_with_timeout(Duration::from_secs(5), cx);

    cx.spawn(async move |cx| {
        drain.await;
        let crash_flush = cx.update(crash_report::shutdown);
        crash_flush.await;
        cx.update(|cx| cx.quit());
    })
    .detach();
});
```

**Phase two** runs in `on_app_quit`, which also fires when something other than that action ends the app. It does short, synchronous work in this order:

1. Save window bounds.
2. Stop the single-instance listener, file watchers and global shortcuts.
3. Write settings that are still waiting on a debounce.
4. Close storage.
5. Flush telemetry, then logs, then crash reports.
6. Delete the crash marker.

Stop inputs first, save data second, and flush logs late so they can record the earlier steps. The marker goes last, so a crash during shutdown is still detected.

The drain has a limit because waiting forever for one stuck task is worse than abandoning it. Tasks see a shutdown flag and can stop early. [Async patterns](/blog/rust-desktop-async-patterns/#shut-down-without-losing-work) has that code.

## Checks before you ship

- Quit within a second of changing a setting, then relaunch. The change should be there.
- Kill the process, then relaunch. The app should notice.
- Disconnect the network, then launch. The window should appear at the usual speed, with no startup step waiting on a request.
- Quit during a long task. The app should exit within the drain limit.
