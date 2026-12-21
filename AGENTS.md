# AGENTS.md

Hard rules for humans and coding agents in this repo. They override model or
personal defaults. Setup, workflow, and PR process live in CONTRIBUTING.md.

## Comments

- Max 1-2 lines. If a comment needs a paragraph, refactor the code instead.
- A comment states a non-obvious constraint: why the code is shaped this way,
  a workaround, an invariant. Never narrate what the next line does.
- Never explain a diff or PR in code ("changed because...", "new:", "removed
  per review"). That belongs in the commit message.

## Prose

- All copy (comments, README, docs, commit text) reads like a competent human
  wrote it: direct, concrete, factual. No marketing filler. No adjectives
  doing the work facts should do.
- Banned tells: "delve", "seamless", "leverage", "It's not just X, it's Y",
  rule-of-three padding, em-dash spam.
- Doc comments (`///`) on public APIs state what callers get and any
  preconditions, in plain sentences.

## De-bloat

- Dead code is deleted, never commented out. Git keeps the history.
- Unused dependencies are removed, not left for later.
- No speculative abstractions. Write the second implementation when the
  second use case exists.

## Rust quality gates

Per-package gates. Do not use `cargo --workspace --all-features` as the
universal gate: feature unification hides missing dependencies. The demo
wrappers are root workspace members excluded from the default build
(`default-members = ["."]`), and the generator is its own workspace;
neither may be unified into the starter. CI runs clippy with
`-D warnings` on the pinned `nightly-2026-10-31` toolchain and rejects
anything less.

```sh
cargo fmt -p gpui-starter -p gpui-auth -p collab-protocol -p collab-server -p gpui-starter-full -p gpui-starter-simple --check
cargo clippy -p gpui-starter --all-features -- -D warnings
cargo clippy -p gpui-auth -- -D warnings
cargo clippy -p collab-protocol -- -D warnings
cargo clippy -p collab-server -- -D warnings
cargo test -p gpui-starter --all-features
cargo test -p gpui-auth
cargo test -p collab-protocol
cargo test -p collab-server
```

Feature selections on the root package, in separate invocations:

```sh
cargo check -p gpui-starter --no-default-features   # minimal, 4 core pages
cargo check -p gpui-starter                          # standard (default), 9 pages
cargo check -p gpui-starter --all-features           # full showcase, 25 pages
just check-minimal / just check-standard / just check-full
```

Lean tree checks (`just tree-minimal`, `just tree-standard`):

- `cargo tree -p gpui-starter --no-default-features` must not contain
  `cpal`, `symphonia`, `hound`, `rtrb`, `rustfft`, `rust_socketio`,
  `rusqlite`, any `tree-sitter` crate, or `collab-protocol`. A transitive
  `wgpu` from `gpui_platform_linux` is unavoidable; a direct `wgpu` dependency
  in the minimal tree is not allowed.
- `cargo tree -p gpui-starter` (standard) must not contain the
  addable-only stacks: `cpal`, `symphonia`, `hound`, `rust_socketio`,
  any `tree-sitter` crate, or `collab-protocol`. Transitive `wgpu` is
  allowlisted; a direct `wgpu` dependency is not.

Wasm gates: `just wasm-check` (root minimal and standard on
wasm32-unknown-unknown) and `just wasm-check-showcase` (root `full`
feature, without native-only `otlp`).

Generator gates, when `tools/create-gpui-starter` is present:
`just gen-check`, `just gen-test` (each runs the default and the
`--features tui` selections in separate invocations). Module selection is driven by
`modules.toml`; the root wiring is cfg-driven in `src/shell/page.rs` and
`src/shell/root/app_root/state.rs`. Generated projects copy the core source
and enable the selected per-module Cargo features. Edit the manifest and
module code, then regenerate the project. Demo wrappers are workspace
members checked per package in CI `Check (demo)`:
`cargo check -p gpui-starter-full`, then separately
`cargo check -p gpui-starter-simple`.

`just clippy` and `just test` run the per-package commands above. `just fmt`
is write-mode formatting (sort-derives, per-package rustfmt, taplo, rumdl),
not a check; `just check` is the standard check for the root package plus
the three workspace crates, each as its own invocation.

- Match existing patterns: imports, module layout, error handling, naming.
  Read the neighboring files first.
- Conventional Commits (`feat:`, `fix:`, ...), subject under 72 characters.
  The body explains why, not what the diff shows.

## Review lenses

For anything beyond mechanical edits, review against the relevant body of
practice. These own their details; this file does not duplicate them.

- Async code (tokio runtime, channels, cancellation): rust-async-patterns
- Tests (naming, assertions, harness layout): rust-testing
- General Rust (borrowing vs cloning, error handling, performance):
  rust-best-practices
- UI components and design conventions: gpui-kit, gpui-kit-design-guides

## Website (web/)

- Use `bun` and `bunx` in `web/`. Do not run `npm` or `npx` there.
- Before writing UI, run `bunx --bun hmziq-brand find "<need>" --compact`, then
  `bunx --bun hmziq-brand show <Name> --props`.
- Never edit `web/node_modules/@hmziqrs/`. The design kit is read-only here.
- Gates, run from `web/`: `bun run lint`, `bun run fmt:check`, `bun run check-types`,
  `bun run build`, `bun run brand:check`, `bun run i18n:check`, `bun run doctor`,
  `bun run test`.
- Load `.agents/skills/brand-ui/SKILL.md` before UI work.
