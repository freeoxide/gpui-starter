# gpui-starter

A desktop application boilerplate built on [GPUI](https://github.com/zed-industries/zed), the UI framework from Zed.

The root package `gpui-starter` builds the standard starter, which opens 9 pages by default. The 25-page showcase and the 4-page minimal app are feature selections on the same code. Modules are declared in `modules.toml`. See [docs/features.md](docs/features.md) for the module table and [docs/cli.md](docs/cli.md) for the generator CLI. `just` lists the development recipes.

## Prerequisites

- Pinned toolchain `nightly-2026-10-31`. The justfile and the CI checks use this exact date because nightlies from 2026-11-01 on fail to build GPUI with error E0391.

  ```sh
  rustup toolchain install nightly-2026-10-31
  rustup default nightly-2026-10-31
  ```

- Edition 2024. Supported platforms are macOS, Linux (X11 or Wayland), and Windows (MSVC).
- The wasm target also needs `clang`, `jq`, and an archiver (`llvm-ar` or GNU `ar`). `scripts/wasm-cc-env.sh` wires them up.

## Quick Start

Install the `gpui-starter` CLI and generate a project with the modules you want:

```sh
cargo install gpui-starter --locked
gpui-starter new my-app --preset minimal --features music,canvas
cd my-app
cargo run
```

The project gets its own name and data. `--app-id` and `--icon` set its bundle ID and icon; see [app identity](docs/cli.md#app-identity).

[docs/cli.md](docs/cli.md#install-and-run) lists the prebuilt binaries: `cargo binstall`, npm, and shell or PowerShell scripts.

Presets are `minimal` (4 pages), `standard` (9, the default), and `full` (25). To run the CLI from a clone without installing it:

```sh
cargo run --manifest-path tools/cli/Cargo.toml -p gpui-starter -- new my-app
```

Run this repo directly:

```sh
cargo run                        # standard starter, 9 pages
cargo run --no-default-features  # minimal starter, 4 core pages
cargo run --features full        # full showcase, 25 pages
cargo run -p gpui-starter-full   # demo/full, 25 pages
cargo run -p gpui-starter-simple # demo/simple, 4 core pages
```

`just demo-full`, `just demo-simple`, and `just demo-wasm` run the demo selections. Generated projects build with their own `cargo run`.

To inspect the element tree, build with the devtools feature and press ctrl-alt-i (cmd-alt-i on macOS):

```sh
cargo run --features devtools
```

On macOS, `just mac` builds an ad-hoc signed debug `.app` bundle and launches it.

On the root package, module features compose directly: `cargo run --features music` adds Music to the standard starter, and `cargo run --no-default-features` gives core pages only.

### Add and remove modules

Generated projects only. The core pages (Home, Settings, About, Error Playground) are locked. `add` pulls in required modules. `remove` refuses while dependents remain unless you pass `--with-dependents`. A hand-edited tracked file blocks the change with exit code 3. `--force` skips that check for the files the plan would write or delete.

```sh
gpui-starter list
gpui-starter add music
gpui-starter add canvas infinite-canvas
gpui-starter add collab-canvas
gpui-starter remove music
gpui-starter regen
gpui-starter status
```

`regen` re-resolves the stored module selection against the current source. `--dry-run` previews a change without writing. With `--json`, mutating commands need `--yes` or `--dry-run`. Run `gpui-starter` with no arguments to pick modules in the terminal wizard, or `gpui-starter app` for the desktop app. Exit codes and JSON fields are in [docs/cli.md](docs/cli.md).

`add collab-canvas` vendors the collab protocol and server crates and adds a `collab-server` just recipe to the generated project. The server binds `127.0.0.1` unless `COLLAB_HOST` is set, and it has no authentication. Do not expose it to a network.

### Linux Development

On Debian and Ubuntu, `scripts/install-linux-deps.sh` installs the build packages. It includes `libvulkan1`, the runtime loader: a release binary will not start without it.

#### Nix

`flake.nix` provides Linux builds. The repo does not ship `flake.lock`, so run `nix flake lock` once to pin nixpkgs.

```sh
nix develop          # dev shell with Vulkan, Wayland, and XCB on LD_LIBRARY_PATH
nix build .#default  # release binary at result/bin/gpui-starter
```

### Windows Development

Requirements: Visual Studio Build Tools with the C++ workload (`cl.exe`, `link.exe`) and Git Bash. Run these from Git Bash:

```sh
scripts/windows-dev-env.sh --setup   # once, if the Windows SDK is missing and the shell is not elevated
. scripts/windows-dev-env.sh         # in every shell
cargo build && cargo run
```

`--setup` downloads the SDK and CRT with [xwin](https://github.com/Jake-Shadle/xwin). The download is about 700 MB and goes next to the repo. Sourcing the script is required in each Git Bash shell, because `/usr/bin/link.exe` from coreutils shadows MSVC's linker. PowerShell and cmd do not have that problem.

To skip sourcing, run `scripts/windows-dev-env.sh --cargo-config` once. It writes `.cargo/config.toml`, and plain `cargo build`, `run`, and `test` then work in every shell.

## Downloads

The latest release is [v0.2.0](https://github.com/freeoxide/gpui-starter/releases/tag/v0.2.0), with one file: a macOS DMG for Apple Silicon. For other platforms, build from source or take a debug build (Linux x86_64, Windows x64, macOS arm64) from the rolling [`latest` prerelease](https://github.com/freeoxide/gpui-starter/releases/tag/latest).

The release workflow also builds an Intel and a universal DMG, `.deb`, `.rpm`, AppImage, Flatpak, tarball and Windows packages for the next release. They cannot be downloaded yet. [docs/releasing.md](docs/releasing.md) lists them. Release builds use the default features, so they have no tray and no updater.

To build one format locally, run the `deb`, `rpm`, `appimage`, `flatpak`, `win-portable`, or `win-installer` recipe; [docs/releasing.md](docs/releasing.md#per-format-notes) lists the prerequisites.

## Modules

Core pages are Home, Settings, About, and Error Playground. The standard starter adds Form, Sign In, Notifications, Diagnostics, and Query Playground, with their services. [docs/features.md](docs/features.md) defines the selections and tiers and lists every module with its Cargo feature, page, and dependencies.

Heavy stacks (`wgpu`, `cpal`, `symphonia`, `hound`, tree-sitter grammars, `rust_socketio`) compile only when their module is enabled. Check your tree with `just tree-minimal` or `just tree-standard`.

## Architecture

[docs/architecture.md](docs/architecture.md) covers startup, data flow, and persistence. [src/CONTEXT.md](src/CONTEXT.md) covers the layers. [CONTRIBUTING.md](CONTRIBUTING.md#how-to-add-things) covers adding a page, command, theme, or locale.

## Marketing Site

The Astro site in [`web/`](web/) runs on Bun and is separate from the desktop app. To drop it, delete `web/` and `.github/workflows/deploy-docs.yml`. The app build reads neither.

## Themes

`themes/` holds 24 built-in themes as JSON files. Dev checkouts watch that directory, so a new file appears without a restart. Shipped and wasm builds use the embedded set. Select a theme by its JSON `"name"` field. See [CONTRIBUTING.md](CONTRIBUTING.md#how-to-add-things) for adding one.

## License

[MIT](LICENSE)

## Contributing

Setup, quality gates, commit messages, and the PR process are in [CONTRIBUTING.md](CONTRIBUTING.md).
