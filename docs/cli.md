# CLI and workflow reference

This page covers the `create-gpui-starter` generator CLI and the root `justfile` recipes. Module and preset definitions are in [features.md](features.md). Release steps are in [releasing.md](releasing.md), and the generator's own readme is at [tools/create-gpui-starter/README.md](../tools/create-gpui-starter/README.md).

## create-gpui-starter

### Install and run

Install from git. The other install methods are in [releasing.md](releasing.md#the-generator-cli) and need a published CLI release.

```sh
cargo install --git https://github.com/freeoxide/gpui-starter create-gpui-starter --locked
```

Or run it from the repo root without installing:

```sh
cargo run --manifest-path tools/create-gpui-starter/Cargo.toml -p create-gpui-starter -- <command>
```

The generator is a separate Cargo workspace, so its dependencies stay out of the root lockfile. The `tui` feature is off by default. Build with `--features tui` to get the interactive wizard.
### Subcommands

| Command | Purpose | Writes files |
|---|---|---|
| `new <name>` | Create a generated project | Yes |
| `add <module>...` | Add modules to a project | Yes |
| `remove <module>...` | Remove modules from a project | Yes |
| `list` | List modules and whether they are selected | No |
| `status` | Report project state and tracked file problems | No |
| `regen` | Re-resolve the stored module selection against the current source | Yes |
| `wizard [name]` | Interactive terminal picker. `tui` is an alias. | Yes, on apply |

#### `new <name>`

The preset defaults to `standard`. The target directory is `./<slug>` unless `--project DIR` is given. `--features a,b` adds modules at creation time.

The slug is the lowercased name, with each run of other characters replaced by `-`. The crate name is the slug, or `app-<slug>` when the slug starts with a digit. Reserved Windows device names get an `-app` suffix. The app id is `com.create-gpui-starter.<slug>`.

`new` refuses a non-empty target directory and an existing generated project. Both exit 2, as does a missing `<name>`.

#### `add <module>...`

Accepts module ids or Cargo feature names, as positional arguments or through `--features`. Dependencies in `requires` are resolved and added too. Unknown modules exit 2. Adding a module that is already present does nothing.

Two modules vendor code into the project:

- `add collab-canvas` copies `demo/collab-protocol` and `demo/collab-server`, and adds a `collab-server` recipe to the generated `justfile`. The server binds `127.0.0.1` by default. Set `COLLAB_HOST=0.0.0.0` to listen on other interfaces. It has no authentication, so exposing it makes the relay reachable by anyone who can connect.
- `auth-core` copies `crates/gpui-auth`.

#### `remove <module>...`

Core-tier modules exit 2. A module that a remaining module requires also exits 2, unless `--with-dependents` is passed. Removing a module deletes its files. Its migration versions are recorded in `migration_tombstones` in the state file. Removing a module that is not installed does nothing.

#### `list`

Read-only. Lists all 41 modules, sorted by the manifest `order` field and then `id`. Each line shows the id, tier, `selected` or `available`, the `requested` and `experimental` markers, and the label. Supported modules appear with the tier `addable`. `modules.toml` and [features.md](features.md) call the same tier `supported`.

With `--project`, `list` needs `.create-gpui-starter.json` in that directory and exits 2 without it. Without `--project` outside a generated project, every module shows as `available`.

#### `status`

Read-only. Reads `.create-gpui-starter.json` directly, without loading `modules.toml` or using `--source`. It reports the project metadata, the requested and resolved modules, migration tombstones, tracked files that are modified, missing, symlinked, not regular files, or unreadable, and any pending transaction. It reports a pending transaction but does not recover it.

#### `regen`

Takes no positional arguments. Re-resolves the stored `requested_modules` against the current manifest and source, so a project picks up upstream changes. It does nothing when nothing has changed.

#### `wizard [name]`

Opens the terminal picker. The wizard also starts with `--tui` or `--wizard`, or with no arguments on a terminal when built with `--features tui`. Without the `tui` feature it exits 2.

If `.create-gpui-starter.json` exists in `--project` (or the current directory), the wizard changes that project. Otherwise it creates a project at `--project` or `./<slug>`. `--features` pre-selects modules in both modes.

Keys: `Up` and `Down` move, `Space` toggles a row (core rows are locked), and `Enter` applies. `q`, `Esc`, or `Ctrl+C` quits with exit 0. Enter is the confirmation, so the wizard does not ask again.

A module that another selected module requires is added back on apply, even if you unchecked it. A stored id that is no longer in the manifest is dropped from the selection.

### Flags

| Flag | Values | Notes |
|---|---|---|
| `--preset` | `minimal`, `standard` (alias `default`), `full` (alias `all`) | Case-sensitive. `new` and `wizard` only. Last one wins. |
| `--features` | Module ids or feature names | Repeatable and comma-separated. Aliases: `--feature`, `--modules`. Accepted by `new`, `add`, `remove`, and `wizard`. |
| `--project` | `DIR` | Project or target directory. Last one wins. |
| `--source` | `PATH` | A source directory or a `modules.toml` file. Rejected by `status`. See [Source resolution](#source-resolution). |
| `--dry-run` | | Print the plan and write nothing. Rejected by `list` and `status`. |
| `--yes`, `-y` | | Skip the confirmation prompt. Rejected by `list` and `status`. |
| `--force` | | Skip the tracked-file check for files the plan would write or delete. Rejected by `list` and `status`. |
| `--with-dependents` | | `remove` only. Also removes modules that require a removed module. |
| `--json` | | Machine-readable output. See [JSON output](#json-output). |
| `--tui`, `--wizard` | | Open the wizard. Overrides any subcommand. |
| `--help`, `-h`, `help` | | Print usage and exit 0. |

Flags can appear before, between, or after the command and its arguments. `--flag=value` works for any flag that takes a value. Boolean flags reject `=value`. A value passed as a separate argument cannot start with `--`; use `--flag=value` for those.

### Confirmation and dry runs

`new`, `add`, `remove`, `regen`, and wizard apply print `Apply? [y/N]` on stderr before writing. The prompt is skipped with `--yes`, with `--dry-run`, or when the plan is a no-op. Only `y` or `yes` applies the plan. Wizard apply has no extra prompt, because Enter already confirmed it.

Without `--yes`, non-interactive stdin exits 2, except for dry-run and no-op plans. With `--json`, a mutating plan that is not a no-op needs `--yes` or `--dry-run`.

`--dry-run` skips recovery of a pending transaction, so it plans against the tree as it is on disk.

### JSON output

- Mutating commands: `action`, `project`, `preset`, `added`, `removed`, `requested`, `resolved`, `tombstones`, `files_written`, `files_deleted`, `warnings`, `pending_transaction`, `dry_run`. The file counts are planned counts, including for dry runs. `dry_run` is `true` only for dry-run plans.
- `list --json`: `project`, `preset`, and `modules[]`. Each module has `id`, `label`, `tier`, `feature`, `experimental`, `selected`, `requested`, `requires`, and `conflicts`.
- `status --json`: `project`, `name`, `slug`, `crate_name`, `app_id`, `preset`, `requested`, `resolved`, `tombstones`, `modified`, and `pending_transaction`.
- Wizard quit: `{"action":"wizard","applied":false,"quit":true}`.

### Presets

| Preset | Requested | Resolved | Pages |
|---|---|---|---|
| `minimal` | 5 core-tier modules | 5 | 4 |
| `standard` | 15 core and standard-tier modules | 16 (`sign-in` pulls in `auth-social`) | 9 |
| `full` | All 41 modules | 41 | 25 |

Three modules have a Cargo feature name that differs from the module id. Both spellings work in every command that takes a module:

- `query-playground` uses `query`
- `query-devtools-v2` uses `query-devtools`
- `telemetry-otlp` uses `otlp`

The full module table is in [features.md](features.md).

### Exit codes

| Code | Meaning |
|---|---|
| 0 | Success, including no-op plans, `--dry-run`, `--help`, and wizard quit. |
| 1 | I/O failure while writing, staging, backing up, renaming, or deleting files, or while setting up or reading the terminal. |
| 2 | Usage error or resolution refusal. Covers bad flags or arguments, an unknown preset or module, removing a core module, unresolved dependents, a non-empty `new` target, an existing project as a `new` target, a declined or unanswerable prompt, `--json` without `--yes` or `--dry-run`, `wizard` without the `tui` feature, and manifest, state, or journal parse errors. |
| 3 | A tracked file that the plan would write or delete was modified, is missing, is a symlink, is not a regular file, or is unreadable, and `--force` was not passed. |

### State file and recovery

The state file is `.create-gpui-starter.json` in the project root. It has schema version 1 and contains no timestamps. It records each generated file with its SHA-256 hash and owner. `Cargo.lock` is owned by the user: the generator writes it only when it is absent and does not track it.

Before a plan writes or deletes a tracked file, the generator checks that file's hash. A mismatch blocks the plan with exit 3. `--force` skips the check. It writes only the files in the plan and never deletes untracked files.

A mutating command holds a project lock, `.create-gpui-starter.lock`. On Unix, a lock left by a dead process is broken automatically. Changes are staged in `<project>.create-gpui-starter-staging/`, and a journal, `.create-gpui-starter.journal.json`, records the backups. A failed apply rolls back from the journal. An interrupted apply is recovered on the next `add`, `remove`, `regen`, or `wizard` run, or on the next `new` for the same directory.

If rollback fails, the journal stays on disk and the error says what failed. Fix the cause and retry, or delete the journal and staging directory by hand.

### Source resolution

The generator uses the first of these that applies:

1. `--source PATH`: a directory that contains `modules.toml`, or the `modules.toml` file itself.
2. The nearest ancestor of the current directory that contains `modules.toml` and `src/`, and no `.create-gpui-starter.json`.
3. The source embedded in the binary.

The generator never fetches sources over the network. It rejects symlinks below the source root.

### Examples

Create a standard project in `./my-app`:

```sh
create-gpui-starter new my-app --preset standard --yes
```

Preview adding two modules, then apply the same plan. `canvas-showcase` pulls in `canvas`:

```sh
create-gpui-starter add music canvas-showcase --project my-app --dry-run --json
create-gpui-starter add music canvas-showcase --project my-app --yes
```

Remove `canvas` and every module that requires it:

```sh
create-gpui-starter remove canvas --project my-app --with-dependents --yes
```

Regenerate after upstream changes. Add `--force` to overwrite edited generator-owned files:

```sh
create-gpui-starter regen --project my-app --yes
create-gpui-starter regen --project my-app --force --yes
```

Open the wizard for an existing project:

```sh
cargo run --manifest-path tools/create-gpui-starter/Cargo.toml -p create-gpui-starter --features tui -- wizard --project my-app
```

## justfile recipes

Run `just` with no arguments to list recipes. The `justfile` defines 43 recipes. It pins `nightly := "nightly-2026-10-31"` for the wasm recipes. Native recipes use the ambient toolchain. For setup, see the [README](../README.md).

### 1. Run

| Recipe | What it does |
|---|---|
| `default` | Lists recipes with `just --list`. |
| `mac *args=''` | Runs `./scripts/run-macos-dev-app.sh`. The script ignores extra arguments. |
| `collab-server` | Runs the socket.io relay for the Shared Canvas page from `demo/collab-server`. |
| `demo-full` | Runs `cargo run -p gpui-starter-full`. |
| `demo-simple` | Runs `cargo run -p gpui-starter-simple`. |
| `demo-wasm` | Builds the showcase with `./wasm/build.sh --features full` and serves it at `http://127.0.0.1:8642/`. |

### 2. Format, check, lint, and trees

| Recipe | What it does |
|---|---|
| `fmt` | Formats in write mode, not as a check. Runs `cargo sort-derives`, `cargo fmt` for the six root packages (`gpui-starter`, `gpui-auth`, `collab-protocol`, `collab-server`, `gpui-starter-full`, `gpui-starter-simple`), the generator when present, `taplo fmt`, and `rumdl fmt .`. |
| `check` | `cargo check` for `gpui-starter` (standard), then `gpui-auth`, `collab-protocol`, and `collab-server`. |
| `check-minimal` | `cargo check -p gpui-starter --no-default-features` |
| `check-standard` | `cargo check -p gpui-starter` |
| `check-full` | `cargo check -p gpui-starter --all-features` |
| `clippy` | `cargo clippy` with `-D warnings` for the same four packages as `check`. |
| `tree-minimal` | Prints `cargo tree -p gpui-starter --no-default-features`. |
| `tree-standard` | Prints `cargo tree -p gpui-starter`. |

`check` and `clippy` run one package per invocation. A shared run would let feature unification hide a missing dependency. The `tree-*` recipes only print. CI's `Check (minimal)` job enforces the banned crate lists in [demo-matrix.md](demo-matrix.md).

### 3. Tests and publish

| Recipe | What it does |
|---|---|
| `test` | `cargo test` per package, with the same four packages as `check`. |
| `perf` | Runs the `#[ignore]`d `infinite_canvas::perf` budget test. It is outside the default gates because loaded runners fail it on timing. |
| `test-publish` | Runs `cargo publish --workspace --dry-run --allow-dirty`. CI does not run it. |

### 4. Wasm

| Recipe | What it does |
|---|---|
| `wasm-check` | Checks the minimal and standard selections for `wasm32-unknown-unknown` with the pinned nightly. |
| `wasm-check-showcase` | Checks `--features full` for `wasm32-unknown-unknown`. The `full` feature does not include `otlp`. |
| `wasm-build` | Builds the showcase with `--features full` for wasm-bindgen post-processing. |
| `wasm-release` | Runs `./wasm/build.sh --release`, then `node wasm/precompress.mjs`. The release build can take 30 to 60 minutes. |
| `wasm-serve` | Runs `./wasm/build.sh` and `./wasm/serve.sh` at `http://127.0.0.1:8642/` with the COOP and COEP headers. Stop with Ctrl-C. |

### 5. Generator

| Recipe | What it does |
|---|---|
| `gen-check` | Runs `cargo check` in the generator workspace, without and then with `--features tui`. |
| `gen-test` | Runs `cargo test` in the generator workspace, without and then with `--features tui`. |

### 6. TLA+, docs and notices

| Recipe | What it does |
|---|---|
| `tla-audit` | Runs `./scripts/tla-audit.sh`: the catalog drift check, TLC on `StarterModules` with the native and wasm configs, and TLC on `ModuleCatalog`. |
| `tla-mutants` | Runs `./scripts/tla-mutants.sh`. It applies 11 mutations to the `StarterModules` spec and fails if TLC accepts any of them. |
| `tla-catalog` | Regenerates `docs/tla/ModuleCatalog.tla` and `docs/tla/ModuleCatalog.cfg`. |
| `tla-catalog-check` | Runs the same generator with `--check`, and fails on drift. |
| `docs-check` | Runs `python3 scripts/check-docs.py`, which fails on broken links and missing paths in the docs. |
| `notices` | Regenerates `THIRD-PARTY-NOTICES` with `./scripts/notices.sh`. Requires `cargo-about 0.9.3`: `cargo install cargo-about --version 0.9.3 --locked`. |

`tla-audit` and `tla-mutants` need Java and `python3`. They download `tla2tools.jar` with `curl` only when `target/tla2tools.jar` is missing.

`StarterModules` models add, remove, and regen on an existing project, using four abstract modules. It does not model `new`, presets, the wizard, the journal, or the cfg-driven copy mode. `ModuleCatalog` is a one-state check of the generated manifest tables.

### 7. gpui-query source

The `gpui-query` entry in the `[patch.crates-io]` table of `Cargo.toml` selects where `gpui-query` comes from.

| Recipe | What it does |
|---|---|
| `gpui-query-local` | Points the patch at a local checkout. Set `GPUI_QUERY_PATH` to choose the checkout. |
| `gpui-query-cratesio` | Points the patch back at the pinned git rev. Run it before committing. |
| `gpui-query-status` | Shows which source is active. |

### 8. Local packaging

| Recipe | What it does | Prerequisites |
|---|---|---|
| `deb` | Builds the `.deb` with `./scripts/build-deb.sh`. | `cargo-deb`, `patchelf`. `GPUI_UPDATE_MANIFEST_URL` must be unset. |
| `rpm` | Builds the `.rpm` with `./scripts/build-rpm.sh`. | `cargo-generate-rpm`, `patchelf`. `GPUI_UPDATE_MANIFEST_URL` must be unset. |
| `appimage` | Builds the AppImage with `./scripts/build-appimage.sh`. | `patchelf`, `curl`, `file`, `desktop-file-utils`, `zsync`. `GPUI_UPDATE_MANIFEST_URL` must be set. |
| `flatpak` | Builds the local `.flatpak` bundle with `./scripts/build-flatpak.sh`. | `flatpak`, `flatpak-builder`, `flatpak-cargo-generator`. `GPUI_UPDATE_MANIFEST_URL` must be unset. |
| `win-portable` | Builds the portable `.exe` and `.zip` with `./scripts/build-windows-portable.sh`. | Git Bash on Windows. `GPUI_UPDATE_MANIFEST_URL` must be set. |
| `win-installer` | Builds the Inno Setup installer with `./scripts/build-windows-installer.sh`. | Run `win-portable` first. `ISCC` must be on `PATH`. |

### 9. Release operations

These recipes target the fork `hmziqagent/gpui-starter` through the `fork` remote. The process is in [releasing.md](releasing.md).

| Recipe | What it does |
|---|---|
| `force-release version=latest-version` | Moves the `vX.Y.Z` tag to HEAD, then deletes and re-pushes it to `fork` to fire the Release workflow. A tag marks a commit, so commit first. |
| `dispatch-release version=latest-version ref='feat/linux-infra'` | Runs `release.yml` with `workflow_dispatch` on `ref`, without moving a tag. The run builds the artifacts but does not publish them. |
| `watch-release runid=''` | Watches the newest Release run, or `runid`, to completion. Exits non-zero if the run fails. |
| `release-runs limit='8'` | Lists recent Release runs. |

`dispatch-release`, `watch-release`, and `release-runs` need the `gh` CLI. `force-release` uses `git`. Only `force-release` ends in a published release, and it updates an existing one in place.

## CI

CI runs `cargo check`, `clippy`, `test`, and `wasm-check` with `--locked`. Its `Check (minimal)` job runs the lean tree gates. Its `Check (demo)` job checks `demo/full` and `demo/simple` when they are present. The generator's checks run in `.github/workflows/generated.yml`, and the TLA+ checks run in `.github/workflows/tla.yml`.
