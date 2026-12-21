---
title: Project Generator CLI
description: Generate a GPUI project with only the modules you want, then add or remove modules later with create-gpui-starter.
---

`create-gpui-starter` writes a new project from this repo's source. You pick a preset and any extra modules. It copies only their files, dependencies, locale keys and pages. Later you can add or remove modules in the same project.

## Install

```bash
cargo install --git https://github.com/freeoxide/gpui-starter create-gpui-starter --locked
```

The CLI is not on crates.io. The source tree is compiled into the binary, so generating a project needs no network access and no clone.

To run it from a clone instead:

```bash
cargo run --manifest-path tools/create-gpui-starter/Cargo.toml -p create-gpui-starter -- new my-app
```

## Create a project

```bash
create-gpui-starter new my-app --preset minimal --features music,canvas
cd my-app
cargo run
```

The generated app builds with the same pinned toolchain and system packages as the repo. See [getting started](/docs/getting-started/) for both.

| Preset | Modules | Pages |
|--------|---------|-------|
| `minimal` | 5 | 4: Home, Settings, About, Error Playground |
| `standard` (default) | 16 | 9 |
| `full` | 41 | 25 |

`--features` takes module ids, separated by commas. Modules that a choice depends on are included for you.

## Add and remove modules

Run these inside a generated project:

```bash
create-gpui-starter list
create-gpui-starter add music canvas
create-gpui-starter remove music
create-gpui-starter status
```

- `add` pulls in required modules.
- `remove` refuses while another module still needs the one you are removing. Pass `--with-dependents` to remove those too.
- Core modules cannot be removed.
- `regen` rewrites the project from its saved module list, using the source inside the installed CLI. Reinstall the CLI first to pick up upstream changes.

## Your edits

The CLI records a hash of every file it writes in `.create-gpui-starter.json`. If you have edited a file that a command would write or delete, the command stops with exit code 3 and changes nothing. `--force` discards your edits to those files.

Preview any change with `--dry-run`. Every command that writes asks for confirmation unless you pass `--yes`.

## Interactive picker

```bash
cargo install --git https://github.com/freeoxide/gpui-starter create-gpui-starter --locked --features tui
create-gpui-starter wizard my-app
```

Arrow keys move, space toggles a module, Enter applies.

The [full reference](https://github.com/freeoxide/gpui-starter/blob/master/docs/cli.md) covers every flag, JSON output and exit code. The [module table](https://github.com/freeoxide/gpui-starter/blob/master/docs/features.md) lists what each module contains.
