---
title: "Error handling in GPUI: fallback page and error surface"
label: Error handling
description: "How gpui-starter reports handled errors, shows a fallback page, and what happens when a GPUI view panics. The error boundary does not catch panics."
---

gpui-starter has two error paths. The error surface records errors that your code handles, such as a failed request. The error boundary is a fallback page with a reload button that replaces the current page.

The error boundary does not catch panics. There is no `catch_unwind` around rendering, and a panic while GPUI renders a view ends the process. Return a `Result` and report the error instead of panicking in `render`. For what is saved when the app does panic, see [Crash reporting](/docs/crash-reporting/).

## Report a handled error

Send non-fatal errors to the error surface in `src/services/error_surface.rs`. `report` takes a message, an `AppErrorSeverity` (`Warning` or `Error`), a category, a list of actions, and the app context. It returns an `EventId`.

```rust
error_surface::report(
    "Failed to connect to update server",
    AppErrorSeverity::Warning,
    ErrorCategory::Network,
    vec![ErrorAction::Retry, ErrorAction::Dismiss],
    cx,
);
```

- **Categories:** `Network`, `Storage`, `Rendering`, `Config` and `System`.
- **Storage:** the newest 200 records stay in memory. With `storage-sqlite`, each record is also written to SQLite (OPFS on the web).
- **Display:** the status bar shows the latest message. The [Diagnostics](/docs/diagnostics/) page shows the count and the latest message, not the full list.
- **Privacy:** the home directory is replaced with `~` in each message.
- **Crash reports:** each message is added to the recent errors attached to a crash report.

## Show the fallback page

Dispatch `TriggerRenderError` to replace the current page with the fallback. The Error Playground page uses it:

```rust
window.dispatch_action(
    Box::new(TriggerRenderError {
        message: "Could not load this page".to_string(),
    }),
    cx,
);
```

Dispatch through the window. `App::dispatch_action` does not work on Windows.

`AppRoot` handles the action in `src/shell/root/app_root/render.rs`:

```rust
.on_action(cx.listener(|this, action: &TriggerRenderError, _, cx| {
    this.render_error = true;
    this.error_page = Some(cx.new(|_| RenderErrorPage::new(action.message.clone())));
    cx.notify();
}))
```

`RenderErrorPage` in `src/features/pages/render_error.rs` shows a localized title, the message, and a "Reload Page" button. The button dispatches `ReloadCurrentPage`, which clears `render_error` and `error_page` and renders the original page again. Navigating to a different page also clears the fallback.

```flow
`TriggerRenderError` dispatched
  `AppRoot` sets `render_error` and `error_page`
  `active_page_view()` returns `RenderErrorPage`

User clicks "Reload Page"
  `ReloadCurrentPage` dispatched
  `render_error = false`, `error_page = None`
  Original page renders again
```

## What the render guard covers

`AppRoot::render` sets a thread-local flag while it picks the active page:

```rust
.child({
    let _render_guard = crate::lifecycle::enter_render_path();
    self.active_page_view(cx)
}),
```

If a panic fires while the flag is set, the panic hook in `src/services/lifecycle.rs` marks a render panic. The next `active_page_view` call would then show the fallback with the panic summary.

In practice this path does not protect pages, for two reasons:

- `active_page_view` only returns an `AnyView`. GPUI calls the page's own `render` later, during layout, after the guard has been dropped. A panic there does not set the mark.
- The panic is not caught, so there is normally no next render.

## Which errors go where

| Failure | What happens |
|---------|--------------|
| `Result` from HTTP, files or SQLite | Your code handles it. Report it through the error surface. |
| Panic in a view's `render` | The hook writes a crash report and the process ends. |
| Panic in a Tokio task | The hook writes a crash report. The app keeps running and the page is not replaced. |

The Error Playground page (`src/features/pages/error_playground/`) has a button for the fallback page, a background panic, an HTTP error, a filesystem error and a timeout.

## Related

- [Crash reporting](/docs/crash-reporting/): the panic hook, report files, crash marker and upload
- [Diagnostics](/docs/diagnostics/): the page that shows the latest error
- [Testing](/docs/testing/): unit and entity tests for GPUI code
- [Error handling and boundaries in Rust GUI apps](/blog/rust-desktop-error-boundaries/): the design write-up
