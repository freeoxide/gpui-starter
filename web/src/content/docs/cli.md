---
title: "gpui-starter: GPUI project generator CLI"
label: Project generator CLI
description: "Generate a Rust GPUI desktop project with gpui-starter. Install the CLI, choose a preset, add or remove modules, and see how it protects your edits."
---

The `gpui-starter` CLI writes a new project from the starter source. You pick a preset and any extra modules, and it copies only their files, dependencies, locale keys and pages.

## Install the CLI

The prebuilt binaries need no Rust to install, include the [interactive picker](#interactive-picker), and cover macOS and Linux on x86_64 and ARM64, and Windows on x86_64. A generated project is Rust, so building it needs the toolchain in [getting started](/docs/getting-started/).

### cargo-binstall

Downloads the prebuilt binary. Needs [cargo-binstall](https://github.com/cargo-bins/cargo-binstall).

```bash
cargo binstall gpui-starter
```

To update, run the same command.

### npm

Creates `my-app` with the prebuilt binary. Needs Node.js 18 or newer.

```bash
npx gpui-starter@latest new my-app
```

`@latest` fetches the newest release on each run. `npx` does not put `gpui-starter` on your `PATH`, so run other commands as `npx gpui-starter@latest <command>`.
### Shell script (macOS and Linux)

```bash
curl -fsSL https://gpui-starter.freeoxide.com/install.sh | sh
```

Installs to `~/.local/bin`. To update, run the script again.

### PowerShell (Windows)

```powershell
irm https://gpui-starter.freeoxide.com/install.ps1 | iex
```

Installs to `%LOCALAPPDATA%\Programs\gpui-starter-cli`. To update, run the script again.

### cargo install

Builds from source, so it needs Rust. Add `--features tui` to get the interactive picker.

```bash
cargo install gpui-starter --locked
```

To update, run the same command, with the same features.

### What the binary contains

The starter source is compiled into the binary, so generating a project needs no network access and no clone. The first `cargo run` in the project still downloads its dependencies.

From a clone:

```bash
cargo run --manifest-path tools/cli/Cargo.toml -p gpui-starter -- new my-app
```

## Create a project

```bash
gpui-starter new my-app --preset minimal --features music,canvas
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
gpui-starter list
gpui-starter add music canvas
gpui-starter remove music
gpui-starter status
```

- `add` pulls in required modules.
- `remove` refuses while a module that stays selected requires the one you are removing. Pass `--with-dependents` to remove those too.
- Core modules cannot be removed.
- `regen` rewrites the project from its saved module list, using the source compiled into the installed CLI. To pick up upstream changes, [update the CLI](#install-the-cli), or pass `--source PATH` to use a checkout. Inside a gpui-starter checkout, the CLI uses that checkout's source.

## How the CLI protects your edits

The CLI stores a SHA-256 hash of the files it generates in `.gpui-starter.json`. `Cargo.lock` is yours and is not tracked. If a command would write or delete a file you have edited, it stops with exit code 3 and changes nothing. Exit code 3 also applies to tracked files that are missing, symlinks, or unreadable. `--force` discards your edits to those files.

Use `--dry-run` to preview any change. A command that writes asks for confirmation on a terminal. Without a terminal, or with `--json`, pass `--yes` or `--dry-run`; otherwise the command exits with code 2.

For a script or a coding agent:

```bash
gpui-starter add music --project my-app --dry-run --json
gpui-starter add music --project my-app --yes
```

## Interactive picker

Prebuilt binaries include the picker:

```bash
gpui-starter wizard my-app
```

With `cargo install`, build it in first:

```bash
cargo install gpui-starter --locked --features tui
```

Arrow keys move, Space toggles a module, and Enter applies without another prompt. `q` or Esc quits. In a build without the `tui` feature, `wizard` exits with code 2.

The [full reference](https://github.com/freeoxide/gpui-starter/blob/master/docs/cli.md) covers every flag, JSON output and exit code. The [module table](https://github.com/freeoxide/gpui-starter/blob/master/docs/features.md) lists what each module contains.
