# Architecture

GPUI Starter is a desktop application boilerplate built with the [GPUI](https://github.com/zed-industries/zed) framework from Zed, targeting macOS, Linux (X11/Wayland), Windows, and the browser (wasm32). It ships working implementations of the cross-cutting concerns every desktop app needs — persisted settings, i18n, theming, background tasks, telemetry, notifications, diagnostics, and an in-app command palette — so you can start building your own features on day one.

## Dependency Foundations

The UI foundation is [GPUI Kit](https://github.com/longbridge/gpui-kit) 1.0.0 from crates.io (`gpui-kit` + `gpui-component` + `gpui-kit-assets`), built on Zed's official `gpui` 0.3.0 and its `gpui_platform` 0.3.0 backend family (kit 1.0.0 pins the engine at `=0.3.0`). That is the same source the kit shipped earlier as the separately published `gpui-pre` snapshot; 1.0.0 moved onto Zed's crates.io releases, so the UI foundation no longer depends on the kit maintainer's publishing pipeline. Every crate in the graph resolves to exactly ONE gpui copy and ONE kit copy; that single-copy discipline drives every override below. The kit keeps its `gpui-pre` feature name for this backend and still depends on `gpui-pre-macros` 0.3.16 for its facade macros, which is why that crate remains in the lock.

Two libraries are overridden because no upstream release targets this kit line yet. The rule is no vendoring (copying sources into this repo as path deps forks maintenance and defeats review/update); both overrides sit on top of a real remote pin and are deleted when upstream catches up:

- **gpui-form** — pinned to the fork @`e967e8f`, the hmziqagent `chore/track-kit-1.0.0` branch (package renamed `freeoxide-gpui-form` at 0.11.0, lib name still `gpui_form`; its `gpui = "0.3.0"` / `gpui-kit = "1.0.0"` requirements unify on the app's `gpui = "=0.3.0"` / kit 1.0.0 resolution). Freeoxide `master` still pins the `gpui-pre` 0.3.16 + kit 0.13.0 line, which cannot unify with 1.0.0's official gpui, so the pin points at the fork branch ahead of the freeoxide merge; re-pin to the freeoxide `master` tracking merge once it lands. The fork carries the kit-0.7 migration because no stayhydated rev targets kit 0.7 and the stayhydated git pin drags a second `gpui-kit-assets` into the graph, which cargo's `links = "gpui-kit-default-icons"` one-copy rule rejects. The rev resolves from the hmziqagent remote as written; the temporary `[patch."https://github.com/freeoxide/gpui-form"]` table that bridged an earlier pre-merge window by resolving from the sibling checkout `../gpui-form/crates/gpui-form` is deleted and re-locked (the run-1 vendor tree and the stayhydated patch table are likewise gone, and `tests/qa_migration.rs` fails if a patch table reappears). Satellites follow the fork's migrated graph: `koruma` 0.9 from crates.io with no fluent features (`gpui-form-derive` emits consumer-resolved koruma code, so a second koruma copy would type that code against a different API); the only `es-fluent-*` crates left in the lock are koruma-collection's non-optional build chain, and no app-facing es-fluent crate remains. `jiff` 1.0.2 is shared by the kit's pickers, the fork's date picker and the gallery since the fork's `jiff` line moved 0.2 → 1.0; `gpui` 0.3.0 declares a `jiff` 0.2 dependency of its own, so a 0.2 copy builds for gpui alone. The fork's migration also replaced the app's message stack: app-owned strings live in `locales/en.yml` and `locales/zh-CN.yml`, embedded at compile time by the crate-root `rust_i18n::i18n!` backend in `src/lib.rs` and read through the `crate::i18n::localize` facade (`src/services/i18n.rs`). rust-i18n 4 is the only i18n crate in the graph, and it is the same backend gpui-kit and gpui-form use; `app::set_locale` drives every translation set through the process-wide rust-i18n locale plus the `gpui_form::i18n` bridge, which also switches gpui-kit's component locale.
- **gpui-query** — no published version targets gpui 0.3 yet (0.3.1 still asks for gpui 0.2), so a `[patch.crates-io]` override points the registry requirement (`0.3`, kept in lockstep with the bridge's stamped version) at our fork branch `gpui-0.3` @`fc622eb` on hmziqagent/gpui-query: published v0.3.1 plus ONE workspace line swapped to `gpui = "0.3.0"`. The branch is purely additive and upstreamable — drop the patch once gpui-query ships gpui 0.3 support on crates.io.

`git revert 32bc8c4` was the Phase-2 swap's rollback before the kit-0.7 series landed on top (also restoring the Phase-1 `gpui-query` pin `f84eac4`, orphaned but still fetchable); rolling back the kit-0.7 migration means reverting its commit series, `6421c0d` through `HEAD`. Under freeoxide-gpui-form 0.10.0 the generated `<N>FormFields`/`<N>FormComponents` members use `{field}_{component}` names (`name_input`, not form 0.6's raw field names).

## Module Map

The crate is layered under `src/`: `main.rs` and `web.rs` are the entry points, and `lib.rs` re-exports the layers' modules under flat crate paths (`crate::app_state` is `state::config_store`, `crate::routes` is `shell::route`, `crate::views` is `features::pages`, and so on).

| Module | Description | Depends on |
|---|---|---|
| `main` / `web` | Entry points. `web::bootstrap` runs single-instance preflight, calls `app::init`, then installs the single-instance listener and the tray (macOS/Windows); the wasm `#[wasm_bindgen(start)]` entry boots the same path. | `single_instance`, `app`, `events`, `tray` |
| `app` | Top-level initialization, window creation, keybindings, actions, locale/theme helpers, lifecycle stages, crash marker, dev reload. | Almost everything (the orchestrator). |
| `foundation` | `AppError` + `AppErrorSeverity` (`errors`), `EventId`/`TaskId` (`ids`), `AppTimestamp` (`time`), argument validation. | — |
| `runtime` | Cross-cutting runtime: `CapabilityRegistry` (`capabilities`) and the application-wide event bus `AppEventQueue` (`events`). | `ids`, `time`, `errors`, `routes` |
| `state` | Persisted configuration (`config_store`, re-exported as `app_state`), config validation, and `AppConfig` schema migrations (`config_migrations`). | `paths`, `errors`, `routes`, `notifications::inbox` |
| `services` | Feature services: `commands` (palette registry: `CommandId`, availability, dispatch), `storage` (SQLite via `rusqlite` natively, an OPFS-backed web store on wasm), `telemetry` (pluggable sinks: disabled / local-only / remote), `notifications` (native + in-app + inbox, per-platform backends), `tasks`, `connectivity`, `session`, `error_surface`, `undo_stack`, `desktop_actions`, `accessibility`, `secure_storage`, `first_run`, `i18n`, `logging`, `crash_report`, `updater` (signed-manifest auto-updates), `tokio_runtime`, `streaming`. | `capabilities`, `events`, `app_state`, `paths` |
| `shell` | App chrome: `root` (the `AppRoot` view owning sidebar, title bar, page views, routing), `route` (`AppRoute`, URL/deep-link/hash parsing), `page` (`Page` enum: titles, hosts, icons, ordering), `account_menu`, `menus` (kit `AppMenuBar` construction). | `events`, `routes`, `page`, `views::*` |
| `features` | Pages and overlays: `pages` (`home`, `form_page`, `settings`, `notifications`, `diagnostics`, `about`, `query_playground`, `query_devtools_v2`, `error_playground`, `render_error`), re-exported as `views`; `command_palette` + `palette` (launcher overlay, fuzzy filter), re-exported as `launcher`. | Each view depends on relevant subsystems. |
| `platform` | Platform layering: `paths` (config/data/log dirs), `process::single_instance` (IPC forwarding), `input::shortcuts` (global hotkeys), `ipc` (second-instance command protocol), `desktop_shell::tray` (macOS + Windows), `win_toast`, `toast_identity`, `deep_link_registration` (Windows HKCU), `clock` (wasm-safe time), `environment`, `liquid_glass`, and `web` (wasm bridges: hash router, favicon/title, clipboard, connectivity). | `capabilities`, `ids` |
| `persistence` | SQLite schema migrations (`db_migrations`), native-only. | `storage` |
| `gallery` | The component gallery page: a registry of demo sections per kit component family. | kit components |
| `ui` | App-level widgets (`virtual_list`). | kit components |

Tests live next to the modules as `*.test.rs` files plus the integration suites in `tests/`.

## Initialization Order

`app::init` runs inside the GPUI `App` callback. The sequence matters because later steps depend on earlier ones.

```
1.  Wasm only: register embedded fonts (browser tabs have no system fonts)
2.  lifecycle::install_panic_hook()
3.  gpui_kit::init(cx)                                 -- must precede all component use
4.  app_state::initialize(cx)                          -- loads persisted config from disk
5.  lifecycle crash marker: pin data dir, check previous crash, write marker
6.  logging::initialize(cx)                            -- tracing subscriber (file native, console on wasm)
7.  Windows only: deep-link scheme registration under HKCU (best-effort)
8.  capabilities::initialize(cx)                       -- registry plus the default-enabled list
9.  gpui_form::i18n::init(cx)                          -- installs the gpui-form i18n global (locale bridge)
10. set_locale(&locale_to_use, cx)                     -- persisted locale, or system-detected on first run
11. Embedded themes registered; persisted theme applied
12. ThemeRegistry::watch_dir(themes/, ...)             -- hot-reloadable theme files (native dev checkout)
13. Theme scrollbar_show restore                       -- from persisted config
14. cx.observe_global::<Theme>(...)                    -- auto-persist theme changes
15. Action handlers: SwitchTheme, SwitchThemeMode, SelectLocale
16. events::AppEventQueue + launcher::LauncherOpen installed as globals
17. tasks, error_surface, undo_stack, shortcuts, tokio runtime, connectivity (+ first probe), desktop_actions, accessibility, secure_storage, session, storage, db migrations (native), telemetry -- the runtime_services_init block
18. crash_report::initialize(cx)                       -- pending reports upload when the last run crashed
19. notifications::inbox::initialize(cx)
20. notifications::initialize(cx)
21. updater::initialize(cx) + check_pending_swap
22. Wasm only: platform::web bridges install (hash router, favicon/title, connectivity)
23. Key bindings registered (secondary-k, /, secondary-q on macOS or alt-f4 elsewhere, ctrl-r restart on unix/windows — `secondary` is cmd on macOS, ctrl elsewhere)
24. Action handlers: Quit, Restart, About, OpenDiagnostics, ExecuteCommand
25. Lifecycle stage set to Running
```

After `init` returns, `bootstrap` calls `create_new_window` which opens the first `AppRoot` window.

### Shutdown Order

Triggered by the `Quit` action. Runs inside a `cx.spawn` to allow async drain:

```
1. root::flush_window_bounds(cx)     -- persist final window position, bypassing the debounce
2. tasks::drain_with_timeout(5s)     -- wait for background tasks
3. single_instance::shutdown(cx)
4. desktop_actions::shutdown(cx)
5. shortcuts::shutdown(cx)
6. app_state::force_save(cx)         -- final config flush
7. storage::shutdown(cx)
8. telemetry::shutdown(cx)           -- flush + OpenTelemetry provider shutdown
9. logging::shutdown(cx)
10. crash_report::shutdown(cx)
11. lifecycle::remove_crash_marker()
12. cx.quit()
```

## State Management

### AppConfig (persisted)

Defined in `src/state/config_store.rs` (re-exported as `crate::app_state`). Serialized as JSON to `{config_dir}/state.json` using atomic writes. Fields include:

- `version` — `AppConfig` schema version
- `theme` — active theme name
- `locale` — `"en"` or `"zh-CN"`
- `active_route` — last navigated `AppRoute`
- `sidebar_collapsed` — sidebar collapse state
- `native_notifications_enabled` — OS notification toggle
- `global_shortcut_enabled` — global hotkey toggle
- `first_run_completed` — first-run gate
- `notification_inbox` — persisted notification items
- `window_bounds` — saved window position and size
- `scrollbar_show` — scrollbar visibility preference
- `granted_permissions` / `denied_permissions` — permission prompts the user answered
- `update_channel` / `last_update_check` — auto-updater state
- `show_frame_time` — frame-time overlay toggle

Every mutation goes through `app_state::update_config(cx, |config| { ... })`, which normalizes the config, writes to disk, and replaces the global. If the write fails, `last_save_error` is set but the in-memory state still updates — the app never blocks on I/O.

On load, corrupt JSON is quarantined (renamed to `.json.bad`) and defaults are used instead.

### AppEventQueue (transient)

Defined in `src/runtime/events.rs`. A `Global` containing `Vec<AppEvent>`. Producers call `events::emit(kind, cx)`. The root view consumes with `events::drain(cx)`, which takes all events and resets the queue. This is a manual observer pattern — setting the global triggers GPUI's `observe_global` machinery.

### Entity pattern

GPUI uses `Entity<T>` (analogous to `Rc<RefCell<T>>` with reactive notifications). Views are always `Entity<SomeView>`, created via `cx.new(|cx| SomeView::new(cx))`. When a view's internal state changes, calling `cx.notify()` schedules a re-render of just that entity.

Global state uses GPUI's `Global` trait instead of entities. The project adopts a convention:

- **Singleton state** (config, telemetry snapshot, storage snapshot, lifecycle state): `impl Global for T`, set/read via `cx.set_global(...)` / `cx.global::<T>()`.
- **Views** (pages, title bar, root): `Entity<T>` where `T: Render`, observed via `cx.observe(...)` or `cx.observe_global::<SomeGlobal>(...)`.

## View System

### How views work

Each page is a struct implementing `gpui::Render`:

```rust
pub struct HomePage { /* fields */ }

impl Render for HomePage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // Return an element tree
    }
}
```

`AppRoot` owns a `HashMap<Page, AnyView>` of constructed pages. Pages are built once during `AppRoot::new` by iterating `Page::all()` through `create_page` and kept alive for the app's lifetime.

### Routing

`AppRoute` (in `src/shell/route.rs`, re-exported as `crate::routes`) is the routing type. It has two variants:

- `Page(Page)` — maps directly to a sidebar page.
- `SettingsNotifications` — a sub-route that still renders the Settings page but with the notifications tab active.

`AppRoot::set_route` updates `active_route`, persists it to `AppConfig`, and calls `cx.notify()` to trigger a re-render. The `render` method calls `self.active_page_view()` which matches the current page to the correct entity.

### Sidebar navigation

The sidebar iterates `Page::all()` and renders a `SidebarMenuItem` for each, wrapped in an app-side `NavItem` that carries selection state and direct assistive-tech activation. Clicking an item calls `this.set_route(AppRoute::page(*page), window, cx)` directly with the window from the click handler. (Event-queue navigation, by contrast, is deferred to the root window via `defer_to_root_window`.) The active page is highlighted via `.active(...)`.

### Deep links

Routes double as URL schemes (`gpui-starter://settings`). `AppRoute::parse_deep_link` converts a URL string into an `AppRoute`. Deep links arrive as `AppEventKind::DeepLinkReceived(link)` events, which `AppRoot` parses and navigates to.

## Data Flow

The application follows a unidirectional data flow:

```
User action / System event
        |
        v
  events::emit(AppEventKind, cx)        -- or direct action handler
        |
        v
  AppEventQueue (Global)                -- transient buffer
        |
        v
  AppRoot::observe_global::<AppEventQueue>
        |
        v
  events::drain(cx)                     -- consume all pending events
        |
        v
  Match on AppEventKind:
    Navigate(route)    --> set_route --> update_config --> cx.notify()
    DeepLinkReceived   --> parse_deep_link --> set_route --> cx.notify()
    RemoteCommand      --> IPC-forwarded command translated into in-process actions
    AppError           --> error_surface::report --> cx.notify()
    DiagnosticsChanged   --> ignored (empty arm)
    Test                 --> logged (no state change)
        |
        v
  GPUI re-renders affected Entity<...> views
```

For actions (keybindings, menu items, command palette):

```
Action dispatched
    |
    v
cx.on_action handler
    |
    v
commands::execute(CommandId, cx)       -- or direct subsystem call
    |
    v
Subsystem updates global state
    |
    v
cx.set_global(updated_snapshot)
    |
    v
observe_global callbacks fire
    |
    v
cx.notify() on affected entities
    |
    v
Re-render
```

## Adding Features

### Add a new page

1. Create `my_page.rs` under `src/features/pages/` with a struct implementing `Render`.
2. Add `mod my_page;` and `pub use my_page::MyPage;` to `src/features/pages/mod.rs`.
3. Add a variant to `Page` in `src/shell/page.rs` with `title()`, `title_key()`, `host()`, and `icon()` entries, and add it to `all()` (cfg-gated when module-gated).
4. No route-table edits: `AppRoute::to_url` and `AppRoute::parse_deep_link` (`src/shell/route.rs`) both derive their URL segment from `Page::host`.
5. Add a cfg-gated match arm in `create_page` in `src/shell/root/app_root/state.rs` constructing the page; `AppRoot::new` builds the page map from `Page::all()` via `create_page`, so no new field is needed.
6. Add a `CommandId::OpenMyPage` variant in `src/services/commands.rs` with registry entry and execute dispatch.

### Add a new command

1. Add a variant to `CommandId` in `src/services/commands.rs`.
2. Add a `command(...)` entry to the const `REGISTRY` table with title, subtitle, and icon.
3. Implement `availability()` logic for the new variant (return `enabled: true` if always available).
4. Add a match arm in `execute()` that performs the action.
5. If the command should be undoable, integrate with `undo_stack`.

### Add a new theme

1. Create a `.json` theme file in `themes/` at the project root.
2. The file is auto-detected by `ThemeRegistry::watch_dir` during init (native dev checkouts; shipped binaries and wasm carry the embedded theme set instead).
3. No code changes required. The theme appears in the app-menu Theme submenu after reload (dev `watch_dir` only; shipped builds use the embedded set).

### Add a new locale

1. Add a `<code>.yml` catalog under `locales/` mirroring the keys of `locales/en.yml`. The crate-root `rust_i18n::i18n!` macro (`src/lib.rs`) embeds every file under `locales/` at compile time; there is no locale registry.
2. Add the locale constant to `src/app/locale.rs` (alongside `LOCALE_EN`, `LOCALE_ZH_CN`), add it to `KNOWN_LOCALES` in `src/state/config_validation.rs`, and extend the locale check in `AppConfig::normalized()` (`src/state/config_store.rs`).
3. Add the locale to the language menus; the settings and home pages enumerate the supported locales explicitly.

Switching goes through `app::set_locale` (`src/app/locale.rs`): it sets the process-wide rust-i18n locale, forwards it through `gpui_form::i18n::change_locale` (which also switches gpui-kit's component locale), persists the choice, and refreshes windows.

## Key Patterns

### Entity\<Model\> + Render

All UI components are `Entity<T>` where `T: Render`. Construction uses `cx.new(|cx| T::new(cx))`. State mutations call `cx.notify()` to schedule a re-render. The framework calls `render()` on the next frame, producing an element tree via the builder API (`div().child(...).flex()`).

### cx.spawn for async work

Long-running or I/O-bound work uses `cx.spawn(async move |cx| { ... })`. The closure receives an async-capable context. Call `cx.update(...)` inside the future to re-enter the synchronous GPUI context and update state. The returned `Task` is detached with `.detach()` or awaited.

```rust
cx.spawn(async move |cx| {
    let result = some_async_work().await;
    cx.update(|cx| {
        // synchronous app-level state update
    });
}).detach();
```

`AsyncApp::update` is infallible in this gpui snapshot; the fallible form is updating an entity through a `WeakEntity<T>` handle, which returns `Err` when the entity was released:

```rust
weak.update(cx, |this, cx| {
    this.on_result(result, cx);
    cx.notify();
})
.ok(); // drop is an expected shutdown path
```

### Global state via entities and Global trait

Two patterns coexist:

1. **`impl Global for T`** — for singleton snapshots (config, telemetry, connectivity, lifecycle). Set via `cx.set_global(value)`, read via `cx.global::<T>()` or `cx.try_global::<T>()`. Changes notify observers via `cx.observe_global::<T>(callback).detach()`.

2. **`Entity<T>`** — for views and models with identity. Created with `cx.new(|cx| T::new(cx))`. Observed with `cx.observe(&entity, callback).detach()`. Rendered by returning `entity.clone().into()` as `AnyView`.

### Capability tracking

Every subsystem registers its status in `CapabilityRegistry` on init. The status includes `supported`, `enabled`, `degraded`, `reason`, and `last_error`. The diagnostics page reads this registry to display system health.

### Accessibility

Accessibility runs on gpui's native AccessKit bridge: macOS NSAccessibility, Windows UIA, Linux X11/Wayland AT-SPI. The wasm stack ships no bridge, so accessibility is inactive there. An element is announced only when it has an `.id(...)` and a role, applied through gpui's `role`/`aria_*` builders or the `A11yExt` helpers in `services/accessibility.rs`. The shell exposes landmarks (navigation, main, status, page heading) and changes a user must hear are announced through polite live regions (command palette selection and result count, form results, errors). `accessibility::initialize` registers the `accessibility` capability; a snapshot global tracks bridge state and active-window counts, refreshed on window open/close and when assistive technology connects or disconnects mid-session. The diagnostics page renders both.

### Error handling

Errors flow through two paths:

- **Structured**: `AppError` enum with `AppErrorSeverity` (Warning / Error). Emitted as `AppEventKind::AppError` and displayed via `error_surface::report`.
- **Telemetry**: `telemetry::record_error` sends errors to the active sink.

Neither path panics. The panic hook in `lifecycle` captures unexpected panics and logs them for the diagnostics page.

### Window bounds persistence

`AppRoot` registers `cx.observe_window_bounds(...)` which feeds the current window position and size into the debounced `app_state::update_config` writes; `root::flush_window_bounds` persists the final bounds at quit, bypassing the debounce. On next launch, `create_new_window` reads `persisted_bounds` and restores the window.

### Atomic config writes

The config store (`app_state::update_config` / `force_save`) writes through `AtomicWriteFile` to prevent partial writes. If the process crashes mid-write, the previous config file remains intact.
