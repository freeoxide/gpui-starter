# gpui-starter

A desktop application boilerplate built on [GPUI](https://github.com/zed-industries/zed), the UI framework from Zed.

The root package `gpui-starter` is the starter. Its default build opens
9 pages. The full 25-page showcase and the 4-page minimal app are
feature selections on the same code, not separate codebases. Modules are
declared in `modules.toml` and can be added to or removed from a
generated project with `create-gpui-starter`. See
[docs/features.md](docs/features.md) for the full module table,
[docs/demo-matrix.md](docs/demo-matrix.md) for which lane checks each
selection, and [docs/cli.md](docs/cli.md) for the generator CLI and
`justfile` reference.

## Prerequisites

- Pinned toolchain `nightly-2026-10-31` (the version CI and the justfile
  use; floating nightlies regress in gpui-pre-macros):

  ```sh
  rustup toolchain install nightly-2026-10-31
  rustup default nightly-2026-10-31
  ```

- Edition 2024. macOS is the primary target. Linux on X11/Wayland and
  Windows (MSVC) also build and run.
- The wasm target also needs `clang`, `jq`, and an archiver (`llvm-ar`
  or GNU `ar`); `scripts/wasm-cc-env.sh` wires them up.

## Quick Start

Install the `create-gpui-starter` CLI and generate a project with the
modules you want:

```sh
cargo install --git https://github.com/freeoxide/gpui-starter create-gpui-starter --locked
create-gpui-starter new my-app --preset minimal --features music,canvas
cd my-app
cargo run
```

Presets are `minimal` (4 pages), `standard` (9, the default), and `full`
(25). To run the CLI from a clone without installing it:

```sh
cargo run --manifest-path tools/create-gpui-starter/Cargo.toml \
  -p create-gpui-starter -- new my-app
```

Run this repo directly:

```sh
cargo run                                      # standard starter, 9 pages
cargo run --no-default-features                # minimal starter, 4 core pages
cargo run --all-features                       # full showcase tree, 25 pages
cargo run -p gpui-starter-full                       # demo/full showcase, 25 pages
cargo run -p gpui-starter-simple                     # demo/simple, 4 core pages
```

`just demo-full`, `just demo-simple`, and `just demo-wasm` run the same
selections. Generated projects build with their own `cargo run`.

To inspect the running UI's element tree, build with the devtools feature
and press ctrl-alt-i (cmd-alt-i on macOS):

```sh
cargo run --features devtools
```

On macOS you can also build a signed `.app` bundle for local use:

```sh
bash scripts/macos-dev-app.sh
open "$(bash scripts/macos-dev-app.sh)"
```

### Add and remove modules

Generated projects only. Core pages (Home, Settings, About, Error
Playground) are locked. `add` pulls in required modules automatically;
`remove` refuses while dependents remain unless `--with-dependents` is
given. A hand-edited generated file blocks the change (exit 3); `--force`
rewrites generator-owned files only.

```sh
create-gpui-starter list
create-gpui-starter add music
create-gpui-starter add canvas infinite-canvas
create-gpui-starter add collab-canvas
create-gpui-starter remove music
create-gpui-starter regen
create-gpui-starter status
```

`regen` refreshes generator-owned files after upstream updates. `--dry-run`
previews a change without writing. `--json` gives machine-readable output;
pair it with `--yes` or `--dry-run` on mutating commands (wizard apply excepted: Enter in the picker confirms). Built with
`--features tui`, `wizard` / `--tui` opens an interactive picker. Exit codes:
0 ok, 1 I/O error, 2 usage or resolution refusal,
3 blocked tracked file (modified, missing, symlink, non-file, or unreadable) without `--force`.
See [docs/cli.md](docs/cli.md) and
[tools/create-gpui-starter/README.md](tools/create-gpui-starter/README.md).

`add collab-canvas` vendors the collab protocol and server crates into
the project and adds a `collab-server` just recipe. Run the server
yourself with `just collab-server` in the generated project;
it binds `127.0.0.1` by default (set `COLLAB_HOST` to expose it) and has no auth.
The app opens in demo mode with the server down.

On the root package, module features compose directly:

```sh
cargo run --features music            # standard starter plus Music
cargo run --no-default-features       # core pages only
```

### Linux Development

Debian/Ubuntu needs build dependencies installed first. GPUI does not use
WebKit or libzstd (those come up in Tauri instructions); it builds against
Wayland/X11, Vulkan, and FreeType/fontconfig.

```sh
sudo apt update
# Verified on Ubuntu 24.04
sudo apt install -y \
  gcc g++ clang pkg-config \
  libfontconfig-dev libfreetype-dev \
  libwayland-dev wayland-protocols \
  libxkbcommon-x11-dev libx11-xcb-dev \
  libxcb1-dev libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
  libssl-dev \
  libvulkan-dev libvulkan1
```

`libvulkan-dev` supplies the build headers. `libvulkan1` is the runtime
loader: a release binary will not start on a machine without it.
`scripts/install-linux-deps.sh` installs both.

#### Nix

`flake.nix` provides reproducible Linux builds. The lockfile is not shipped,
so run `nix flake lock` once to pin nixpkgs.

```sh
nix develop            # dev shell with Vulkan/Wayland/XCB on LD_LIBRARY_PATH
nix build .#default    # release binary in result/bin/gpui-starter
```

### Windows Development

Requirements: VS 2022 Build Tools with the C++ workload (`cl.exe`, `link.exe`)
and Git Bash. Run from Git Bash:

```sh
scripts/windows-dev-env.sh --setup   # one-time: fetch the Windows SDK if missing
. scripts/windows-dev-env.sh         # every shell: fix PATH/INCLUDE/LIB
cargo build && cargo run
```

The setup step is needed when the Windows SDK component is not installed and
you have no admin shell: it downloads the official SDK + CRT MSIs with
[xwin](https://github.com/Jake-Shadle/xwin) and extracts them next to the repo
(~1 GB under `../.xwin/`). Sourcing the script is needed in every Git Bash
shell because `/usr/bin/link.exe` (coreutils) otherwise shadows MSVC's linker.
PowerShell and cmd don't have that shadowing problem.

To skip sourcing entirely, generate a gitignored `.cargo/config.toml` once —
after that plain `cargo build`/`run`/`test` works in every shell:

```sh
scripts/windows-dev-env.sh --cargo-config
cargo run
```

## Downloads

Every release publishes 18 assets: macOS DMGs (universal, aarch64, x86_64),
Linux x86_64/aarch64 tarballs, `.deb`, `.rpm`, AppImage (plus `.zsync`), an
x86_64 Flatpak bundle, Windows setup exe, portable zip, and bare exe, plus
`SHA256SUMS.txt`. Release binaries are the root `gpui-starter` package
built with default features (the standard starter), binary name
`gpui-starter`, app id `com.gpui-starter.app`. Get them from the
[releases page](../../releases), or build a format locally with the `deb`,
`rpm`, `appimage`, `flatpak`, `win-portable`, or `win-installer` justfile
recipes. Per-format install one-liners and the full format matrix:
[docs/releasing.md](docs/releasing.md). Upgrading from 0.2:
[docs/migration-0.2-to-0.3.md](docs/migration-0.2-to-0.3.md).

## Feature selections

| Selection | Cargo feature | Pages | Use |
|---|---|---|---|
| Minimal | `--no-default-features` | 4 core | Smallest starter; no heavy stacks |
| Standard | default features (`standard`) | 9 | Shipped starter and release build |
| Full | `--all-features` (`full`) | 25 | Showcase, including heavy stacks |

Core pages are Home, Settings, About, and Error Playground. Standard adds
the standard-tier pages (Form, Sign In, Notifications, Diagnostics, and
Query Playground) plus their services. The remaining page modules are
the table below. `demo/full` (package `gpui-starter-full`) wraps the full
selection and `demo/simple` (package `gpui-starter-simple`) wraps minimal;
both are root workspace members under `demo/`, excluded from the default
build by `default-members = ["."]`, and share the root library.

## Modules

Page modules from `modules.toml`. The Cargo feature column names generated-project features; the five core modules (`core`, `home`, `settings`, `about`, `error-playground`) are always present in the root build and have no root-package feature. Non-page modules (canvas element,
waveform, storage, auth core, updater, platform pack, and others) are in
[docs/features.md](docs/features.md).

| Module | Cargo feature | Tier | Page host |
|---|---|---|---|
| Home | `home` | core | `home` |
| Settings | `settings` | core | `settings` |
| About | `about` | core | `about` |
| Error Playground | `error-playground` | core | `error-playground` |
| Form | `form` | standard | `form` |
| Sign In | `sign-in` | standard | `sign-in` |
| Notifications | `notifications` | standard | `notifications` |
| Diagnostics | `diagnostics` | standard | `diagnostics` |
| Query Playground | `query` | standard | `query-playground` |
| Query DevTools V2 | `query-devtools` | supported | `query-devtools-v2` |
| Canvas Showcase | `canvas-showcase` | supported | `canvas-showcase` |
| Infinite Canvas | `infinite-canvas` | supported | `infinite-canvas` |
| Shared Canvas | `collab-canvas` | supported | `multiuser-canvas` |
| Image Editor | `image-editor` | supported | `image-editor` |
| Microphone | `microphone` | supported | `microphone` |
| Audio | `audio` | supported | `audio` |
| Music | `music` | supported | `music` |
| System Controls | `system-controls` | experimental | `system-controls` |
| Gallery | `gallery` | experimental | `gallery` |
| Floating UI | `floating-ui` | experimental | `floating-ui` |
| Analytics | `analytics` | experimental | `analytics` |
| Desktop Widgets | `desktop-widgets` | experimental | `desktop-widgets` |
| WGPU | `wgpu` | experimental | `wgpu` |
| Shader Canvas | `shader-canvas` | experimental | `shader-canvas` |
| Model Viewer | `model-viewer` | experimental | `model-viewer` |

Supported modules are generator-tested on pull requests. Experimental
modules carry an experimental marker (`list`, the wizard, and the generated
README), may ship reduced sections, and run nightly single-add/remove
checks on the generator schedule. Every non-core page can be removed
from a generated project and re-added.

## What the selections include

### Core (minimal and every generated project)

- Lifecycle, single-instance guard with deep-link forwarding, custom title bar
- Collapsible sidebar, status bar, Cmd+K command palette, undo/redo
- Error types, error surface, panic hook, render-error boundary, Error Playground
- i18n via `rust-i18n` (`locales/en.yml`; the root starter also ships `zh-CN`)
- File-based logging, tasks, accessibility, connectivity, diagnostics mechanism
- AccessKit bridge where the platform supports it; the wasm build has no bridge

### Standard (root default, shipped starter)

Adds the standard pages above, plus:

- SQLite persistence via `rusqlite` (storage module; absent from minimal)
- JSON config with schema migrations, secure storage through the OS keyring
- Auth mock provider and session handling, notifications with in-app inbox
- Telemetry with off / local / remote modes behind a consent gate
- Native notifications with an in-app toast fallback (tray and global hotkey come with the `platform-pack` feature, included in `full`)

### Addable modules

Canvas, infinite and shared canvas, image editor, audio, microphone,
music, gallery, floating UI, system controls, widgets, wgpu, shader
canvas, model viewer, and analytics. Music transport is page-local
(simulated playback); real audio output is the `audio` module. Heavy
stacks (`wgpu`, `cpal`, `symphonia`, `hound`, tree-sitter grammars,
`rust_socketio`) compile only when their module is enabled. Check your
tree with `just tree-minimal` or `just tree-standard`.

## Architecture

See [docs/architecture.md](docs/architecture.md) for the module layout and
data flow, [docs/features.md](docs/features.md) for the manifest table, and
the plan in
[docs/plans/28-lean-starter-and-scaffold.md](docs/plans/28-lean-starter-and-scaffold.md).

## Marketing Site

The Astro site in [`web/`](web/) runs on Bun and is separate from the desktop app. Boilerplate users who do not want it can delete `web/` and `.github/workflows/deploy-docs.yml` without touching the app.

## Themes

24 built-in themes with hot reloading in dev checkouts: drop a JSON file into `themes/` and it is picked up without a restart, selectable by its JSON `"name"` field (shipped and wasm builds use the embedded set). The set includes Gruvbox, Tokyonight, Catppuccin, Everforest, Solarized, Ayu, Molokai, Jellybeans, Matrix, Fahrenheit, Hybrid, macOS Classic, and High Contrast (dark and light). Custom themes use the same JSON format; see `themes/` for examples.

## License

[MIT](LICENSE)

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for setup, code style, commit format, and the PR process.