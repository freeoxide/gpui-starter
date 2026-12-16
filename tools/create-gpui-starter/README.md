# create-gpui-starter

Scaffolds a gpui-starter project from the root `modules.toml` and adds or
removes modules in it. The generator owns its Cargo workspace, so its
dependencies stay out of the root lockfile.

Full reference: [docs/cli.md](../../docs/cli.md).

```sh
cargo run -- new my-app --preset standard --yes
cargo run -- add music canvas --project my-app --yes
cargo run -- remove music --project my-app --yes
cargo run -- list --project my-app
cargo run -- status --project my-app
cargo run -- regen --project my-app --yes
cargo run --features tui -- wizard my-app
```

Without `--yes`, mutating commands prompt on a terminal outside
`--dry-run`. In `--json` mode, pass `--yes` or use `--dry-run` for a
mutating run (wizard apply is confirmed by Enter in the picker instead;
no-op plans need neither).

## Commands

| Command | Description |
|---|---|
| `new <name>` | Create a project. Defaults to the `standard` preset. |
| `add <module>...` | Add one or more modules to an existing project. |
| `remove <module>...` | Remove one or more modules from an existing project. |
| `list` | List modules and, when state exists, which are selected or requested. |
| `status` | Show project state, modified tracked files, and any pending transaction. |
| `regen` | Re-render the project from its stored requested modules using the current source. |
| `wizard [name]` | Open the interactive wizard for a new or existing project. Alias: `tui`. Requires `--features tui`. |

## Flags

| Flag | Description |
|---|---|
| `--preset` | Preset for `new` or `wizard`: `minimal`, `standard` (alias `default`), or `full` (alias `all`). Default: `standard`. |
| `--features` | Module ids or feature names. Repeatable and comma-separated. Aliases: `--feature`, `--modules`. For `wizard` it pre-seeds the selection in both modes. |
| `--project` | Project directory. Default: `./<slug>` for `new` (and for `wizard` when creating a new project), otherwise the working directory. |
| `--source` | Source directory, or a path to a `modules.toml` file. See Source selection. |
| `--dry-run` | Print the plan without writing files. |
| `--yes`, `-y` | Skip the confirmation prompt. |
| `--force` | Discard edits to tracked generated files this operation would write or delete. Also bypasses missing, symlinked, non-file, or unreadable tracked-file checks. |
| `--with-dependents` | For `remove`, also remove modules that depend on a removed module. |
| `--json` | Machine-readable output. |
| `--tui`, `--wizard` | Open the wizard instead of running the command. Requires `--features tui`. |
| `--help`, `-h`, `help` | Print usage and exit 0. |

## Exit codes

| Code | Meaning |
|---|---|
| 0 | Success, including a no-op, `--dry-run`, `--help`, and wizard quit. |
| 1 | I/O error. |
| 2 | Usage error or resolution refusal. |
| 3 | A tracked generated file this operation would write or delete is modified, missing, symlinked, non-file, or unreadable, and `--force` was not passed. |

State lives in `.create-gpui-starter.json` in the generated project: schema
and generator version, name, slug, crate name, app id, requested and
resolved modules, migration tombstones, and a SHA-256 per generated file
tagged by owner. There are no timestamps, so add followed by remove returns
a pristine project to its prior bytes
(aside from `migration_tombstones` entries in `.create-gpui-starter.json`; in cfg-driven mode no migration files are retained, the removed module's files are deleted with it).
Files the generator did not write are user-owned and are never touched.

Add and remove are transactions. The plan renders into a sibling staging
directory, backs up affected files, writes a journal, applies, and writes
state last. A failed apply rolls back; an interrupted apply is recovered on
the next `add`, `remove`, `regen`, or `wizard` run; an interrupted `new`
is recovered on retry (`new` recovers the target before checking it). `remove` recomputes the resolved set from the
remaining requested set, so a module that was only pulled in as a
requirement disappears with its requirer unless it was also requested
directly. Removal deletes the module's files and keeps tombstone rows (migration versions) in state; in fallback mode a removed module's migration files also stay on disk as `tombstone:<module>` entries. Add of an
already requested module and remove of an absent module are no-ops.

Resolution always includes core modules, expands `requires` transitively,
rejects symmetric conflicts and platform mismatches, and refuses to remove
core modules or modules that remaining modules require. Pass
`--with-dependents` to remove those dependents too.

## Source selection

The generator reads `modules.toml`, the source tree, and the source
`Cargo.toml` dependency pins from, in order:

1. `--source PATH`: a repo root directory, or a path to a file named
   `modules.toml` (its parent directory is the root and must contain
   `modules.toml`).
2. Ancestor discovery from the working directory: a directory qualifies only
   if it contains `modules.toml` and `src/`, and does not contain
   `.create-gpui-starter.json`.
3. The embedded source, compiled into the binary from the repo root tree
   (`src/`, `assets/`, `locales/`, `themes/`, `crates/gpui-auth`, and
   the collab crates).

Embedded source is compiled in. There is no remote or git source, and no
environment variable selects the source.

## Generated layout

A generated project is a single app package
(plus vendored workspace members when `auth-core` or `collab-canvas` is selected) containing the
`[module.core]` files plus the files of every selected module; files claimed only by unselected
modules are absent. Selecting the auth module vendors `crates/gpui-auth`;
selecting collab-canvas vendors the collab protocol and server crates under
`demo/` as workspace members and adds a `just collab-server` recipe.
The server binds `127.0.0.1` by default (set `COLLAB_HOST` to expose it) and has no authentication.
The generator never builds or starts anything.

`Cargo.toml` is synthesized on every transaction: `default` lists the
selected module features (page and non-page), each selected feature is
defined (empty, or enabling its optional deps), dep features from the
manifest are merged into the selected dependency specs (looked up by pin
name in the source Cargo.toml), and vendored crates become workspace
members with path dependencies. `gpui` and `gpui-kit` are added
automatically from the source `Cargo.toml` pins when no selected module
declares them. Locales are merged per module key ownership (en always; a
second locale ships when its locale pack module is selected), and assets,
themes, justfile, README, LICENSE, and .gitignore are rendered or copied
per the manifest.

## Wiring modes

When the source `src/shell/page.rs` contains `#[cfg(feature`, the generator
runs in cfg-driven copy mode. It copies the root wiring files as-is (`src/shell/page.rs`,
`src/shell/root/app_root/state.rs`, `src/features/pages/mod.rs`,
`src/services/commands.rs`, `src/app/init.rs`, and
`src/state/migrations.rs`), rewrites `gpui_starter::` to the new crate name
in `src/main.rs`, omits files owned only by unselected modules, and lets
synthesized Cargo features drive module selection.

Otherwise, when `src/shell/page.rs` does not contain `#[cfg(feature`, the
generator renders all six pruned fallback files: `src/shell/page.rs`,
`src/shell/registry.rs`, `src/services/command_table.rs`,
`src/app/module_init.rs`, `src/features/pages/mod.rs`, and
`src/state/migrations.rs`.

## TUI

Build with `--features tui` for the NSH wizard (`wizard` or `tui` command,
`--tui`, `--wizard`, or no command on a terminal). It is an adapter over
the same headless Wizard and Plan: arrow keys move, space toggles, Enter
applies through the normal transactional path, q, Esc, or Ctrl+C quits.
Without the feature the CLI path is unaffected and `wizard` prints an error.
