# gpui-starter CLI

Scaffolds a gpui-starter project from the root `modules.toml` and adds, removes, or regenerates modules in it. The generator is its own Cargo workspace, so its dependencies stay out of the root lockfile.

The full reference (commands, flags, exit codes, JSON output, source resolution) is in [docs/cli.md](../../docs/cli.md).

Run these from `tools/cli/`:

```sh
cargo run -- new my-app --preset standard --yes
cargo run -- add music canvas --project my-app --yes
cargo run -- remove music --project my-app --yes
cargo run -- list --project my-app
cargo run -- status --project my-app
cargo run -- regen --project my-app --yes
cargo run -- wizard my-app
```

`new`, `add`, `remove`, and `regen` ask for confirmation when stdin is a terminal. Without a terminal, or with `--json`, pass `--yes` or `--dry-run`; otherwise the command exits with code 2.

## Generated projects

A generated project is one app package plus the crates of the modules you select:

- `auth-core` vendors `crates/gpui-auth`.
- `collab-canvas` vendors `demo/collab-protocol` and `demo/collab-server` as workspace members and adds a `collab-server` recipe to the `justfile`.

The collab server binds `127.0.0.1` unless `COLLAB_HOST` is set. It has no authentication. Do not expose it to a network.

The generator renders `Cargo.toml`, `justfile`, `README.md`, `.gitignore`, and `modules.toml`. If you edit a tracked generated file that a command would write or delete, the command stops with exit code 3. `--force` overwrites your edits. Files the generator did not write are never deleted.

## Identity

`src/identity.rs` rewrites every form of the starter's name in the copied `src/` and `build.rs`, and in icon file names. `src/icon.rs` makes the platform icons. `src/macos-app.sh` and `src/linux-install.sh` are the templates for the project's `scripts/`. What users see is in [docs/cli.md](../../docs/cli.md#app-identity).

## Wiring

The generator chooses a wiring mode from the source's `src/shell/page.rs`:

- If the file contains `#[cfg(feature`, the root wiring files are copied as they are, and Cargo features select the modules. This repo's source works this way.
- Otherwise, as with an older checkout passed to `--source`, the generator renders the files in `FALLBACK_WIRING_PATHS` (`src/render.rs`) itself.

## Removing and rolling back

`remove` deletes a module's files and keeps its migration versions in `migration_tombstones` in the state file. Core modules cannot be removed. Removing a module that another selected module requires fails unless you pass `--with-dependents`.

`add`, `remove`, and `regen` run as a journaled transaction. A failed apply rolls back. An interrupted apply is recovered on the next `add`, `remove`, `regen`, or `wizard` run. An interrupted `new` is recovered when you retry it.

## State

`.gpui-starter.json` in the project root records the requested and resolved modules and a SHA-256 for each tracked file. It has no timestamps.

## Desktop app

`gpui-starter app` opens the window in `ui/App.tsx`, drawn with NSH's AppKit, Win32 or GTK 4 backend. Its controls are real OS widgets registered in `src/native_controls/` (`NSButton`, `NSSegmentedControl`, and `NSTextField` on macOS; Win32 `BUTTON` and `EDIT` on Windows; `gtk::Button`, `gtk::CheckButton`, `gtk::ToggleButton`, and `gtk::Entry` on Linux), and its form comes from [nsh-form](https://github.com/SuperNSH/form). `src/desktop.rs` gives it the generator.

The binary embeds the committed `ui/bundle.js`, so building the crate needs no NSH tools. After changing `ui/`, install the [NSH CLI](https://nsh.dev) at the version of the `nsh-*` crates in `Cargo.toml` and run `just gen-screen`, which type checks the screen and rebuilds the bundle.

The `app` feature is on by default on all three systems, so one binary holds the CLI, the wizard and the app. On Linux that binary links to the system GTK and does not start without it.

## TUI

The `tui` feature is on by default. Run the CLI with no arguments, or use `wizard` or its alias `tui`. In a `--no-default-features` build, `wizard` exits with code 2. Controls are described in [docs/cli.md](../../docs/cli.md#wizard-name).
