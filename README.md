<p align="center">
  <img src="./assets/app-icon/gpui-starter.svg" alt="" width="72" height="72" />
</p>

<h1 align="center">gpui-starter</h1>

<p align="center">
  <a href="https://github.com/freeoxide/gpui-starter/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/freeoxide/gpui-starter/ci.yml?branch=master&label=ci" alt="CI status" /></a>
  <a href="https://crates.io/crates/gpui-starter"><img src="https://img.shields.io/crates/v/gpui-starter?label=crates.io" alt="crates.io version" /></a>
  <a href="https://gpui-starter.freeoxide.com"><img src="https://img.shields.io/badge/website-gpui--starter.freeoxide.com-f38230" alt="Website: gpui-starter.freeoxide.com" /></a>
  <a href="./LICENSE"><img src="https://img.shields.io/badge/license-MIT-blue" alt="License: MIT" /></a>
</p>

<p align="center">
  <a href="https://gpui-starter.freeoxide.com"><b>Website</b></a> ·
  <a href="https://gpui-starter.freeoxide.com/docs/"><b>Docs</b></a> ·
  <a href="./docs/cli.md"><b>CLI reference</b></a> ·
  <a href="./CHANGELOG.md"><b>Changelog</b></a>
</p>

A desktop app template built on [GPUI](https://github.com/zed-industries/zed), the UI framework from Zed. You pick modules, and the `gpui-starter` command writes a project with only those. It runs on macOS, Linux (X11 or Wayland) and Windows (MSVC).

## Quick start

GPUI needs a pinned toolchain: nightlies from 2026-11-01 on fail to build it with error E0391.

```sh
rustup toolchain install nightly-2026-10-31
cargo install gpui-starter --locked
gpui-starter new my-app --preset minimal --features music,canvas
cd my-app
cargo +nightly-2026-10-31 run
```

[docs/cli.md](docs/cli.md#install-and-run) lists the other ways to install. On Debian and Ubuntu, install the [build packages](CONTRIBUTING.md#linux) first. `--app-id` and `--icon` set the project's [bundle ID and icon](docs/cli.md#app-identity).

## Presets

| Preset | Pages | Adds |
|---|---|---|
| `minimal` | 4 | Home, Settings, About, Error Playground |
| `standard` (default) | 9 | Form, Sign In, Notifications, Diagnostics, Query Playground |
| `full` | 25 | Every other module, including audio, charts, canvas and WebGPU |

[docs/features.md](docs/features.md) lists every module with its Cargo feature, page and dependencies. Large dependencies such as `wgpu`, `cpal` and the tree-sitter grammars compile only when their module is on.

## Add and remove modules

Run these in a generated project:

```sh
gpui-starter list
gpui-starter add canvas infinite-canvas
gpui-starter remove music
gpui-starter status
```

`add` pulls in required modules, and `--dry-run` previews a change. If you edited a file that a command would overwrite, it stops until you pass `--force`. With no arguments, `gpui-starter` opens a terminal wizard; `gpui-starter app` opens a desktop app.

`add collab-canvas` also adds a relay server. It binds `127.0.0.1` and has no authentication, so do not expose it to a network.

## Run this repo

```sh
cargo run                        # standard, 9 pages
cargo run --no-default-features  # minimal, 4 pages
cargo run --features full        # full, 25 pages
cargo run --features devtools    # element inspector: ctrl-alt-i, or cmd-alt-i on macOS
```

`just` lists the other recipes. System packages, Nix, Windows setup, and how to add a page, command, theme or locale are in [CONTRIBUTING.md](CONTRIBUTING.md). [docs/architecture.md](docs/architecture.md) covers startup, data flow and storage.

## Downloads

The latest release is [v0.2.0](https://github.com/freeoxide/gpui-starter/releases/tag/v0.2.0), a macOS DMG for Apple Silicon. Debug builds for Linux x86_64, Windows x64 and macOS arm64 are on the rolling [`latest` prerelease](https://github.com/freeoxide/gpui-starter/releases/tag/latest).

## License

[MIT](LICENSE)
