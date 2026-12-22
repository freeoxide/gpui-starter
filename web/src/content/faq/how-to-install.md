---
question: "How do I install and run a GPUI Rust desktop app?"
description: "Install Rust nightly-2026-10-31 and your OS's build libraries, clone the gpui-starter repo, then run cargo run. Covers macOS, Linux and Windows."
category: "Getting Started"
order: 3
---

Clone the repo, install the pinned Rust nightly and your OS's system libraries, then run `cargo run`. The default build opens the standard starter with 9 pages.

## Requirements

**Rust** nightly `nightly-2026-10-31`. CI and the justfile pin this date because nightlies from 2026-11-01 on fail to build GPUI with error E0391.

```bash
rustup toolchain install nightly-2026-10-31
rustup default nightly-2026-10-31
```

`rustup default` changes the toolchain for every project. To limit it to this repo, run `rustup override set nightly-2026-10-31` inside the clone instead.

If rustup is not installed, get it from [rustup.rs](https://rustup.rs). Its install command is `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh`.

**System libraries**, by platform:

- **macOS**: Xcode Command Line Tools. Run `xcode-select --install`.
- **Linux, Debian or Ubuntu**: run `scripts/install-linux-deps.sh` from the cloned repo. It installs the compiler, the X11, Wayland and Vulkan headers, the Vulkan loader and the audio headers.
- **Linux, other distros**: the script exits on non-apt systems and prints Fedora and Arch package names to install by hand. Those lists leave out the ALSA and PulseAudio headers that the Debian list has.
- **Windows**: Visual Studio Build Tools with the C++ workload, and Git Bash. In each Git Bash shell, run `. scripts/windows-dev-env.sh` before `cargo`, because Git Bash's own `link.exe` hides the MSVC linker.

macOS is the primary target. [Supported platforms](/faq/supported-platforms/) lists what differs on Linux and Windows.

## Clone and run

```bash
git clone https://github.com/freeoxide/gpui-starter.git gpui-app
cd gpui-app
scripts/install-linux-deps.sh   # Debian or Ubuntu only
cargo run
```

The first `cargo run` compiles GPUI and all other dependencies. Later builds are incremental.

Other feature selections:

```bash
cargo run --no-default-features   # minimal, 4 core pages
cargo run --all-features          # full showcase, 25 pages
cargo run --release               # optimized build for performance testing
```

To generate a project with only the modules you pick, use [`create-gpui-starter`](/docs/cli/) instead of cloning.

## Project layout

| Path | Contents |
|------|----------|
| `src/` | Application code. `main.rs` starts the app. The layers are described in the [Architecture](/docs/architecture/) doc. |
| `themes/` | JSON theme files, embedded at compile time |
| `locales/` | Translations: `en.yml` and `zh-CN.yml` |
| `src/persistence/sqlite/db_migrations.rs` | SQLite schema migrations |
| `Cargo.toml` | Dependencies and feature flags |

## Common build problems

**`linker 'cc' not found` on Linux**: install a C toolchain. `scripts/install-linux-deps.sh` installs gcc and clang. On Debian or Ubuntu, `sudo apt install build-essential` also works.

**Vulkan errors on Linux**: check that the loader is installed with `ldconfig -p | grep libvulkan`. No output means `libvulkan1` is missing. A release binary also needs it at run time.

**macOS: "no developer tools found"**: run `xcode-select --install`. If Xcode is installed and the error stays, run `sudo xcode-select --switch /Applications/Xcode.app/Contents/Developer`.

**Slow first build**: expected. The [Rust GUI best practices guide](/blog/rust-gui-best-practices-2026/) covers keeping compile times manageable.

## Next steps

- [Getting Started](/docs/getting-started/): a tour of the built-in features.
- [Themes](/docs/themes/): customize colors and typography.
- [Architecture](/docs/architecture/): how the modules connect.
