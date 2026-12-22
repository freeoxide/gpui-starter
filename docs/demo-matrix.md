# Demo and build matrix

Packages, feature selections, and the CI lane or `just` recipe that checks each one.

Root-package commands name `-p gpui-starter` explicitly, and each package gets its own invocation: unified features across packages can hide a missing dependency. All root lanes use the pinned `nightly-2026-10-31` toolchain.

## Matrix

| Target | Package / workspace | Selection | Pages | Lane |
|---|---|---|---|---|
| Root minimal | `gpui-starter` (root workspace) | `--no-default-features` | 4 core | CI `Check (minimal)` (macOS); `just check-minimal`, `just tree-minimal` |
| Root standard | `gpui-starter` | default features (`standard`) | 9 | CI `Check`, `Check (Linux)`, `Check (Windows)`; `just check-standard` |
| Root full | `gpui-starter` | `--all-features` (`full` plus the [extra features](features.md#root-feature-selections)) | 25 plus heavy stacks | CI check/clippy/test lanes scoped to `-p gpui-starter --all-features`; `just check-full` |
| Auth crate | `gpui-auth` (`crates/gpui-auth`) | default | n/a | Per-package clippy/test in CI; `just clippy` / `just test` |
| Collab crates | `collab-protocol`, `collab-server` (`demo/collab-*`) | default | n/a | Per-package clippy/test in CI; `just collab-server` runs the server |
| Demo full | `gpui-starter-full` (`demo/full`) | wrapper selects `full` | 25 showcase | CI `Check (demo)`; `just demo-full` |
| Demo simple | `gpui-starter-simple` (`demo/simple`) | wrapper selects minimal | 4 core | CI `Check (demo)`; `just demo-simple` |
| Generator | `create-gpui-starter` (`tools/create-gpui-starter`) | n/a | n/a | `generated.yml` generator job; `just gen-check`, `just gen-test` |
| Generated minimal | new project, `--preset minimal` | cfg-driven copied wiring | 4 core | `generated.yml` on Linux (PR); nightly OS rows |
| Generated standard | new project, `--preset standard` | cfg-driven copied wiring | 9 | `generated.yml` on Linux (PR); nightly OS rows |
| Generated full | new project, `--preset full` | all modules | 25 | `generated.yml` nightly Linux row |

`default-members = ["."]` keeps the demo wrappers out of the default build, so plain `cargo run` builds only the starter. The generator is excluded from the root workspace and has its own, so its features cannot unify into the starter.

## Lean tree gates

CI `Check (minimal)` runs `cargo tree -p gpui-starter --no-default-features --prefix none` for the minimal gate and `cargo tree -p gpui-starter --prefix none` for the standard gate.

- Minimal must not contain `cpal`, `symphonia`, `hound`, `rtrb`, `rustfft`, `rust_socketio`, `rusqlite`, any `tree-sitter` crate, or `collab-protocol`. A transitive `wgpu` from `gpui_platform_linux` is unavoidable. A direct `wgpu` dependency is not allowed.
- Standard must not contain the addable-only stacks: `cpal`, `symphonia`, `hound`, `rust_socketio`, any `tree-sitter` crate, or `collab-protocol`. SQLite storage is allowed in standard. Transitive `wgpu` is allowed. A direct `wgpu` dependency is not.

Run them locally with `just tree-minimal` and `just tree-standard`. `cargo tree -p gpui-starter --all-features` is the showcase tree and may contain all of the above.

## Wasm rows

| Target | Selection | Lane |
|---|---|---|
| Root starter, minimal | `-p gpui-starter --lib --no-default-features` on `wasm32-unknown-unknown` | CI `Check (wasm)`; `just wasm-check` |
| Root starter, standard | `-p gpui-starter --lib` (default features) | CI `Check (wasm)`; `just wasm-check` |
| Root showcase | `-p gpui-starter --lib --features full` | `just wasm-check-showcase`; nightly `generated.yml` wasm job (`--all-features`) |
| Generated minimal | generated project `--lib` on wasm32 | nightly `generated.yml` wasm job |

`wasm/build.sh` builds the showcase by default. `--features standard` and `--minimal` build the starter instead. `just wasm-release` runs `wasm/build.sh --release`. The harness needs the COOP/COEP headers that `wasm/serve.sh` sends.

## Generator rows

The generator test suite (`tools/create-gpui-starter/tests/generator.rs`) covers single-module add and remove, so each module does not get its own CI job. That suite runs on pull requests in the `generated.yml` generator job. `curated_combinations_resolve` covers the canvas and audio module groups.

Experimental modules run an add-then-remove round trip only when `GENERATOR_EXPERIMENTAL=1` is set. The nightly generator schedule sets it. See [docs/features.md](features.md) for the module list.

`create-gpui-starter` does not build or start the app or the collab server. After `add collab-canvas`, run `just collab-server` in the generated project. The server binds 127.0.0.1 unless `COLLAB_HOST` is set, and it has no authentication. Do not expose it to a network.
