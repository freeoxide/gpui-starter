# src: the desktop app, in layers

A file may import from its own layer and the layers above it in this table.

| Layer | Holds |
|---|---|
| `foundation` | Error types, ids, timestamps, the URL scheme and locale codes |
| `runtime` | Capability registry, event queue, frame timing, root window handle |
| `platform` | OS and browser access: paths, clock, embedded assets, shortcuts, IPC, single instance |
| `ui` | Reusable widgets, canvas, floating windows, waveform |
| `persistence` | SQLite migrations |
| `state` | `AppConfig`, the records saved in it, and its migrations |
| `services` | App-wide work with no page of its own: actions, commands, locale, theme, auth, notifications, updater |
| `features` | Pages, the command palette, the tour, the notch and menu-bar charts |
| `gallery` | The component gallery |
| `shell` | The window frame: page table, routes, menus, title and status bars, tray, browser history |
| `app` | Startup order, window creation, restart |

`main.rs` and `web.rs` start the app. `lib.rs` re-exports modules under short
paths, such as `crate::routes` for `shell::route`.

One exception: any layer may import `shell::page` and `shell::route`. They name
the destinations, and the page table has to list every feature.

## When a lower layer needs a higher one

Register a handler at startup in `app/init.rs`. `commands::set_handler` and
`shortcuts::set_handler` work this way.

## Inputs

- `../modules.toml`: which module owns each file. Update it when a file moves.
- `../locales/`, `../themes/`, `../assets/`: embedded at compile time.

## Check

`just check-minimal`, `just check-full`, `just clippy` and `just test`.
`../tests/architecture.rs` fails when an import points the wrong way.
