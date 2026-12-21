# CLI and workflow reference

This page covers the `create-gpui-starter` scaffold CLI and the root `justfile` recipes used for local checks, builds, packaging, and releases. For the module and preset definitions behind the CLI, see [docs/features.md](features.md) and [docs/demo-matrix.md](demo-matrix.md). For release procedure, see [docs/releasing.md](releasing.md), and for the generator tool itself, see [tools/create-gpui-starter/README.md](../tools/create-gpui-starter/README.md).

## create-gpui-starter

### Invocation and build

Install it from git (it is not on crates.io):

```sh
cargo install --git https://github.com/freeoxide/gpui-starter create-gpui-starter --locked
```

Or run it from the repo root without installing:

```sh
cargo run --manifest-path tools/create-gpui-starter/Cargo.toml -p create-gpui-starter -- <command>
```

Or run it inside `tools/create-gpui-starter/` with:

```sh
cargo run -- <command>
```

The installed binary name is `create-gpui-starter`. The crate is a separate Cargo workspace from the starter: edition 2024 and `default = []`, so the optional `tui` feature is off by default. Build with `--features tui` to enable the interactive wizard. How it is released is in [releasing.md](releasing.md#the-generator-cli).

### Subcommands

| Command | Purpose | Mutating |
|---|---|---|
| `new <name>` | Create a new generated project | Yes |
| `add <module>...` | Add modules to an existing generated project | Yes |
| `remove <module>...` | Remove modules from an existing generated project | Yes |
| `list` | List modules and whether they are selected | No |
| `status` | Report project state and tracked file problems | No |
| `regen` | Re-resolve the stored module selection against the current source | Yes |
| `wizard [name]` | Interactive terminal picker; `tui` is an alias for `wizard` | Yes, on apply |

#### `new <name>`

Creates a project for `<name>`. The preset defaults to `standard`. The target directory defaults to `./<slug>` unless `--project DIR` is given. Extra modules can be added at creation time with `--features a,b`.

Name derivation: the slug is the lowercased name with runs of other characters collapsed to `-`. The crate name is the slug, or `app-<slug>` when the slug starts with a digit. Reserved Windows device names get an `-app` suffix. The app id is `com.create-gpui-starter.<slug>`.

`new` refuses a non-empty target directory and refuses a directory that is already a generated project. Both cases exit 2. Omitting `<name>` exits 2; use bare invocation (no command on a TTY) or `--tui` for the wizard.

#### `add <module>...`

Accepts module ids or Cargo feature names, as positionals and/or through `--features`. The requested set is resolved transitively through `requires`, so dependencies of the added modules are included. Adding a module that is already present is a no-op when nothing else would change. Unknown modules exit 2.

#### `remove <module>...`

Removing a core-tier module exits 2. Removing a module that a remaining module still requires exits 2 unless `--with-dependents` is passed. The resolved set is recomputed from the remaining requested set, so a module present only as a requirement drops out with its requirer unless it was also requested directly. Removing a module records its migration versions in `migration_tombstones` in the state file and deletes the module's own files with it; no migration files are retained in cfg-driven mode. In fallback (non-cfg) mode, a removed module's migration files (`migration.file` entries) stay on disk as `tombstone:<module>` entries and `render_migrations_rs` emits tombstone rows for them. Removing an absent non-core module is a no-op.

#### `list`

Read-only. Lists all 41 modules sorted by the manifest `order` field, then `id`, with `id`, `tier`, `selected` or `available`, the optional `requested` and `experimental` markers, and `label`.

If `--project` is passed explicitly, `list` requires `.create-gpui-starter.json` in that directory and exits 2 without it. If `--project` is omitted outside a generated project, all modules are listed as `available`.

#### `status`

Read-only. Reads `.create-gpui-starter.json` directly. It does not load `modules.toml` and does not use `--source`. It reports project metadata, the requested and resolved sets, migration tombstones, tracked files that are modified, missing, symlinked, non-file, or unreadable, and whether a pending transaction journal exists. It reports a pending journal without recovering it.

#### `regen`

Takes no positional arguments. `regen` re-resolves the stored `requested_modules` against the current manifest and source, so a project can pick up upstream changes. When nothing changes it is a no-op.

#### `wizard [name]`

`wizard` has the alias `tui`. It can also be reached with the `--tui` or `--wizard` flag, or by bare invocation with no arguments on a TTY when built with `--features tui`. Without the `tui` feature it exits 2.

The wizard opens an interactive terminal picker over the same transactional `Wizard`/`Plan` path as the other mutating commands. If `.create-gpui-starter.json` exists in `--project` (or cwd), it modifies that project. Otherwise it creates a new project at `--project` or `./<slug>` where the initial target slug derives from `[name]` (or the directory basename, falling back to `my-app`), and when applying without a positional `[name]`, the final project metadata derives from that initial name, slugified for the target directory (`my-app` only when no basename exists). A pending journal in the default directory (an interrupted `new --project .`) makes that directory the target after recovery, not a nested `./<slug>`. A stored requested id that no longer exists in the manifest is dropped from the wizard seed (it has no row to toggle) and from `requested` on apply; the headless commands still reject it.

Controls: `Up` and `Down` move, `Space` toggles a row (core rows are locked), `Enter` applies, and `q`, `Esc`, or `Ctrl+C` quits with exit 0.

Notes: `--tui` and `--wizard` override any subcommand. `--features` pre-seeds the wizard selection in both modes (new: preset plus extras; existing: stored requested plus extras). Unchecking a module that another selected module requires causes resolution to include that module again on apply.

### Flags

| Flag | Value or aliases | Notes |
|---|---|---|
| `--preset` | `minimal`, `standard` (alias `default`), or `full` (alias `all`) | Last occurrence wins; applies to `new` and `wizard` only |
| `--features` | `--feature`, `--modules` | Repeatable and comma-delimited; extra module ids or feature names; applies to `new`, `add`, and `remove`; for `wizard` it pre-seeds the TUI selection in both modes; rejected by `list`, `status`, and `regen` |
| `--project` | `DIR` | Project or target directory; last occurrence wins |
| `--source` | `PATH` | Local source directory or `modules.toml` file; last occurrence wins; rejected by `status` |
| `--dry-run` | No value | Print the plan without applying it; rejected by `list` and `status` |
| `--yes` | `-y` | Skip the confirmation prompt; rejected by `list` and `status` |
| `--force` | No value | Skip the tracked-file verification check (modified, missing, symlinked, non-file, or unreadable paths) for files this plan would write or delete; rejected by `list` and `status` |
| `--with-dependents` | No value | Applies to `remove` only; `remove` also removes modules that require a removed module |
| `--json` | No value | Machine-readable output; see the JSON section below |
| `--tui` | `--wizard` | Opens the wizard and overrides any subcommand |
| `--help` | `-h`, `help` | Print usage and exit 0 |

Parser rules: flags may appear before, between, or after the command and its positionals. `--flag=value` works for long flags. `--features` is repeatable and comma-delimited, with whitespace trimmed and empty entries dropped. `--preset`, `--project`, and `--source` are last-wins when repeated. Boolean flags reject inline `=value` (`--dry-run=false` is a usage error). A separate-arg flag value may not start with `--`; use `--flag=value` for such values. Flags inapplicable to the chosen command are rejected (for example `--preset` on `add`, `--source` on `status`), as are surplus positionals (`new` takes exactly one name, `wizard` at most one, `list`/`status`/`regen` none).

### Confirmation, `--dry-run`, and `--json`

The mutating commands are `new`, `add`, `remove`, `regen`, and wizard apply. They prompt `Apply? [y/N]` on stderr unless `--yes` or `-y` is passed, `--dry-run` is passed, or the plan is a no-op. Only `y` or `yes` at the prompt applies the plan; anything else cancels. Wizard apply is the exception: Enter in the picker is the confirmation, so no second prompt is shown (the wizard already requires a terminal).

Non-interactive stdin without `--yes` fails with exit 2, except for dry-run and no-op plans. With `--json`, a mutating command requires `--yes` or `--dry-run` (wizard apply excepted, per above). No-op plans under `--json` exit 0 immediately without either flag.

`--dry-run` prints the plan and writes nothing. It also skips pending transaction recovery before planning.

JSON output fields:

- Mutating plans: `action`, `project`, `preset`, `added`, `removed`, `requested`, `resolved`, `tombstones`, `files_written`, `files_deleted`, `warnings`, `pending_transaction`, `dry_run`. The `dry_run` field mirrors the `--dry-run` flag: `true` only for dry-run plans (including no-op plans under `--dry-run`), `false` otherwise, including no-op plans without `--dry-run`. `files_written` and `files_deleted` are planned counts, including for dry-run. `pending_transaction` is `true` only for a dry-run plan computed while a journal is pending (recovery skipped under `--dry-run`); it is `false` otherwise.
- `list --json`: `project`, `preset`, `modules[]`. Each module entry has `id`, `label`, `tier`, `feature`, `experimental`, `selected`, `requested`, `requires`, and `conflicts`.
- `status --json`: `project`, `name`, `slug`, `crate_name`, `app_id`, `preset`, `requested`, `resolved`, `tombstones`, `modified`, `pending_transaction`.
- Wizard quit with `--json`: `{"action":"wizard","applied":false,"quit":true}`.

### Presets and module selection

Presets are case-sensitive. The CLI default preset is `standard`. Supported modules print with tier `addable` in `list`, the wizard, and generated READMEs; `modules.toml` and `docs/features.md` call the same tier `supported`.

| Preset | Requested modules | Resolved modules | Pages |
|---|---|---|---|
| `minimal` | 5, all core-tier modules | 5 | 4 |
| `standard` (alias `default`) | 15, core and standard tier modules | 16, because `sign-in` pulls in `auth-social` | 9 |
| `full` (alias `all`) | 41, all modules | 41 | 25 |

Three modules have a Cargo feature name that differs from the module id: `query-playground` uses `query`, `query-devtools-v2` uses `query-devtools`, and `telemetry-otlp` uses `otlp`. Both spellings work in CLI commands such as `add` and `remove`.

`add collab-canvas` vendors `demo/collab-protocol` and `demo/collab-server` and adds a `collab-server` recipe to the generated `justfile`. That server binds `127.0.0.1` by default (set `COLLAB_HOST` to expose it) and has no authentication. `auth-core` vendors `crates/gpui-auth`.

See [docs/features.md](features.md) for the full 41-module table.

### Exit codes

| Code | Meaning | Triggers |
|---|---|---|
| 0 | Success | Normal completion, no-op plans, `--dry-run`, `--help`, and wizard quit |
| 1 | I/O failure | Filesystem I/O errors during write, staging, backup, journal read/write, rename, delete, or target-dir stat; terminal setup errors in the wizard; confirmation prompt read failures |
| 2 | Usage or resolution refusal | Invalid flags or arguments, missing flag values, no command (when not opening the TUI wizard on a TTY with `--features tui`), missing state file (except `list` without `--project`), unknown preset or module, core module removal, unresolved dependents without `--with-dependents`, non-empty `new` target or existing generated project as a `new` target, declining the confirmation prompt, non-TTY stdin without `--yes` when a prompt is needed (i.e., not dry-run or no-op), `--json` without `--yes` or `--dry-run` on mutating non-no-op plans (wizard apply excepted), `wizard` without the `tui` feature, source manifest read/missing errors or symlinks below the source root, and manifest/state/journal/locale parse errors (or missing `locales/en.yml`) |
| 3 | Blocked tracked file | A tracked generated file that the current plan would write or delete is modified, missing, symlinked, non-file, or unreadable, and `--force` was not passed |

### State file, ownership, and rollback

The state file is `.create-gpui-starter.json` in the project root. Schema version is `1`. Output is deterministic JSON with no timestamps. Fields are `schema`, `generator_version`, `name`, `slug`, `crate_name`, `app_id`, `preset`, `requested_modules`, `resolved_modules`, `files`, and `migration_tombstones`. The `files` map records each tracked path with `{sha256, owner}`.

File owners are `core`, `<module-id>`, `generated`, `vendored:<module>`, and `tombstone:<module>`. The `user` owner is used for `Cargo.lock`, which is written only if absent and is not tracked in `files`.

Hash checks normalize CRLF and CR line endings to LF before hashing, so a line-ending-only change is not a modification. Only paths the current plan would write or delete are checked during planning. Any mismatch blocks the plan with exit 3 unless `--force` is passed. With `--force` the check is skipped, the plan writes only its planned generator files, and untracked user files are not deleted because deletions come only from tracked paths.

Transaction lifecycle for a mutating apply. Apply first takes an exclusive project lock (`.create-gpui-starter.lock`, removed on completion; a stale lock from a dead process is broken automatically on Unix):

1. Pre-plan recovery of any pending journal on `add`, `remove`, and `regen`, and on `wizard` for an existing project, a `--project` target, or a default directory with a pending journal. `new` also recovers its target before the empty-directory check. Recovery is skipped under `--dry-run`; a dry-run plan computed with a journal pending reports `pending_transaction` and is planned against the unrecovered tree.
2. Render into the sibling staging directory `<project>.create-gpui-starter-staging/`.
3. Back up affected files and the state file.
4. Write `.create-gpui-starter.journal.json` with `phase: "applying"`.
5. Atomically rename staged files into place through a `<file>.create-gpui-starter-tmp` file in the target directory.
6. Delete removed files and prune empty parent directories.
7. Atomically write `.create-gpui-starter.json` last.
8. Mark the journal `committed`, then remove the journal and the staging directory.

Failures roll back in reverse order from the journal backups. An interrupted run is recovered automatically on the next `add`, `remove`, `regen`, or `wizard` run, and an interrupted `new` is recovered on retry (`new` recovers the target before checking it). If rollback itself fails, the journal is kept and the error names the failure; the target then needs manual attention (fix the cause and retry, or remove the journal and staging directory).

### Source resolution and environment

Source resolution order:

1. Explicit `--source PATH`. `PATH` is a local directory containing `modules.toml`, or a path to a `modules.toml` file itself.
2. The nearest ancestor of the current directory containing `modules.toml` and `src/`, with no `.create-gpui-starter.json`.
3. The compiled-in embedded source, included with `include_str!` and `include_dir!`.

There are no git URLs, archives, or network fetches. `FsSource` rejects symlinked entries below the source root. The embedded source exposes the collab crates under `demo/collab-protocol/` and `demo/collab-server/`, matching the manifest, so `collab-canvas` works from the embedded source as well as from a local repo source.

`create-gpui-starter` reads zero runtime environment variables.

Wiring note: when the source `src/shell/page.rs` contains `#[cfg(feature`, the generator copies the root cfg-driven wiring files and drives selection through synthesized Cargo features. Otherwise it renders pruned wiring files.

### Worked examples

Create a standard project. This creates `./my-app` with `.create-gpui-starter.json` in it:

```sh
create-gpui-starter new my-app --preset standard --yes
```

Preview adding modules as JSON. A dry run writes no files and prints the planned JSON with `"dry_run": true`. `canvas-showcase` pulls in `canvas` transitively. Apply the same plan by replacing `--dry-run` with `--yes`:

```sh
create-gpui-starter add music canvas-showcase --project my-app --dry-run --json
create-gpui-starter add music canvas-showcase --project my-app --yes
```

Remove a module together with its dependents. Removing `canvas` this way removes both `canvas` and `canvas-showcase`:

```sh
create-gpui-starter remove canvas --project my-app --with-dependents --yes
```

Regenerate after upstream updates. Pass `--force` to overwrite edited generator-owned files:

```sh
create-gpui-starter regen --project my-app --yes
create-gpui-starter regen --project my-app --force --yes
```

Open the interactive wizard for an existing project. The wizard requires the `tui` feature:

```sh
cargo run --manifest-path tools/create-gpui-starter/Cargo.toml -p create-gpui-starter --features tui -- wizard --project my-app
```

## justfile workflow cheat sheet

Run `just` with no arguments to list recipes. The recipe is `default`, and its body is `just --list`. The `justfile` defines 42 recipes. It pins `nightly := "nightly-2026-10-31"` for the wasm recipes. Native recipes use the ambient toolchain; set `rustup default nightly-2026-10-31` per the README when you want native recipes on the pinned toolchain.

### 1. Run and local dev

| Recipe | What it does |
|---|---|
| `default` | Lists recipes with `just --list` |
| `mac *args=''` | Runs `./scripts/run-macos-dev-app.sh` with `*args` passed through; the current script ignores extra args |
| `collab-server` | Runs `cargo run --manifest-path demo/collab-server/Cargo.toml -p collab-server` |
| `demo-full` | Runs `cargo run -p gpui-starter-full` |
| `demo-simple` | Runs `cargo run -p gpui-starter-simple` |
| `demo-wasm` | Runs `./wasm/build.sh --features full && ./wasm/serve.sh`; serves the showcase at `http://127.0.0.1:8642/` with COOP/COEP headers |

### 2. Format, check, lint, and tree inspection

| Recipe | What it does |
|---|---|
| `fmt` | Write-mode formatting, not a check: `cargo sort-derives`, per-package `cargo fmt` for the six root workspace packages, generator `cargo fmt` when `tools/create-gpui-starter/Cargo.toml` is present, `taplo fmt`, and `rumdl fmt .` |
| `check` | Per-package `cargo check` in separate invocations: `gpui-starter` at the standard selection, then `gpui-auth`, `collab-protocol`, and `collab-server` |
| `check-minimal` | `cargo check -p gpui-starter --no-default-features` |
| `check-standard` | `cargo check -p gpui-starter` |
| `check-full` | `cargo check -p gpui-starter --all-features` |
| `clippy` | Per-package `cargo clippy` with `-D warnings`: `gpui-starter --all-features`, then `gpui-auth`, `collab-protocol`, and `collab-server` |
| `tree-minimal` | Prints `cargo tree -p gpui-starter --no-default-features` |
| `tree-standard` | Prints `cargo tree -p gpui-starter` |

`check` and `clippy` run per package in separate invocations so feature unification cannot hide a missing dependency in another package. `tree-minimal` and `tree-standard` only print the tree locally. CI `Check (minimal)` enforces the banned crate lists in [docs/demo-matrix.md](demo-matrix.md).

### 3. Tests and publish dry-run

| Recipe | What it does |
|---|---|
| `test` | Per-package `cargo test`: `gpui-starter --all-features`, then `gpui-auth`, `collab-protocol`, and `collab-server` |
| `perf` | Runs the `#[ignore]`d `infinite_canvas::perf` budget test with `--ignored --nocapture` |
| `test-publish` | Runs `cargo publish --workspace --dry-run --allow-dirty`; not run in CI |

### 4. Wasm

| Recipe | What it does |
|---|---|
| `wasm-check` | Checks minimal and standard selections on `wasm32-unknown-unknown` with the pinned nightly |
| `wasm-check-showcase` | Checks `--features full` on `wasm32-unknown-unknown`; the `full` selection excludes native-only `otlp` |
| `wasm-build` | Builds the showcase on `wasm32-unknown-unknown` with `--features full` for wasm-bindgen post-processing |
| `wasm-release` | Runs `./wasm/build.sh --release` and then `node wasm/precompress.mjs` |
| `wasm-serve` | Runs `./wasm/build.sh && ./wasm/serve.sh`; serves at `http://127.0.0.1:8642/` with COOP/COEP headers |

The cargo wasm recipes source `scripts/wasm-cc-env.sh` and use `cargo +{{nightly}}`, where `nightly` is `nightly-2026-10-31`. `demo-wasm` in section 1 uses the same served address and headers through `wasm/serve.sh`.

### 5. Generator workspace

| Recipe | What it does |
|---|---|
| `gen-check` | Runs `cargo check --manifest-path tools/create-gpui-starter/Cargo.toml -p create-gpui-starter`, then the same with `--features tui` |
| `gen-test` | Runs `cargo test --manifest-path tools/create-gpui-starter/Cargo.toml -p create-gpui-starter`, then the same with `--features tui` |

These check and test the generator in its own workspace, separately from the root workspace.

### 6. TLA+ verification and notices

| Recipe | What it does |
|---|---|
| `tla-audit` | Runs `./scripts/tla-audit.sh`: catalog drift check, plus TLC over `docs/tla/StarterModules.tla` with the native and wasm configs, plus TLC over `docs/tla/ModuleCatalog.tla`; requires Java and `python3`; `curl` only when `target/tla2tools.jar` is absent |
| `tla-mutants` | Runs `./scripts/tla-mutants.sh`; checks 11 mutations against the TLA specs; requires Java and `python3`; `curl` only when `target/tla2tools.jar` is absent |
| `tla-catalog` | Regenerates `docs/tla/ModuleCatalog.tla` and `docs/tla/ModuleCatalog.cfg` with `python3 ./scripts/gen-tla-catalog.py` |
| `tla-catalog-check` | Runs the same generator with `--check` and fails on drift |
| `notices` | Regenerates `THIRD-PARTY-NOTICES` with `./scripts/notices.sh`; requires `cargo-about 0.9.3` |

Model scope: `StarterModules` covers existing-project add/remove/regen on four abstract modules. It does not model `new`, presets, the wizard cursor/selection, journal/staging/tmp files, or `generated`/`vendored:*`/`tombstone:*` file owners (collapsed into core/module owners), the cfg-driven copy mode, or OS-specific platforms beyond wasm-vs-native. `ModuleCatalog` is a static one-state check of generated manifest tables. See the limits list in `docs/plans/28-lean-starter-and-scaffold.md`.

### 7. `gpui-query` source toggle

| Recipe | What it does |
|---|---|
| `gpui-query-local` | Switches `gpui-query` to the local path checkout with `./scripts/toggle-gpui-query.sh local` |
| `gpui-query-cratesio` | Switches back to the pinned default git rev in `Cargo.toml` with `./scripts/toggle-gpui-query.sh cratesio`; run before committing |
| `gpui-query-status` | Shows whether `gpui-query` uses the local path or the default source |

### 8. Local packaging

| Recipe | What it does | Prerequisites |
|---|---|---|
| `deb` | Builds the `.deb` with `./scripts/build-deb.sh` | `cargo-deb`, `patchelf`, and `GPUI_UPDATE_MANIFEST_URL` must be unset |
| `rpm` | Builds the `.rpm` with `./scripts/build-rpm.sh` | `cargo-generate-rpm`, `patchelf`, and `GPUI_UPDATE_MANIFEST_URL` must be unset |
| `appimage` | Builds the AppImage with `./scripts/build-appimage.sh` | `GPUI_UPDATE_MANIFEST_URL`, `patchelf`, `curl`, `file`, `desktop-file-utils`, and `zsync` |
| `flatpak` | Builds the local `.flatpak` bundle with `./scripts/build-flatpak.sh` | `flatpak`, `flatpak-builder`, `flatpak-cargo-generator`, and `GPUI_UPDATE_MANIFEST_URL` must be unset |
| `win-portable` | Builds portable Windows artifacts with `./scripts/build-windows-portable.sh` | Windows host with Git Bash and `GPUI_UPDATE_MANIFEST_URL` |
| `win-installer` | Builds the Inno Setup installer with `./scripts/build-windows-installer.sh` | Run `win-portable` first; `ISCC` in PATH |

See [docs/releasing.md](releasing.md) for the release packaging procedure and asset rules.

### 9. Release operations

| Recipe | What it does |
|---|---|
| `force-release version=latest-version` | Moves the tag for `version` (default: latest tag) to HEAD, then deletes and re-pushes it to the `fork` remote to fire a tag-push release |
| `dispatch-release version=latest-version ref='feat/linux-infra'` | Fires `release.yml` through `workflow_dispatch` on `ref` for `version` without moving a tag; the published release is upserted |
| `watch-release runid=''` | Watches the most recent Release run, or `runid` when given, to completion and exits non-zero on failure |
| `release-runs limit='8'` | Lists recent Release runs with `gh run list` |

These recipes hardcode the fork `hmziqagent/gpui-starter`, the `fork` remote, and the `release.yml` workflow. `dispatch-release`, `watch-release`, and `release-runs` require the `gh` CLI; `force-release` uses `git` against the `fork` remote. `force-release` re-fires a release through a tag push. `dispatch-release` re-fires through `workflow_dispatch` and upserts the release. See [docs/releasing.md](releasing.md).

### What CI runs beyond `just`

CI adds `--locked` to the `check`, `clippy`, `test`, and `wasm-check` selections. CI also runs release-profile checks, enforces the lean tree banned-crate greps, and checks `demo/full` and `demo/simple` in `Check (demo)`. Beyond the root lanes, `.github/workflows/pr-builds.yml` builds PR artifacts, `.github/workflows/deploy-docs.yml` deploys the `web/` site, and `.github/workflows/cache-cleanup.yml` cleans caches. `.github/workflows/generated.yml` runs generator workspace checks, a `list --json` manifest check, and a generated-project matrix. `.github/workflows/tla.yml` runs the TLA+ catalog check, audit, and mutants. See [docs/demo-matrix.md](demo-matrix.md) and [AGENTS.md](../AGENTS.md). For changes between 0.2 and 0.3, see [docs/migration-0.2-to-0.3.md](migration-0.2-to-0.3.md).