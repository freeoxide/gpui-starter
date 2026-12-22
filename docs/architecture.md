# Architecture

This page covers pins, startup and shutdown order, event flow, and persistence. For the layer table and import rules, see [src/CONTEXT.md](../src/CONTEXT.md). For GPUI state and rendering rules, see the [architecture](../web/src/content/docs/architecture.md) and [performance](../web/src/content/docs/performance.md) guides.

## Pinned and patched dependencies

The UI stack is [gpui-kit](https://github.com/longbridge/gpui-kit) 1.0.0 from crates.io, built on Zed's `gpui` and `gpui_platform` 0.3.0. The first three pins keep one gpui in the lock.

Do not vendor dependencies into this repo as path dependencies. Pins point at a remote revision.

- **`gpui = "=0.3.0"`** (root `Cargo.toml`). The kit re-exports gpui's accesskit 0.24.x, and a separately versioned copy is type-incompatible. Move it only together with gpui-kit.
- **gpui-form** (`freeoxide-gpui-form`, git rev `e967e8f` on the hmziqagent fork). Freeoxide `master` pins gpui-pre 0.3.16 and kit 0.13.0, which cannot unify with kit 1.0.0. Re-pin to freeoxide `master` once its tracking merge lands. `tests/qa_migration.rs` fails if the pin changes or a `[patch]` table for it returns.
- **gpui-query** (`[patch.crates-io]` in root `Cargo.toml`, fork commit `fc622eb`). The published gpui-query requires gpui 0.2.2, which would build a second engine. The fork commit changes only that requirement to gpui 0.3.0. Delete the patch when gpui-query ships gpui 0.3 support on crates.io.
- **`wgpu = "=31.0.1"`** (optional). The exact pin shares the wgpu build made for `gpui_renderer_wgpu`. Change it together with that crate's wgpu version.
- **`wasm-bindgen = "=0.2.129"`** (wasm target). The `wasm-bindgen` CLI must match this version. Bump both together.

## Startup

`main.rs` calls `web::bootstrap`:

1. Single-instance preflight. If another instance holds the lock, bootstrap returns without starting.
2. The runtime starts. Native builds use the embedded assets. Wasm builds use the WebGL backend, since WebGPU device loss on software rasterizers breaks rendering.
3. Inside the GPUI launch callback, `app::init` runs. Then the single-instance listener starts, the initial deep link is emitted, the tray is set up (macOS and Windows with `platform-pack`), the app activates, and `app::create_new_window` opens the first window.

`app::init` (`src/app/init.rs`) runs these steps in order:

1. Wasm only: register embedded fonts. Browser tabs have no system fonts, and resolving one panics.
2. Install the panic hook.
3. Start logging. The first tracing subscriber wins, so earlier events are dropped.
4. `gpui_kit::init`. It must run before any component is used.
5. Load `state.json`. Every later step can read config.
6. Check for a previous crash and write the crash marker. The marker lives in the data directory that step 5 resolves.
7. Windows builds with `platform-pack`: register the `gpui-starter` URL scheme under HKCU, best effort.
8. Initialize the capability registry and enable the default capabilities. Subsystems report their status there.
9. Set the locale: the persisted one, or the system locale on first run.
10. Register the embedded themes, apply the persisted theme, watch `themes/` in native dev checkouts, and persist theme changes.
11. Create the event queue global and register the theme and locale action handlers.
12. Initialize runtime services, including tasks, commands, shortcuts, connectivity, storage (SQLite migrations on native), auth and telemetry.
13. Initialize crash reporting. Pending reports are ingested. They are uploaded only by builds with an upload URL compiled in; see [security.md](security.md#crash-reports).
14. Initialize notifications, feature-gated modules, and the updater, which checks for a pending swap.
15. Wasm only: install the browser integrations (`shell::web::install`).
16. Bind keys, register the Quit, Restart and command actions, and register the `on_app_quit` handler.
17. Set the lifecycle stage to `Running`.

## Shutdown

The Quit action (`cmd-q` on macOS, `alt-f4` elsewhere; there is no `ctrl-q`) starts shutdown. Closing the last window also quits, except on macOS, where it hides the app. The steps are:

1. Set the stage to `ShuttingDown` and wait up to 5 seconds for background tasks.
2. Flush crash reports inside the action. GPUI gives `on_app_quit` futures only 200 ms, so the flush cannot wait there.
3. Call `cx.quit()`. The `on_app_quit` handler flushes window bounds (skipping the debounce), stops IPC and watchers, unregisters shortcuts, force-saves config, shuts down storage, flushes telemetry and logs, shuts down crash reporting, and removes the crash marker.

The crash marker is removed last, so a crash during shutdown still counts on the next launch.

Restart (`ctrl-r` on Unix and Windows) is refused once the relaunch budget is spent, and the app keeps running in safe mode.

## Events to pages

**Events.** `events::emit` pushes onto the `AppEventQueue` global. `AppRoot` observes that global, calls `events::drain`, and handles each kind:

- `Navigate` and `DeepLinkReceived` call `set_route`, deferred to the root window.
- `AppError` calls `error_surface::report`.
- `RemoteCommand` from another instance opens the palette, follows a deep link, or raises the window. Hide, quit and reload do nothing at this level.
- `PaletteChanged` updates the floating UI. `Test` logs. `DiagnosticsChanged` does nothing.

`drain` uses `try_global`, because `default_global` would re-fire the observer that calls `drain`.

**Actions.** Menu items dispatch `ExecuteCommand`. The handler checks `commands::availability`, then `commands::execute` updates a subsystem's global. The `observe_global` callbacks notify the affected views.

`AppRoot::set_route` is the only place the active route changes. It saves `active_route` to config.

`AppRoot::new` builds one view per `Page::all()` entry and keeps it for the app's lifetime. Routes take their URL segment from `Page::host`. `AppRoute::parse_deep_link` rejects `gpui-starter://` paths containing `..` or forbidden characters.

## Persistence

- Settings live in one JSON file, `state.json`, in the config directory. The `AppConfig` struct in `src/state/config_store.rs` lists the fields.
- Change config only through `app_state::update_config`, which normalizes the config and schedules a debounced write.
- Writes go through `atomic-write-file`, so a crash leaves the previous file intact.
- A failed write sets `last_save_error`, and the in-memory config still updates. The app never blocks on I/O.
- A `state.json` that cannot be parsed, is over 1 MiB, or comes from a newer version is renamed to `state.json.bad`, and defaults load.
- Window bounds are saved on move and resize, flushed at quit, and restored at launch with a minimum of 480 by 320.
- Structured data goes to SQLite behind the `storage-sqlite` feature. Its rules are in the [architecture guide](../web/src/content/docs/architecture.md#persistence).

## Accessibility

An element is announced only with an `.id(...)` and a role. Use the `A11yExt` helpers in `src/services/accessibility.rs`. Focusable elements also call `track_focus`.

- Text children produce no accessibility node. Label the container, or render the text as a labeled node.
- Changes the user must hear go through polite live regions. Nothing that changes per frame is live.
- Call `accessibility::refresh` at App level. Called inside a window update, it reports that window as inactive.
- The wasm build has no bridge to assistive technology.

Gaps that remain are in [decisions.md](decisions.md#known-limits).

## Errors

Errors are `AppError` values (`Warning` or `Error`), emitted as events. `telemetry::record_error` sends an error to the active sink. The panic hook records panics for the diagnostics page.

## Adding features

For pages, commands, themes and locales, see [CONTRIBUTING.md](../CONTRIBUTING.md#how-to-add-things).
