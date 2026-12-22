---
title: "create-gpui-starter: GPUI project generator CLI"
label: Project generator CLI
description: "Generate a Rust GPUI desktop project with create-gpui-starter. Install the CLI, choose a preset, add or remove modules, and see how it protects your edits."
---

`create-gpui-starter` writes a new project from the starter source. You pick a preset and any extra modules, and it copies only their files, dependencies, locale keys and pages.

## Install create-gpui-starter

```bash
cargo install --git https://github.com/freeoxide/gpui-starter create-gpui-starter --locked
```

The starter source is compiled into the binary, so generating a project needs no network access and no clone. The first `cargo run` in the project still downloads its dependencies.

From a clone:

```bash
cargo run --manifest-path tools/create-gpui-starter/Cargo.toml -p create-gpui-starter -- new my-app
```

## Create a project

```bash
create-gpui-starter new my-app --preset minimal --features music,canvas
cd my-app
cargo run
```

The project is written to `./my-app`. `new` refuses a directory that is not empty. `--project DIR` sets another target.

The toolchain and system packages are listed in [getting started](/docs/getting-started/).

| Preset | Modules | Pages |
|--------|---------|-------|
| `minimal` | 5 | 4: Home, Settings, About, Error Playground |
| `standard` (default) | 16 | 9 |
| `full` | 41 | 25 |

`--features` takes module ids, separated by commas. Modules that a choice depends on are included for you. The `minimal` preset includes only the English locale. Add `locale-zh` for Simplified Chinese.

## Add and remove modules

Run these inside a generated project:

```bash
create-gpui-starter list
create-gpui-starter add music canvas
create-gpui-starter remove music
create-gpui-starter status
```

- `add` pulls in required modules.
- `remove` refuses while a module that stays selected requires the one you are removing. Pass `--with-dependents` to remove those too.
- Core modules cannot be removed.
- `regen` rewrites the project from its saved module list, using the source compiled into the installed CLI. To pick up upstream changes, rerun the `cargo install` command, or pass `--source PATH` to use a checkout. Inside a gpui-starter checkout, the CLI uses that checkout's source.

## How the CLI protects your edits

The CLI stores a SHA-256 hash of the files it generates in `.create-gpui-starter.json`. `Cargo.lock` is yours and is not tracked. If a command would write or delete a file you have edited, it stops with exit code 3 and changes nothing. Exit code 3 also applies to tracked files that are missing, symlinks, or unreadable. `--force` discards your edits to those files.

Use `--dry-run` to preview any change. A command that writes asks for confirmation on a terminal. Without a terminal, or with `--json`, pass `--yes` or `--dry-run`; otherwise the command exits with code 2.

For a script or a coding agent:

```bash
create-gpui-starter add music --project my-app --dry-run --json
create-gpui-starter add music --project my-app --yes
```

## Interactive picker

```bash
cargo install --git https://github.com/freeoxide/gpui-starter create-gpui-starter --locked --features tui
create-gpui-starter wizard my-app
```

Arrow keys move, Space toggles a module, and Enter applies without another prompt. `q` or Esc quits. Without the `tui` feature, `wizard` exits with code 2.

The [full reference](https://github.com/freeoxide/gpui-starter/blob/master/docs/cli.md) covers every flag, JSON output and exit code. The [module table](https://github.com/freeoxide/gpui-starter/blob/master/docs/features.md) lists what each module contains.
