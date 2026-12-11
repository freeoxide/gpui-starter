# create-gpui-starter

Scaffolds a gpui-starter project from the root `modules.toml` and adds or
removes modules in it. The generator owns its Cargo workspace, so its
dependencies stay out of the root lockfile.

```sh
cargo run -- new my-app --preset standard --yes
cargo run -- add music canvas --project my-app --yes
cargo run -- remove music --project my-app --yes
cargo run -- list --project my-app
cargo run -- status --project my-app
cargo run -- regen --project my-app --yes
```

Add `--dry-run` to print a plan without writing, `--json` for machine
readable output, and `--force` to discard edits to generated files. Without
`--yes` (and outside `--dry-run` and `--json`) mutating commands prompt on a
terminal. Exit codes: 0 ok, 1 io failure, 2 usage or resolution refusal,
3 generated-file hash mismatch.

State lives in `.create-gpui-starter.json` in the generated project: schema
and generator version, name, slug, crate name, app id, requested and
resolved modules, migration tombstones, and a SHA-256 per generated file
tagged by owner. There are no timestamps, so add followed by remove returns
a pristine project to its prior bytes (migration tombstone rows aside).
Files the generator did not write are user-owned and are never touched.

Add and remove are transactions. The plan renders into a sibling staging
directory, backs up affected files, writes a journal, applies, and writes
state last. A failed apply rolls back; an interrupted apply is recovered on
the next mutating run. `remove` recomputes the resolved set from the
remaining requested set, so a module that was only pulled in as a
requirement disappears with its requirer unless it was also requested
directly. Removal keeps migration files and tombstone rows. Add of an
already requested module and remove of an absent module are no-ops.

Resolution always includes core modules, expands `requires` transitively,
rejects symmetric conflicts and platform mismatches, and refuses to remove
core modules or modules that remaining modules require. Pass
`--with-dependents` to remove those dependents too.

## Source selection

The generator reads `modules.toml`, the source tree, and the source
`Cargo.toml` dependency pins from, in order:

1. `--source DIR` (the repo root holding modules.toml)
2. an ancestor of the working directory holding modules.toml and src/
3. the embedded repo root tree (src/, assets/, locales/, themes/,
   crates/gpui-auth, and the collab crates)

## Generated layout

A generated project is a single crate containing the `[module.core]` files
plus the files of every selected module; files claimed only by unselected
modules are absent. Selecting the auth module vendors `crates/gpui-auth`;
selecting collab-canvas vendors the collab protocol and server crates under
`demo/` as workspace members and adds a `just collab-server` recipe. The
server binds loopback only and has no authentication; the generated README
says so. The generator never builds or starts anything.

`Cargo.toml` is synthesized on every transaction: `default` lists the
selected module features (page and non-page), each selected feature is
defined (empty, or enabling its optional deps), dep features from the
manifest are merged into the selected dependency specs (looked up by pin
name in the source Cargo.toml), and vendored crates become workspace
members with path dependencies. Locales are merged per module key
ownership (en always; a second locale ships when its locale pack module is
selected), and assets, themes, justfile, README, LICENSE, and .gitignore
are rendered or copied per the manifest.

## Wiring modes

When the source `src/shell/page.rs` is cfg-driven (it contains
`#[cfg(feature` arms), the generator copies `page.rs`, `registry.rs`,
`command_table.rs`, `module_init.rs`, `features/pages/mod.rs`, and
`migrations.rs` from the source core files as-is, deletes files claimed
only by unselected modules, and lets the synthesized Cargo features drive
selection. Add/remove is then a file plus feature transaction.

Otherwise the generator falls back to rendering pruned wiring: a
`page.rs` with only the selected variants, a `registry.rs` whose
`create_page(page, window, cx)` arms call each manifest ctor inside
`cx.new(|cx| ...)`, a command table, module init list, pages mod with
re-exports, and a migrations table with tombstone rows. Any wiring file
missing from a cfg-driven source also falls back to the rendered form.

## TUI

Build with `--features tui` for the NSH wizard (`wizard` command, `--tui`,
or no command on a terminal). It is an adapter over the same headless
Wizard and Plan: arrow keys move, space toggles, Enter applies through the
normal transactional path, q quits. Without the feature the CLI path is
unaffected and `wizard` prints an error.

## Integration remaining

- Add this crate to the root workspace `exclude` list so root builds never
  unify its dependencies.
- The cfg-driven root `page.rs`, registry, pages mod, and HashMap AppRoot:
  once those land in the root source, generated projects copy them as-is
  and the pruned rendering path stops being exercised.
- `gpui` and `gpui-kit` are added by the generator as implicit base deps
  when no selected module or the core row names them.