# Migrating from 0.2 to 0.3

0.3 is the current source. It has not been released: `Cargo.toml` still says
0.2.1, and the latest published build is 0.2.0. It changes the default build,
not the app identity. The binary is still `gpui-starter`, the app id is still
`com.gpui-starter.app`, and the `gpui-starter://` scheme is unchanged.

## What changed for a root checkout

| 0.2 | 0.3 |
|---|---|
| `cargo run` opened the full 25-page app | `cargo run` opens the standard starter (9 pages) |
| Heavy stacks were unconditional dependencies | They sit behind addable features (`full`) |

To get the old build back:

```sh
cargo run --features full         # root showcase, 25 pages
just demo-full                    # same selection through demo/full
```

To get the smallest app:

```sh
cargo run --no-default-features   # 4 core pages
just demo-simple                  # same selection through demo/simple
```

The minimal tree must not contain the banned crates listed in
[demo-matrix.md](demo-matrix.md), or a direct `wgpu` dependency. A transitive
`wgpu` from `gpui_platform_linux` is allowed.

## Saved config and deep links

The root build keeps all 25 `Page` variants, so a saved `active_route` still
loads. If the current build does not include that page, the shell shows Home.

In cfg-driven generated projects the page enum keeps every variant, and
`Page::all()` with the Cargo features decides which pages exist. A deep link to
a removed page is rejected. To bring the page back, add the module with the
generator instead of editing the generated enum.

## Music

The Music page owns its transport bar. Its playback is simulated by the page
engine; real audio output comes from the `audio` module. If you script against the `now-playing-bar`
node outside the Music page, move that handling into the page.

## Generated projects

Use the generator for module changes: `create-gpui-starter add`, `remove` and
`list`. Core pages cannot be removed. The rules for dependents, hand-edited
files and `--force`, and the vendored collab server, are in
[cli.md](cli.md#subcommands).

## i18n and errors

The root starter ships `en` and `zh-CN`. Generated minimal projects ship `en.yml`
only; add the `locale-zh` module for Chinese. Duplicate module, feature, page, or title keys
are generator errors, not silent overwrites.

## Wasm

`wasm/build.sh` builds the showcase (`--features full`) by default. Pass
`--features standard` (9 pages) or `--minimal` (4 pages) to build the starter.
The wasm-bindgen CLI must match the `=0.2.129` pin in `Cargo.toml`. Serving
needs the COOP/COEP headers that `wasm/serve.sh` sets.

Local gates: `just wasm-check` (minimal and standard) and
`just wasm-check-showcase`.
