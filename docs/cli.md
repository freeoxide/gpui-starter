# Generator CLI reference

Every `gpui-starter` command, flag and exit code. Module definitions are in [features.md](features.md). To change the generator itself, read [tools/cli/README.md](../tools/cli/README.md).

## Commands

### Install and run

| Method | Install | Update |
|---|---|---|
| cargo-binstall | `cargo binstall gpui-starter` | Same command |
| cargo, from source | `cargo install gpui-starter --locked` | Same command, with the same features |
| npm | `npx gpui-starter@latest new my-app` | `@latest` fetches the newest release |
| macOS and Linux | `curl -fsSL https://gpui-starter.freeoxide.com/install.sh \| sh` | Run the script again |
| Windows (PowerShell) | `irm https://gpui-starter.freeoxide.com/install.ps1 \| iex` | Run the script again |

Every method except `cargo install` uses a prebuilt binary, which needs no Rust to install and includes the wizard. A generated project needs Rust to build. `npx` runs the CLI without putting `gpui-starter` on your `PATH`; run other commands as `npx gpui-starter@latest <command>`.

Or run it from the repo root without installing:

```sh
cargo run --manifest-path tools/cli/Cargo.toml -p gpui-starter -- <command>
```

The generator is a separate Cargo workspace, so its dependencies stay out of the root lockfile. The `tui` feature, which holds the interactive wizard, is off by default. Source builds need `--features tui` to get it.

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

The slug is the lowercased name, with each run of other characters replaced by `-`. The crate name is the slug, or `app-<slug>` when the slug starts with a digit. Reserved Windows device names get an `-app` suffix. The app id is `com.gpui-starter.<slug>`.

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

With `--project`, `list` needs `.gpui-starter.json` in that directory and exits 2 without it. Without `--project` outside a generated project, every module shows as `available`.

#### `status`

Read-only. Reads `.gpui-starter.json` directly, without loading `modules.toml` or using `--source`. It reports the project metadata, the requested and resolved modules, migration tombstones, tracked files that are modified, missing, symlinked, not regular files, or unreadable, and any pending transaction. It reports a pending transaction but does not recover it.

#### `regen`

Takes no positional arguments. Re-resolves the stored `requested_modules` against the current manifest and source, so a project picks up upstream changes. It does nothing when nothing has changed.

#### `wizard [name]`

Opens the terminal picker. The wizard also starts with `--tui` or `--wizard`, or with no arguments on a terminal when built with `--features tui`. Without the `tui` feature it exits 2.

If `.gpui-starter.json` exists in `--project` (or the current directory), the wizard changes that project. Otherwise it creates a project at `--project` or `./<slug>`. `--features` pre-selects modules in both modes.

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
| `--version`, `-V` | | Print the version and exit 0. |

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

The state file is `.gpui-starter.json` in the project root. It has schema version 1 and contains no timestamps. It records each generated file with its SHA-256 hash and owner. `Cargo.lock` is owned by the user: the generator writes it only when it is absent and does not track it.

Before a plan writes or deletes a tracked file, the generator checks that file's hash. A mismatch blocks the plan with exit 3. `--force` skips the check. It writes only the files in the plan and never deletes untracked files.

A mutating command holds a project lock, `.gpui-starter.lock`. On Unix, a lock left by a dead process is broken automatically. Changes are staged in `<project>.gpui-starter-staging/`, and a journal, `.gpui-starter.journal.json`, records the backups. A failed apply rolls back from the journal. An interrupted apply is recovered on the next `add`, `remove`, `regen`, or `wizard` run, or on the next `new` for the same directory.

If rollback fails, the journal stays on disk and the error says what failed. Fix the cause and retry, or delete the journal and staging directory by hand.

### Source resolution

The generator uses the first of these that applies:

1. `--source PATH`: a directory that contains `modules.toml`, or the `modules.toml` file itself.
2. The nearest ancestor of the current directory that contains `modules.toml` and `src/`, and no `.gpui-starter.json`.
3. The source embedded in the binary.

The generator never fetches sources over the network. It rejects symlinks below the source root.

### Examples

Create a standard project in `./my-app`:

```sh
gpui-starter new my-app --preset standard --yes
```

Preview adding two modules, then apply the same plan. `canvas-showcase` pulls in `canvas`:

```sh
gpui-starter add music canvas-showcase --project my-app --dry-run --json
gpui-starter add music canvas-showcase --project my-app --yes
```

Remove `canvas` and every module that requires it:

```sh
gpui-starter remove canvas --project my-app --with-dependents --yes
```

Regenerate after upstream changes. Add `--force` to overwrite edited generator-owned files:

```sh
gpui-starter regen --project my-app --yes
gpui-starter regen --project my-app --force --yes
```

Open the wizard for an existing project:

```sh
cargo run --manifest-path tools/cli/Cargo.toml -p gpui-starter --features tui -- wizard --project my-app
```
