---
title: "gpui-starter: GPUI project generator"
label: Project generator
description: "Generate a Rust GPUI desktop project with gpui-starter. Install it, choose a preset, add or remove modules, and see how it protects your edits."
---

The `gpui-starter` project generator writes a new project from the starter source. You pick a preset and any extra modules, and it copies only their files, dependencies, locale keys and pages.

## Install the generator

The prebuilt binaries need no Rust to install and cover macOS, Linux and Windows on x86_64 and ARM64. A generated project is Rust, so building it needs the toolchain in [getting started](/docs/getting-started/).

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

`@latest` fetches the newest release on each run. `npx` does not put `gpui-starter` on your `PATH`, so run other commands as `npx gpui-starter@latest <command>`. To install the command, run `npm install -g gpui-starter`.

### Bun

```bash
bun install -g gpui-starter
```

The installed command needs Node.js 18 or newer. Without Node.js, run `bunx --bun gpui-starter@latest new my-app`. To update, run the install command again.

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

Builds from source, so it needs Rust. On Linux, install `clang` and `libgtk-4-dev` first.

```bash
cargo install gpui-starter --locked
```

To update, run the same command.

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
- `regen` rewrites the project from its saved module list, using the source compiled into the installed generator. To pick up upstream changes, [update the generator](#install-the-generator), or pass `--source PATH` to use a checkout. Inside a gpui-starter checkout, the generator uses that checkout's source.

## How the generator protects your edits

The generator stores a SHA-256 hash of the files it generates in `.gpui-starter.json`. `Cargo.lock` is yours and is not tracked. If a command would write or delete a file you have edited, it stops with exit code 3 and changes nothing. Exit code 3 also applies to tracked files that are missing, symlinks, or unreadable. `--force` discards your edits to those files.

Use `--dry-run` to preview any change. A command that writes asks for confirmation on a terminal. Without a terminal, or with `--json`, pass `--yes` or `--dry-run`; otherwise the command exits with code 2.

For a script or a coding agent:

```bash
gpui-starter add music --project my-app --dry-run --json
gpui-starter add music --project my-app --yes
```

## Desktop app

The generator has a desktop app. It needs macOS 14, Windows 10 (1809), or Linux with GTK 4.14 (Ubuntu 24.04), or later:

```bash
gpui-starter app
```

It asks for a name, folder, preset and modules, then creates the project. Run it inside a generated project to change that project's modules.

## Interactive picker

Run the generator with no arguments to open the picker:

```bash
gpui-starter
```

A new project is named `my-app` unless you choose a name:

```bash
gpui-starter wizard my-app
```

A new project starts with its name, bundle ID and icon; Enter continues to the module list. There, the arrow keys move, Space toggles a module, and Enter applies without another prompt. `q` or Esc quits the list. In a `--no-default-features` build, `wizard` exits with code 2.

The [full reference](https://github.com/freeoxide/gpui-starter/blob/master/docs/cli.md) covers every flag, JSON output and exit code. The [module table](https://github.com/freeoxide/gpui-starter/blob/master/docs/features.md) lists what each module contains.
