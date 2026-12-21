# Contributing to GPUI Starter

This guide covers setup, the per-package quality gates, and the module
workflow. The plan in `docs/plans/28-lean-starter-and-scaffold.md` owns the
rationale for the modular starter.

## Development Setup

**Requirements:**

- Rust toolchain `nightly-2026-10-31`, pinned. Do not use a floating
  `nightly`: upstream nightlies regress in gpui-pre-macros and make runs
  irreproducible. CI and the justfile pin this exact date.
- Known future-incompat note: builds end with a `proc-macro-error2` 2.0.1
  warning. It enters only through `koruma-derive` 0.9.0 (via `koruma` /
  `koruma-collection`, held at 0.9.0 because gpui-form-derive 0.9 emits
  consumer-resolved koruma code) and re-exports `proc_macro`, which a
  future rustc will reject (rust#127909; no removal version scheduled).
  Do not patch it for this alone. Revisit when bumping the nightly pin
  above, or when migrating gpui-form/koruma off 0.9 (`koruma-derive` 0.15
  no longer depends on it).
- macOS, Linux (X11/Wayland), or Windows (MSVC). See the Linux and Windows
  sections of [README.md](README.md) for system dependencies.

**Install the pinned toolchain and build:**

```sh
rustup toolchain install nightly-2026-10-31
rustup default nightly-2026-10-31

git clone https://github.com/freeoxide/gpui-starter.git
cd gpui-starter
cargo run                              # standard starter, 9 pages
cargo run --no-default-features        # minimal starter, 4 core pages
cargo run --all-features               # full showcase, 25 pages
```

The first build takes a while because it compiles GPUI and all dependencies.

**Demos** are root workspace members excluded from the default build
(`default-members = ["."]`); the **generator** is its own workspace:

```sh
just demo-full                         # demo/full, 25-page showcase
just demo-simple                       # demo/simple, 4 core pages
just demo-wasm                         # showcase in the browser harness
```

**Marketing site (optional):** the Astro docs site lives entirely in `web/`
and is independent of the desktop app - `cd web && bun install && bun run dev`
to work on it. Boilerplate users can delete `web/` and
`.github/workflows/deploy-docs.yml` without affecting the app.

The site is built with the `@hmziqrs/brand-*` design kit. Its gates, run from
`web/`, are `bun run lint`, `fmt:check`, `check-types`, `build`, `brand:check`,
`i18n:check`, `doctor` and `test`. Pull requests that touch `web/` run them in
CI; pushes to `master` also deploy the `gpui-starter` Cloudflare Worker.

**Development workflow (macOS):** `just mac` builds the binary, wraps it in a
`.app` bundle, and signs it locally. Open the printed `.app` path to run it.

## Quality gates

Gates are per package. There is no `--workspace --all-features` gate:
feature unification across the workspace hides missing dependencies and
pulls demo and generator workspaces into the root build.

Run the gates for the package you touched:

| Gate | Command |
|---|---|
| Root check, standard | `cargo check -p gpui-starter` (`just check-standard`) |
| Root check, minimal | `cargo check -p gpui-starter --no-default-features` (`just check-minimal`) |
| Root check, full | `cargo check -p gpui-starter --all-features` (`just check-full`) |
| Root clippy | `cargo clippy -p gpui-starter --all-features -- -D warnings` (`just clippy`) |
| Root tests | `cargo test -p gpui-starter --all-features` (`just test`) |
| Workspace crates | `cargo clippy -p gpui-auth -- -D warnings`, then the same for `collab-protocol` and `collab-server`; `cargo test -p gpui-auth`, `cargo test -p collab-protocol`, `cargo test -p collab-server` (all in `just clippy` / `just test`) |
| Formatting (check) | `cargo fmt -p gpui-starter -p gpui-auth -p collab-protocol -p collab-server -p gpui-starter-full -p gpui-starter-simple --check`, plus a `--manifest-path` check for `tools/create-gpui-starter` when present (see `.github/workflows/ci.yml`) |
| Lean trees | `cargo tree -p gpui-starter --no-default-features` and `cargo tree -p gpui-starter` (`just tree-minimal`, `just tree-standard`); banned dependencies are listed in [docs/demo-matrix.md](docs/demo-matrix.md) |
| Wasm, starter | `just wasm-check` (minimal and standard, `wasm32-unknown-unknown`) |
| Wasm, showcase | `just wasm-check-showcase` (`--features full`) |
| Generator | `cargo check --manifest-path tools/create-gpui-starter/Cargo.toml -p create-gpui-starter` (`just gen-check`), then the same with `--features tui`; `cargo test` on the same manifest (`just gen-test`), then the same with `--features tui` |
| Demo wrappers | `cargo check -p gpui-starter-full`, then in a separate invocation `cargo check -p gpui-starter-simple`, when present (CI `Check (demo)`) |

`just fmt` is write-mode formatting (`cargo sort-derives`, per-package
`cargo fmt`, `taplo fmt`, `rumdl fmt .`), not a check. `just check` runs the
standard check for the root package plus the three workspace crates, each
as its own invocation. `just clippy` and `just test` are the per-package
gates in the table above.

CI has 10 standing jobs plus `Check (minimal)` and `Check (demo)`; their
commands are scoped per package and feature in
`.github/workflows/ci.yml`. The generator, generated-project, and nightly
rows live in `.github/workflows/generated.yml`. Release builds ship the
root `gpui-starter` package with default features and keep the same binary
name, app id, scheme, and 18 assets; see [docs/releasing.md](docs/releasing.md).

## Code style

- Run `just fmt` before committing. All formatting decisions go through
  rustfmt.
- Run the per-package `clippy` gate above and fix every warning. CI runs
  clippy with `-D warnings` and rejects anything less.
- Match the existing patterns in the codebase. Look at nearby files for
  conventions on imports, module structure, error handling, and naming.
- No new Rust tests and no new Rust comments in module or wiring changes.
  Put the reason in the commit message instead. Existing code keeps the
  AGENTS.md comment rule: one or two lines, a non-obvious constraint only,
  never a diff explanation.

## Module workflow

`modules.toml` is the manifest. It lists every module's files, Cargo
feature, tier (`core`, `standard`, `supported`, `experimental`), deps,
required modules, pages, commands, locales, and assets.
The full table is in [docs/features.md](docs/features.md).

The root wiring is cfg-driven, not generated:

- `src/shell/page.rs` has one per-page feature arm and one `Page::all` entry.
- `src/shell/root/app_root/state.rs` has one per-page `create_page` arm.
- `src/features/pages/mod.rs`, `src/services/mod.rs`, and `src/lib.rs` gate
  the module and its services on the same feature.

When a module, page, command, dep, or locale key changes:

1. Edit `modules.toml`, the module code, and the matching cfg arm.
2. Add the per-page feature to `Cargo.toml`.
3. Run the root checks for the selections that include the module and test a
   generated project with `create-gpui-starter add <module>`.

The generator (`tools/create-gpui-starter`, binary
`create-gpui-starter`) embeds the root source and `modules.toml` and
omits files claimed only by unselected modules in generated projects.
For the current root source it copies the cfg-driven wiring files as-is
(selection rides on synthesized Cargo features) and copies `modules.toml`
verbatim; pruned wiring rendering is the fallback for non-cfg sources. `demo/full` and `demo/simple` are thin wrappers over the root lib,
root workspace members excluded from the default build; page code stays
in the root package.

## Commit Messages

Use [Conventional Commits](https://www.conventionalcommits.org/):

```
feat: add user preference for default locale
fix: resolve crash when sidebar is toggled rapidly
docs: update CONTRIBUTING.md with theme guide
refactor: extract notification logic into its own module
chore: bump gpui-component dependency
```

Keep the subject line under 72 characters. Use the body for anything that
needs explanation beyond the diff.

## How to Add Things

### New Page / Module

1. Add the module row to `modules.toml`: id, label, feature, tier, order,
   files, deps, requires, platforms, page row (variant, host, title,
   title key,
   icon, constructor), commands, locales, and assets.
   Every module needs a feature; every page row needs a variant and a host; hosts and locale keys must
   be unique across modules.
2. Implement the page in `src/features/pages/` using the patterns in
   existing pages such as `home.rs` or `settings/mod.rs`. Core pages are
   locked; `standard`, `supported`, and `experimental` pages are
   addable and removable.
3. Add the feature to `Cargo.toml`, gate the module/service imports, and add
   the page arm to `page.rs`, `state.rs`, and `features/pages/mod.rs`.
4. Run the per-package gates for the selections that include the module:
   `just check-minimal` if it is core, `just check-standard` or
   `just check-full` otherwise. For a generated project, verify with
   `create-gpui-starter add <module>` on a minimal project.

### New Command

1. Add the command id to the module's `commands` list in `modules.toml`.
2. Handle it in the existing command dispatch (`ExecuteCommand` in
   `src/app/init.rs`). Bind an in-app shortcut with `KeyBinding` there
   (shared keystroke constants live in `src/app/keys.rs`), or an OS-global
   hotkey in `src/platform/input/shortcuts.rs`.

### New Theme

1. Create a JSON file in `themes/` (e.g. `themes/my-theme.json`).
2. Follow the structure of an existing theme file like `themes/gruvbox.json`
   or `themes/tokyonight.json`.
3. The theme will be selectable by its JSON `"name"` field from the app-menu Theme submenu (in dev checkouts the watcher reloads `themes/`; shipped and wasm builds use the embedded set).

### New Locale

1. Add a `locales/<code>.yml` file mirroring the keys of `locales/en.yml`
   (e.g. `locales/fr.yml`). The crate-root `rust_i18n::i18n!` macro in
   `src/lib.rs` embeds every file under `locales/` at compile time; there
   is no locale registry to edit.
2. Add the locale constant in `src/app/locale.rs` (alongside `LOCALE_EN`,
   `LOCALE_ZH_CN`), add it to `KNOWN_LOCALES` in
   `src/state/config_validation.rs`, and extend the locale check in
   `AppConfig::normalized()` (`src/state/config_store.rs`); unknown
   locales are reset to English on load.
3. Add the locale to the language menus; the settings and home pages
   enumerate the supported locales explicitly.
4. Root builds ship `en` and `zh-CN`. Generated minimal projects ship
   `en` only; `zh-CN` is the optional `locale-zh` module. Module locale
   keys are owned once in `modules.toml`; duplicates are an error.

## Pull Request Process

1. **Fork** the repository and create a branch from `master`:
   ```sh
   git checkout -b feat/my-feature
   ```
2. **Commit** your changes with a conventional commit message.
3. **Push** to your fork and open a pull request against `master`.
4. Ensure the per-package gates above pass locally before pushing. If you
   touched `modules.toml`, include the matching cfg arms and a clean
   generated-project check.
5. Describe what the PR does and why in the description. Link any related issues.

Maintainers will review and merge. Small, focused PRs are easier to review
and land faster.

## Testing

Tests are scoped per package in CI; a full workspace test build is not a
gate. Locally:

```sh
just test                  # -p gpui-starter --all-features, then gpui-auth/collab crates
just gen-test              # generator tests
just wasm-check            # starter wasm gate
just wasm-check-showcase   # showcase wasm gate
```

Do not add new Rust tests in module or wiring changes (see Code style).
Existing tests keep their layout: cross-crate tests in `tests/` and unit
tests next to the code under test. The scoped CI lanes are `Test (Linux)`,
`Test (lib, Windows)`, and `Test (lib, macOS)` in `ci.yml`, plus the
generator and generated-project rows in `generated.yml`.

## Architecture

For the module table and feature selections, see
[docs/features.md](docs/features.md) and [docs/demo-matrix.md](docs/demo-matrix.md).
For a high-level overview of the codebase structure, modules, and data
flow, see [docs/gpui-architecture.md](docs/gpui-architecture.md).