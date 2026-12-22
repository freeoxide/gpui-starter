# create-gpui-starter

Scaffolds a gpui-starter project from the root `modules.toml` and adds, removes, or regenerates modules in it. The generator is its own Cargo workspace, so its dependencies stay out of the root lockfile.

The full reference (commands, flags, exit codes, JSON output, source resolution) is in [docs/cli.md](../../docs/cli.md).

Run these from `tools/create-gpui-starter/`:

```sh
cargo run -- new my-app --preset standard --yes
cargo run -- add music canvas --project my-app --yes
cargo run -- remove music --project my-app --yes
cargo run -- list --project my-app
cargo run -- status --project my-app
cargo run -- regen --project my-app --yes
cargo run --features tui -- wizard my-app
```

`new`, `add`, `remove`, and `regen` ask for confirmation when stdin is a terminal. Without a terminal, or with `--json`, pass `--yes` or `--dry-run`; otherwise the command exits with code 2.

## Generated projects

A generated project is one app package plus the crates of the modules you select:

- `auth-core` vendors `crates/gpui-auth`.
- `collab-canvas` vendors `demo/collab-protocol` and `demo/collab-server` as workspace members and adds a `collab-server` recipe to the `justfile`.

The collab server binds `127.0.0.1` unless `COLLAB_HOST` is set. It has no authentication. Do not expose it to a network.

The generator renders `Cargo.toml`, `justfile`, `README.md`, `.gitignore`, and `modules.toml`. If you edit a tracked generated file that a command would write or delete, the command stops with exit code 3. `--force` overwrites your edits. Files the generator did not write are never deleted.

## Wiring

The generator chooses a wiring mode from the source's `src/shell/page.rs`:

- If the file contains `#[cfg(feature`, the root wiring files are copied as they are, and Cargo features select the modules. This repo's source works this way.
- Otherwise, as with an older checkout passed to `--source`, the generator renders the files in `FALLBACK_WIRING_PATHS` (`src/render.rs`) itself.

## Removing and rolling back

`remove` deletes a module's files and keeps its migration versions in `migration_tombstones` in the state file. Core modules cannot be removed. Removing a module that another selected module requires fails unless you pass `--with-dependents`.

`add`, `remove`, and `regen` run as a journaled transaction. A failed apply rolls back. An interrupted apply is recovered on the next `add`, `remove`, `regen`, or `wizard` run. An interrupted `new` is recovered when you retry it.

## State

`.create-gpui-starter.json` in the project root records the requested and resolved modules and a SHA-256 for each tracked file. It has no timestamps.

## TUI

Build with `--features tui` to use the wizard (`wizard`, or its alias `tui`). Without the feature, `wizard` exits with code 2. Controls are described in [docs/cli.md](../../docs/cli.md#wizard-name).
