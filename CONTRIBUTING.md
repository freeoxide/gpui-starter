# Contributing to GPUI Starter

Setup, quality gates, the module workflow, and the PR process. Comment and prose
rules are in [AGENTS.md](AGENTS.md).

## Development Setup

**Requirements**

- Rust toolchain `nightly-2026-10-31`, pinned. Do not use a floating `nightly`:
  upstream nightlies regress in gpui-pre-macros. The CI checks and the `justfile`
  pin this exact date.
- macOS, [Linux](#linux) (X11/Wayland), or [Windows](#windows) (MSVC).
- For the wasm target: `clang`, `jq`, and an archiver (`llvm-ar` or GNU `ar`).
  `scripts/wasm-cc-env.sh` wires them up.

**Toolchain note.** Builds end with a future-incompat warning for `proc-macro-error2`
2.0.1, which enters through `koruma-derive` 0.9.0. Do not patch this alone. Revisit when the nightly
pin moves or gpui-form and koruma leave 0.9.

**Install the pinned toolchain and build:**

```sh
rustup toolchain install nightly-2026-10-31
rustup default nightly-2026-10-31

git clone https://github.com/freeoxide/gpui-starter.git
cd gpui-starter
cargo run                              # standard starter, 9 pages
cargo run --no-default-features        # minimal starter, 4 core pages
cargo run --features full              # full showcase, 25 pages
```

**Demos** are root workspace members outside the default build
(`default-members = ["."]`). The **generator** is its own workspace.

```sh
just demo-full                         # demo/full, 25-page showcase
just demo-simple                       # demo/simple, minimal feature set
just demo-wasm                         # showcase in the browser harness
```

**macOS:** `just mac` builds the debug binary, wraps it in
`target/debug/GPUI Starter.app`, ad-hoc signs it, and runs it.

### Linux

On Debian and Ubuntu, `scripts/install-linux-deps.sh` installs the build packages.
It includes `libvulkan1`, the runtime loader: a release binary will not start without it.

`flake.nix` provides Nix builds. The repo does not ship `flake.lock`, so run
`nix flake lock` once to pin nixpkgs.

```sh
nix develop          # dev shell with Vulkan, Wayland, and XCB on LD_LIBRARY_PATH
nix build .#default  # release binary at result/bin/gpui-starter
```

### Windows

Install Visual Studio Build Tools with the C++ workload (`cl.exe`, `link.exe`) and
Git Bash. Run these from Git Bash:

```sh
scripts/windows-dev-env.sh --setup   # once, if the Windows SDK is missing and the shell is not elevated
. scripts/windows-dev-env.sh         # in every shell
cargo build && cargo run
```

`--setup` downloads the SDK and CRT with [xwin](https://github.com/Jake-Shadle/xwin).
The download is about 700 MB and goes next to the repo. Git Bash needs the script in
every shell because its `/usr/bin/link.exe` shadows MSVC's linker. PowerShell and cmd do not.

`scripts/windows-dev-env.sh --cargo-config` writes the settings to `.cargo/config.toml`
instead, and plain `cargo` commands then work in every shell. Git tracks that file, so
do not commit the change.

### Website

`web/` is an Astro site, independent of the desktop app. Use `bun` and `bunx` there, not `npm` or `npx`: `cd web && bun install && bun run dev`.
Its gates are `bun run lint`, `fmt:check`, `typecheck`, `build`, `brand:check`,
`i18n:check`, `doctor`, and `test`. CI runs them for pull requests that touch `web/`.
A push to `master` deploys the `gpui-starter` Cloudflare Worker. Boilerplate users can
delete `web/` and `.github/workflows/deploy-docs.yml`; the root build does not refer to either.

## Quality gates

Gates are per package. There is no `--workspace --all-features` gate: feature
unification hides missing dependencies, and it pulls the demo wrappers and
server crates into the root build.

Run the gates for each package you touched:

| Gate | Command |
|---|---|
| Root check, standard | `cargo check -p gpui-starter` (`just check-standard`) |
| Root check, minimal | `cargo check -p gpui-starter --no-default-features` (`just check-minimal`) |
| Root check, full | `cargo check -p gpui-starter --all-features` (`just check-full`) |
| Root clippy | `cargo clippy -p gpui-starter --all-features -- -D warnings` (`just clippy`) |
| Root tests | `cargo test -p gpui-starter --all-features` (`just test`) |
| Workspace crates | `cargo clippy` with `-D warnings` and `cargo test` for `gpui-auth`, `collab-protocol`, and `collab-server` (`just clippy`, `just test`) |
| Formatting | `cargo fmt -p gpui-starter -p gpui-auth -p collab-protocol -p collab-server -p gpui-starter-full -p gpui-starter-simple --check`, plus `--manifest-path` for `tools/cli` (see `.github/workflows/ci.yml`) |
| Lean trees | `cargo tree -p gpui-starter --no-default-features` and `cargo tree -p gpui-starter` (`just tree-minimal`, `just tree-standard`). The `Linux` job in `ci.yml` lists the banned crates. |
| Wasm, starter | `just wasm-check` (minimal and standard, `wasm32-unknown-unknown`) |
| Wasm, showcase | `just wasm-check-showcase` (`--features full`) |
| Generator | `just gen-check` and `just gen-test`, each with and without the default `tui` feature |
| Documentation | `just docs-check`: links and paths in the repo docs resolve. It does not read the website guides in `web/src/content/` |
| Demo wrappers | `cargo check -p gpui-starter-full`, then `cargo check -p gpui-starter-simple` in a separate invocation (CI `Linux`) |

`just fmt` is write-mode formatting, not a check. CI jobs (app checks, rolling
`latest` builds on `master`, generator checks, nightly matrix, and weekly cache
cleanup) are defined in `.github/workflows/ci.yml`. Release builds are described
in [docs/releasing.md](docs/releasing.md).

## Code style

- Run `just fmt` before committing. rustfmt decides formatting.
- Fix every warning from the per-package clippy gate. CI rejects any warning.
- Match nearby code for imports, module layout, error handling, and naming.
- Module and wiring changes add no new Rust tests or comments. Put the reason in
  the commit message.

## Module workflow

`modules.toml` is the manifest for every module: its files, Cargo feature, tier
(`core`, `standard`, `supported`, `experimental`), pages, commands, locales, and assets.
The tier definitions and module table are in [docs/features.md](docs/features.md).

The root wiring is cfg-driven and not generated:

- `src/shell/page.rs` has one enum variant per page, with no cfg gate, its title,
  host and icon arms, and a `Page::all` entry gated on the page's feature.
- `src/shell/root/app_root/state.rs` has one `create_page` arm per page.
- `src/features/pages/mod.rs`, `src/services/mod.rs`, and `src/lib.rs` gate the
  module and its services on the same feature.

When a module, page, command, dependency, or locale key changes:

1. Edit `modules.toml`, the module code, and the matching cfg arm.
2. Add the per-page feature to `Cargo.toml`.
3. Run the root checks for every selection that includes the module. Verify a
   generated project with `gpui-starter add <module>`.

The generator (`tools/cli`) embeds the root source and `modules.toml`.

## Commit Messages

Use [Conventional Commits](https://www.conventionalcommits.org/), with a subject
under 72 characters. The body explains why. The diff already shows what changed.

## How to Add Things

### New Page / Module

1. Add the module row to `modules.toml`. The generator rejects duplicate modules,
   features, page variants, page hosts, title keys, commands, and migration versions.
2. Implement the page in `src/features/pages/`, following `home.rs` or
   `settings/mod.rs`. Core pages are locked. `standard`, `supported`, and
   `experimental` pages can be added and removed.
3. Add the feature to `Cargo.toml`, gate the module and service imports, and add
   the page arm to `page.rs`, `state.rs`, and `features/pages/mod.rs`.
4. Run the gates for every selection that includes the module: `just check-minimal`
   for a core module, otherwise `just check-standard` or `just check-full`. Check a
   generated project with `gpui-starter add <module>` on a minimal project.

### New Command

1. Add the command id to the module's `commands` list in `modules.toml`.
2. In `src/services/commands.rs`, add a `CommandId` variant, an `availability` arm,
   a `REGISTRY` entry with its title and subtitle keys, and an `execute` arm. Add the
   keys to `locales/`. A command that needs code from a higher layer registers it
   with `commands::set_handler` in `src/app/init.rs`.
3. Bind in-app shortcuts in `src/app/init.rs` with `KeyBinding`, using the constants in `src/services/keys.rs`.
   OS-global hotkeys go in `src/platform/input/shortcuts.rs`.

### New Theme

1. Add `themes/<name>.json`. Follow an existing file such as
   `themes/gruvbox.json`.
2. The theme appears in the app-menu Theme submenu under its JSON `name`. In dev
   checkouts, a watcher on `themes/` reloads it. Shipped and wasm builds use the
   set embedded at compile time.

### New Locale

1. Add `locales/<code>.yml` with the keys of `locales/en.yml`. The
   `rust_i18n::i18n!` call in `src/lib.rs` embeds every file under `locales/`, so
   there is no locale registry to edit.
2. Add the constant to `src/foundation/identity.rs` next to `LOCALE_EN` and `LOCALE_ZH_CN`.
   Add it to `KNOWN_LOCALES` in `src/state/config_validation.rs` and to the check
   in `AppConfig::normalized()` (`src/state/config_store.rs`). Unknown locales
   reset to English on load.
3. Add the locale to the language menu in `src/shell/menus.rs` and to the
   first-run locale choices on the home page.
4. Root builds ship `en` and `zh-CN`. Generated minimal projects ship `en` only.
   `zh-CN` comes from the optional `locale-zh` module.

## Pull Request Process

1. **Fork** the repository and branch from `master`:
   ```sh
   git checkout -b feat/my-feature
   ```
2. **Commit** with a Conventional Commit message.
3. Run the per-package gates for the packages you touched. If you changed
   `modules.toml`, include the matching cfg arms and a clean generated-project check.
4. **Push** to your fork and open a pull request against `master`. Describe what
   the PR does and why, and link related issues.

## Testing

Tests are scoped per package in CI. A full workspace test build is not a gate.
Run `just test` and `just gen-test` locally. Existing tests keep their layout:
cross-crate tests in `tests/`, unit tests next to the code under test. CI lanes:
`Linux`, `Windows`, and `macOS` in `ci.yml`.

## Architecture

- [src/CONTEXT.md](src/CONTEXT.md): layers and import rules.
- [docs/architecture.md](docs/architecture.md): startup, data flow, and pinned dependencies.
- [docs/features.md](docs/features.md): module table and feature selections.
- [GPUI architecture](web/src/content/docs/architecture.md) and [performance](web/src/content/docs/performance.md): state ownership and rendering rules.
