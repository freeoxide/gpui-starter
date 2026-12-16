# Migrating from 0.2 to 0.3

0.3 changes the default build, not the release identity. The binary is
still `gpui-starter`, the app id is still `com.gpui-starter.app`, the
`gpui-starter://` scheme is unchanged, and a release still ships the same
18 assets. Details: `docs/releasing.md`.

## What changed for a root checkout

| 0.2 | 0.3 |
|---|---|
| `cargo run` opened the full 25-page app | `cargo run` opens the standard starter (9 pages) |
| Heavy stacks were unconditional dependencies | They sit behind addable features (`full` / `--all-features`) |
| Every page was constructed at startup | Pages are still constructed eagerly at startup into the `AppRoot` page map; only the active page renders |

To get the old behaviour back:

```sh
cargo run --all-features          # root showcase, 25 pages
just demo-full                    # same app through the demo/full wrapper
```

To get the smallest app:

```sh
cargo run --no-default-features   # 4 core pages
just demo-simple                  # same selection in demo/simple
```

Feature selections replace the old all-in build:

- `default = ["standard"]`: core pages plus the standard modules.
- `--no-default-features`: the 4 core pages only.
- `full` (`--all-features`): all 25 pages plus the heavy stacks.

The minimal tree must not contain `wgpu`, `cpal`, `symphonia`, `hound`,
`rust_socketio`, `rusqlite`, any `tree-sitter` crate, or `collab-protocol`.
See `docs/demo-matrix.md` for the full gate lists.

## Saved config and deep links

The root build keeps all 25 `Page` variants, so an existing config with an
`active_route` for a page still loads. If that page is disabled in the
current selection, the shell opens Home instead and reports a notice on
the error surface. Nothing is migrated or deleted.

Generated projects are different: in cfg-driven mode their page enum is
retained in full and `Page::all()`/Cargo features prune the available
pages, so a deep link to a removed host is rejected (the fallback pruned
rendering prunes the enum itself). Add the module back with the generator
instead of editing the generated enum.

## Music and global chrome

Music no longer mounts a global now-playing bar. The transport lives at
the bottom of the Music page and playback is simulated in the page engine;
real output is the `audio` module. If you script against the global bar
node (`now-playing-bar` outside the Music page), move that handling into
the page.

## Generated projects

Use the generator for module changes in a generated project:

```sh
create-gpui-starter add music
create-gpui-starter add canvas infinite-canvas
create-gpui-starter remove music
create-gpui-starter list
```

Core pages (Home, Settings, About, Error Playground) cannot be removed.
Removing a module with dependents is refused unless you pass
`--with-dependents`. A hand-edit to a generated file blocks the operation
(exit 3); `--force` rewrites generator-owned files only. Files the
generator does not own are never touched.

Collab is now an addable module. `add collab-canvas` vendors
`collab-protocol` and `collab-server` into the project, adds a
`collab-server` just recipe, and defaults to `127.0.0.1:3001`. The app
opens in demo mode with the server down. Loopback only, no auth. Run the
server yourself with `just collab-server`; the generator never starts it.

## i18n and errors

No change for the root starter: i18n and the error surface ship by
default, with `en` and `zh-CN`. Generated minimal projects ship `en.yml`
only; add the `locale-zh` module for Chinese. Duplicate locale keys across
modules are a generator error, not a silent overwrite.

## Wasm

`wasm/build.sh` default is now explicit: showcase (`--all-features` on the
root lib). Build the starter with `--standard` (default features, 9
pages) or `--minimal` (4 pages). The wasm-bindgen CLI pin (0.2.129) is
unchanged, and serving still needs the COOP/COEP headers from
`wasm/serve.sh`. Local gates: `just wasm-check` (minimal and standard),
`just wasm-check-showcase`.

## Release installs

No action needed. Existing installs update to the standard starter
through the usual manifest flow, keeping the same binary name, app id,
scheme, and asset names.