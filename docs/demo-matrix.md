# Demo and build matrix

Packages, feature selections, and the lane that checks each one. The plan
in `docs/plans/28-lean-starter-and-scaffold.md` owns the rationale; this
page is the current matrix only.

All root lanes use the pinned `nightly-2026-10-31` toolchain. Root-package
commands name `-p gpui-starter` explicitly. Separate invocations matter:
unified features across packages can hide a missing dependency.

## Matrix

| Target | Package / workspace | Selection | Pages | Lane |
|---|---|---|---|---|
| Root minimal | `gpui-starter` (root workspace) | `--no-default-features` | 4 core | CI `Check (minimal)` (macOS); `just check-minimal`, `just tree-minimal` |
| Root standard | `gpui-starter` | default features (`standard`) | 9 | CI `Check`, `Check (Linux)`, `Check (Windows)`; `just check-standard` |
| Root full | `gpui-starter` | `--all-features` (`full`) | 25 plus heavy stacks | CI check/clippy/test lanes scoped to `-p gpui-starter --all-features`; `just check-full` |
| Auth crate | `gpui-auth` (`crates/gpui-auth`) | default | n/a | Per-package clippy/test in CI and `just clippy` / `just test` |
| Collab crates | `collab-protocol`, `collab-server` (`demo/collab-*`, root workspace members) | default | n/a | Per-package clippy/test in CI; `just collab-server` runs the server |
| Demo full | `gpui-starter-full` (`demo/full`, root workspace member) | wrapper selects full | 25 showcase | CI `Check (demo)` when present; `just demo-full` |
| Demo simple | `gpui-starter-simple` (`demo/simple`, root workspace member) | wrapper selects minimal | 4 core | CI `Check (demo)` when present; `just demo-simple` |
| Generator | `create-gpui-starter` (`tools/create-gpui-starter`, separate workspace) | n/a | n/a | `generated.yml` unit/CLI job; `just gen-check`, `just gen-test` |
| Generated minimal | new project, `--preset minimal` | cfg-driven copied wiring, `en` only | 4 core | `generated.yml` on Linux (PR); nightly OS rows |
| Generated standard | new project, `--preset standard` | cfg-driven copied wiring | 9 | `generated.yml` on Linux (PR) |
| Generated full | new project, `--preset full` | all modules | 25 | `generated.yml` nightly Linux row |

The root workspace holds the root package, `crates/gpui-auth`, the two
collab crates under `demo/`, and `demo/full`/`demo/simple`. The demos are
excluded from the default build by `default-members = ["."]`, so plain
`cargo run` builds only the starter. The generator
(`tools/create-gpui-starter`) is a separate workspace, so its features
cannot unify into the starter.

## Lean tree gates

CI `Check (minimal)` runs both checks with
`cargo tree -p gpui-starter --prefix none`:

- Minimal (`--no-default-features`) must not contain: `cpal`,
  `symphonia`, `hound`, `rtrb`, `rustfft`, `rust_socketio`,
  `rusqlite`, any `tree-sitter` crate, or `collab-protocol`. A transitive
  `wgpu` from `gpui_platform_linux` is unavoidable; a direct `wgpu` dependency
  is not allowed.
- Standard (default features) must not contain the addable-only stacks:
  `cpal`, `symphonia`, `hound`, `rust_socketio`, any `tree-sitter`
  crate, or `collab-protocol`. SQLite storage is allowed in standard.
  Transitive `wgpu` is allowlisted; a direct `wgpu` dependency is not.

Run them locally with `just tree-minimal` and `just tree-standard`.
`cargo tree -p gpui-starter --all-features` is the showcase tree and may
contain all of the above.

## Wasm rows

| Target | Selection | Lane |
|---|---|---|
| Root starter, minimal | `-p gpui-starter --lib --no-default-features` on `wasm32-unknown-unknown` | CI `Check (wasm)`; `just wasm-check` |
| Root starter, standard | `-p gpui-starter --lib` (default features) | CI `Check (wasm)`; `just wasm-check` |
| Root showcase | `-p gpui-starter --lib --all-features` (CI row; `just wasm-check-showcase` uses `--features full`) | `just wasm-check-showcase`; `generated.yml` nightly wasm row |
| Generated minimal | generated project `--lib` on wasm32 | `generated.yml` nightly wasm row |

Production wasm artifacts come from `wasm/build.sh`. Its default is the
showcase selection (`--all-features`); `--standard` and `--minimal` build
the starter. Serving requires the COOP/COEP headers from `wasm/serve.sh`.

## Generator rows

Single-module add/remove proof lives in the generator test suite, not in
one CI job per module. Supported modules run generator tests on pull
requests. Experimental modules (see `docs/features.md`) are marked
experimental in the TUI and `list` output and run their single-add/remove
cases on the nightly generator schedule (`GENERATOR_EXPERIMENTAL=1`). Curated combinations in the
generator tests cover canvas plus collab, and music plus audio.

`create-gpui-starter` never builds or starts the app or the collab server.
After `add collab-canvas`, run `just collab-server` in the generated
project. The server binds loopback only and has no auth by default.