# Releasing

What the release workflow builds, how to cut a release, and what the update manifest contains. Local packaging recipes are in [Per-format notes](#per-format-notes).

The latest published release is [v0.2.0](https://github.com/freeoxide/gpui-starter/releases/tag/v0.2.0), with one asset: `GPUI-Starter-0.2.0.dmg` for Apple Silicon. The other formats below are built by `release.yml` for the next release and cannot be downloaded yet.

## Package layout

The release binary is `gpui-starter` from the root package, built with default features (the `standard` selection, see [features.md](features.md)). That selection has no tray (`platform-pack`) and no updater (`updater`). The binary keeps the app id `com.gpui-starter.app` and the URL scheme `gpui-starter://`.

Do not point a release at a demo wrapper. The showcase (`--all-features`, `demo/full`) and `demo/simple` are not shipped.
Release-path builds name the package explicitly:

- `release.yml` runs `cargo build --release --locked -p gpui-starter` in each platform job, with `--target` where needed.
- `scripts/build-deb.sh`, `build-rpm.sh` and `build-windows-portable.sh` run the same command.
- The Flatpak manifest, `packaging/flatpak/com.gpui-starter.app.yml`, adds `--features notifications-portal`.
- `ci.yml` builds master debug binaries with `cargo build -p gpui-starter --features artifact --locked`.

## The 18 release assets

A run of the current `release.yml` uploads these files.

`<ver>` is the release version, for example `0.2.1`. macOS, AppImage, Flatpak and Windows names use the `GPUI-Starter-` prefix. Tarball, deb and rpm names use lowercase `gpui-starter`.

| Asset | Platform | Installs via | Install |
|---|---|---|---|
| `GPUI-Starter-<ver>.dmg` | macOS, universal (aarch64 + x86_64); the default download | drag from the mounted DMG to Applications | `open GPUI-Starter-<ver>.dmg` |
| `GPUI-Starter-<ver>-aarch64.dmg` | macOS Apple Silicon | same | `open GPUI-Starter-<ver>-aarch64.dmg` |
| `GPUI-Starter-<ver>-x86_64.dmg` | macOS Intel | same | `open GPUI-Starter-<ver>-x86_64.dmg` |
| `gpui-starter-<ver>-x86_64-linux.tar.gz` | Linux x86_64, PKGBUILD inside | run in place, no root | `tar -xzf <file> && cd gpui-starter && ./install-linux.sh` |
| `gpui-starter-<ver>-aarch64-linux.tar.gz` | Linux aarch64, PKGBUILD inside | run in place, no root | `tar -xzf <file> && cd gpui-starter && ./install-linux.sh` |
| `gpui-starter_<ver>-1_amd64.deb` | Linux amd64 | apt / dpkg | `sudo apt install ./gpui-starter_<ver>-1_amd64.deb` |
| `gpui-starter_<ver>-1_arm64.deb` | Linux arm64 | apt / dpkg | `sudo apt install ./gpui-starter_<ver>-1_arm64.deb` |
| `gpui-starter-<ver>-1.x86_64.rpm` | Linux x86_64 | dnf / rpm / zypper | `sudo dnf install ./gpui-starter-<ver>-1.x86_64.rpm` |
| `gpui-starter-<ver>-1.aarch64.rpm` | Linux aarch64 | dnf / rpm / zypper | `sudo dnf install ./gpui-starter-<ver>-1.aarch64.rpm` |
| `GPUI-Starter-<ver>-x86_64.AppImage` | Linux x86_64 | self-contained | `chmod +x <file> && ./<file>` |
| `GPUI-Starter-<ver>-x86_64.AppImage.zsync` | delta index for the AppImage above | AppImageUpdate | not installed manually |
| `GPUI-Starter-<ver>-aarch64.AppImage` | Linux aarch64 | self-contained | `chmod +x <file> && ./<file>` |
| `GPUI-Starter-<ver>-aarch64.AppImage.zsync` | delta index | AppImageUpdate | not installed manually |
| `GPUI-Starter-<ver>-x86_64.flatpak` | Linux x86_64 | flatpak (the bundle embeds the runtime repo) | `flatpak install --user ./GPUI-Starter-<ver>-x86_64.flatpak` |
| `GPUI-Starter-<ver>-x86_64-windows.exe` | Windows x86_64 | nothing; run directly | download and run (also the `windows-x86_64` entry in the update manifest) |
| `GPUI-Starter-<ver>-x86_64-windows.zip` | Windows x86_64 portable | unzip | `Expand-Archive <file>`, then run `gpui-starter.exe` |
| `GPUI-Starter-<ver>-x86_64-windows-setup.exe` | Windows x86_64 | Inno Setup, per-user, no admin | run the installer |
| `SHA256SUMS.txt` | all | checksums for the 17 files above | `sha256sum -c SHA256SUMS.txt` |

`install-linux.sh` installs the desktop entry and icons for the current user under the XDG data directory. It does not link the binary, so link it into `~/.local/bin` yourself if you want it on `PATH`. The tarball ships the hicolor icon set as `hicolor/` beside the binary, and the script uses that first, so every icon size is installed.

The build jobs also write `.sha256` sidecars. The release uploads only `SHA256SUMS.txt`.

## Debug builds (`latest` release)

Each push to master that changes the app runs the `publish-latest` job in `.github/workflows/ci.yml`. It moves the `latest` tag and replaces three assets on the `latest` prerelease:

- `gpui-starter-macos-arm64-debug-app.zip`: an ad-hoc signed `GPUI Starter.app` with `NSMicrophoneUsageDescription` in its Info.plist.
- `gpui-starter-linux-x86_64-debug.tar.gz`: the same layout as the release tarball.
- `gpui-starter-windows-x64-debug.exe`: the debug exe with the icon embedded by `build.rs`.

`web/src/lib/downloads.ts` maps the download buttons to these names. Rename them only together with that file.

## Cutting a release

### Trigger

Give the new version its `CHANGELOG.md` heading in the commit you tag, not earlier. The website reads its version from the newest heading, so an early heading names a release that does not exist yet.

`release.yml` runs on a pushed `v*` tag or on `workflow_dispatch` with a `version` input. The `version` job requires tag pushes to be ancestors of `origin/master`, runs the version through `scripts/normalize-version.sh` (stripping one leading `v` and requiring `X.Y.Z`), and compares the result with `version` in `Cargo.toml`. Bump `Cargo.toml` before tagging, because the deb and rpm filenames embed that version.

The justfile release recipes target the fork `hmziqagent/gpui-starter` through the `fork` remote. The update URL baked into a binary comes from the repository that runs the workflow.

### justfile release recipes

| Recipe | What it does |
|---|---|
| `just force-release [version]` | Moves the tag (default: latest `v*` tag) to HEAD, then deletes and re-pushes it to the fork to start a tag-push run. Commit first: the tag points at a commit, not at your working tree. |
| `just dispatch-release [version] [ref]` | Runs the workflow with `gh workflow run` on `ref` (default `feat/linux-infra`) without moving a tag. |
| `just watch-release [runid]` | Watches the latest Release run, or `runid`. Exits non-zero if the run fails. |
| `just release-runs [limit]` | Lists recent Release runs on the fork. |

`publish-release` needs `ci-passed`, which runs only on a tag push. A dispatched run therefore builds the artifacts and skips publishing. Only `just force-release` publishes.

Re-publishing a tag is an upsert. `softprops/action-gh-release` replaces the assets and regenerates the notes on the existing release, so delete nothing by hand.

### Pipeline

| Job | Runner | Produces |
|---|---|---|
| version | ubuntu-24.04 | normalized release version and tag ancestor check on `origin/master` |
| build-macos | macos-latest, both arches | universal, aarch64 and x86_64 `.app`; three DMGs |
| build-linux | matrix: ubuntu-24.04 (x86_64), ubuntu-24.04-arm (aarch64) | tarball with generated PKGBUILD, AppImage and `.zsync`, deb, rpm |
| build-windows | windows-2025 | bare exe, portable zip, Inno Setup installer |
| build-flatpak | ubuntu-24.04, container `ghcr.io/flathub-infra/flatpak-github-actions:freedesktop-25.08` (pinned by digest) with `--privileged` | x86_64 `.flatpak` bundle |
| ci-passed | ubuntu-24.04 (tag push only) | verifies `ci.yml` push run succeeded for the tagged commit |
| publish-release | ubuntu-24.04; needs `version`, the four build jobs, and `ci-passed` | `SHA256SUMS.txt`, the GitHub Release, `manifest.json` pushed to gh-pages |

Link steps on Windows run in pwsh, not Git Bash (see the note in the build-windows job). That job sets `CARGO_HOME` to `C:\cargo` to keep build paths under MAX_PATH.

### Secrets

| Secret | Used for | When absent |
|---|---|---|
| `APPLE_DEV_CERT_P12` + `APPLE_DEV_CERT_PASSWORD` | importing the certificate and signing | the app is ad-hoc signed (`codesign --sign -`) |
| `APPLE_SIGNING_IDENTITY` | codesign identity | `Developer ID Application` |
| `APPLE_ID` + `APPLE_APP_PASSWORD` + `APPLE_TEAM_ID` | notarization and stapling | notarization is skipped unless `APPLE_DEV_CERT_P12` and `APPLE_ID` are both set |
| `UPDATE_SIGNING_KEY` | Ed25519 signing in `scripts/generate-manifest.sh` | required. The script refuses to run, so `publish-release` fails at the manifest step, after the assets are uploaded |
| `GITHUB_TOKEN` | release API and gh-pages push | automatic |

The release workflow has no Windows signing step. Windows builds are unsigned.

One-time manual step: enable GitHub Pages on the `gh-pages` branch. Until then the manifest URL does not resolve.

### Update URL policy

`GPUI_UPDATE_MANIFEST_URL` is read at compile time by `option_env!` in `src/services/updater/types.rs`, which compiles only with the `updater` feature. Release builds do not enable that feature, so the URL currently has no effect in them. The build scripts still enforce this policy:

- Set: the macOS build job, the AppImage, and the Windows builds. `build-appimage.sh` and `build-windows-portable.sh` refuse to run without it.
- Unset: the tarball, deb, rpm and Flatpak builds. `build-deb.sh`, `build-rpm.sh` and `build-flatpak.sh` refuse to run with it set. The workflow runs them under `env -u`.

### Update manifest

`manifest.json` on gh-pages has three rows, keyed like `platform_key()` in `src/services/updater/types.rs`:

- `macos-aarch64` and `macos-x86_64` both point at the universal DMG, which has one signature.
- `windows-x86_64` points at the bare exe, because the swap code replaces a single file, not an archive.

There is no Linux row. The AppImage embeds zsync update information for AppImageUpdate instead.

What the in-app updater does with the manifest, and what it does not do, is in [security.md](security.md#updates). Any HTTPS URL can serve the manifest. gh-pages is the default host.

`scripts/generate-manifest.sh` builds the manifest from the GitHub Release assets, and `publish-release` pushes it to gh-pages:

```jsonc
{
  "version": "0.2.1",              // semver of the release
  "release_notes": "...",          // shown to the user
  "platforms": {
    "<os>-<arch>": {               // see platform_key()
      "url": "https://.../asset",
      "signature": "<base64>",     // Ed25519 over the asset's SHA-256
      "size": 0                    // bytes
    }
  }
}
```

Rotating the trust anchor means replacing `src/services/updater_public_key.bin` and setting a matching `UPDATE_SIGNING_KEY` in CI.

## The generator CLI

The CLI is the crate `gpui-starter`, the same name as the app in this repo, which is never published. It has its own version in `tools/cli/Cargo.toml` and its own `cli-v*` tags. `.github/workflows/cli-release.yml` builds it for macOS, Linux and Windows on arm64 and x86_64, each on a runner of that system and CPU. Each archive holds one binary with the CLI, the wizard and the desktop app. The Linux one links to the system GTK 4.14 and glibc 2.39, as NSH's own Linux packages do. On a tag push it uploads the archives and their `.sha256` files to two GitHub releases: `cli-v<version>`, and `cli-latest`, which always holds the newest build. Neither is marked as the repository's latest release.

The install commands work once these are published. npm and crates.io need [trusted publishing](#first-publish), and Homebrew needs the [tap setup](#homebrew-tap).

| Install | Served by |
|---|---|
| `curl -fsSL https://gpui-starter.freeoxide.com/install.sh \| sh` | `web/public/install.sh`, downloads from `cli-latest` |
| `irm https://gpui-starter.freeoxide.com/install.ps1 \| iex` | `web/public/install.ps1`, same |
| `cargo install gpui-starter` | crates.io |
| `cargo binstall gpui-starter` | crates.io metadata; binaries from `cli-v<version>` |
| `npx gpui-starter@latest new my-app` | npm: one package with a launcher and the binary for every platform |
| `brew install freeoxide/tap/gpui-starter` | `freeoxide/homebrew-tap`; binaries from `cli-v<version>`, macOS and Linux |

To release, set the new version in `tools/cli/Cargo.toml` and `Cargo.lock`, merge, then push a matching tag:

```sh
git tag cli-v0.1.1
git push origin cli-v0.1.1
```

The workflow rejects a tag that does not match the crate version or is not on `master`. It runs only on `cli-v*` tags and `workflow_dispatch`; dispatched runs build and package all six targets without publishing.

### First publish

npm and crates.io accept trusted publishing only for packages that already exist, so the first version of each went up by hand. Later versions are published by the workflow, without stored tokens.

Both registries need a trusted publisher for `gpui-starter`, set in the package's settings:

| Field | npm | crates.io |
|---|---|---|
| Repository | `freeoxide/gpui-starter` | `freeoxide/gpui-starter` |
| Workflow | `cli-release.yml` | `cli-release.yml` |
| Environment | `npm` | `crates-io` |

The two GitHub environments accept only `cli-v*` tags:

```sh
for env in npm crates-io; do
  gh api -X PUT "repos/freeoxide/gpui-starter/environments/$env" --input - <<'EOF'
{"deployment_branch_policy":{"protected_branches":false,"custom_branch_policies":true}}
EOF
  gh api -X POST "repos/freeoxide/gpui-starter/environments/$env/deployment-branch-policies" -f name='cli-v*' -f type=tag
done
```

The publish jobs skip versions that a registry already has, so a failed run can be retried with `gh run rerun <run-id> --failed`.

The crate cannot be published from `tools/cli` directly, because it embeds starter source from outside its folder. `scripts/stage-cli-crate.sh` copies that source in.

### Homebrew tap

The `homebrew` job runs after the GitHub release. It builds the formula with `packaging/homebrew/formula.sh` and commits `Formula/gpui-starter.rb` to `freeoxide/homebrew-tap` when the content changes. An owner of the `freeoxide` organization sets it up once, before the first tag:

1. Create the public repository `freeoxide/homebrew-tap` with a README, so it has a default branch.
2. Create a fine-grained personal access token with `freeoxide` as resource owner, access to `freeoxide/homebrew-tap` only, and the repository permission Contents: read and write. Replace it before it expires.
3. Add it to `freeoxide/gpui-starter` as the Actions secret `HOMEBREW_TAP_TOKEN`.
4. Set the repository variable `CLI_PUBLISH_HOMEBREW` to `true`.

If the tag was pushed before this setup, write the formula by hand: check out that tag, download its assets with `gh release download cli-v<version> --dir dist`, run `./packaging/homebrew/formula.sh dist > gpui-starter.rb` and commit the file to `Formula/` in the tap.

## Per-format notes

Recipes that build one format locally:

| Recipe | What it does | Prerequisites |
|---|---|---|
| `deb` | Builds the `.deb` with `./scripts/build-deb.sh`. | `cargo-deb`, `patchelf`. `GPUI_UPDATE_MANIFEST_URL` must be unset. |
| `rpm` | Builds the `.rpm` with `./scripts/build-rpm.sh`. | `cargo-generate-rpm`, `patchelf`. `GPUI_UPDATE_MANIFEST_URL` must be unset. |
| `appimage` | Builds the AppImage with `./scripts/build-appimage.sh`. | `patchelf`, `curl`, `file`, `desktop-file-utils`, `zsync`. `GPUI_UPDATE_MANIFEST_URL` must be set. |
| `flatpak` | Builds the local `.flatpak` bundle with `./scripts/build-flatpak.sh`. | `flatpak`, `flatpak-builder`, `flatpak-cargo-generator`. `GPUI_UPDATE_MANIFEST_URL` must be unset. |
| `win-portable` | Builds the portable `.exe` and `.zip` with `./scripts/build-windows-portable.sh`. | Git Bash on Windows. `GPUI_UPDATE_MANIFEST_URL` must be set. |
| `win-installer` | Builds the Inno Setup installer with `./scripts/build-windows-installer.sh`. | Run `win-portable` first. `ISCC` must be on `PATH`. |

### Linux tarball

The tarball holds the binary and a `lib/` directory of bundled non-glibc shared libraries (Wayland, XCB, the Vulkan loader). The rpath is `$ORIGIN/lib`, and glibc comes from the host. The build runs on ubuntu-24.04, so the glibc floor is 2.39.

The tarball also contains a generated `PKGBUILD` (`scripts/gen-pkgbuild.sh`). Its `package()` step rewrites the rpath to `$ORIGIN/../lib/gpui-starter` for the `/usr/bin` and `/usr/lib/gpui-starter` layout, so `makepkg` needs `patchelf`. This repo does not publish an AUR package.

### deb

cargo-deb 3.8.0 builds the deb from `[package.metadata.deb]` in `Cargo.toml`. It installs `/usr/bin/gpui-starter` and the bundled libraries under `/usr/lib/gpui-starter`, with rpath `$ORIGIN/../lib/gpui-starter`. `Depends` is `$auto`, and `Suggests` is `mesa-vulkan-drivers`, the one driver that is not bundled. The deb has no maintainer scripts.

### rpm

cargo-generate-rpm 0.21.0 builds the rpm from `[package.metadata.generate-rpm]`, with the same file layout as the deb. Requires come from the tool's auto-detection. The rpm is not signed.

### AppImage

`scripts/build-appimage.sh` wraps the tarball layout with linuxdeploy and its AppImage plugin. Both are pinned by SHA-256. The AppRun script is `packaging/appimage/AppRun`. The script refuses to run unless `GPUI_UPDATE_MANIFEST_URL` is set.

Update information defaults to `gh-releases-zsync|hmziqagent|gpui-starter|latest|GPUI-Starter-*-<arch>.AppImage.zsync`. Override it with `APPIMAGE_UPDATE_INFORMATION`. The `.zsync` file enables delta updates in AppImageUpdate.

Running the AppImage needs FUSE 2. Ubuntu 22.04 and later do not install it by default. Install `libfuse2` (`libfuse2t64` on 24.04), or run the file with `--appimage-extract-and-run`.

### Flatpak

The Flatpak is a local bundle, not a Flathub package. Publishing to Flathub would need a different app id (see open decisions).

The manifest is `packaging/flatpak/com.gpui-starter.app.yml`. It uses runtime `org.freedesktop.Platform` 25.08 and builds with `--features notifications-portal`, so notifications go through the XDG portal. The bundle embeds the Flathub runtime repo, so `flatpak install --user` can fetch the runtime. The build is x86_64 only, and the bundle is unsigned.

### macOS

The universal DMG is built with `lipo` from the aarch64 and x86_64 apps. Per-architecture DMGs ship alongside it. The icon, `assets/app-icon/gpui-starter.icns`, is committed, so CI needs no icon tools.

With no `APPLE_*` secrets, the apps are ad-hoc signed. With the certificate set, they are Developer ID signed. With the Apple ID set as well, they are notarized. Every release `Info.plist` contains `NSMicrophoneUsageDescription`, which the microphone page needs.

### Windows

The installer is `packaging/windows/gpui-starter.iss`. It installs per user (`PrivilegesRequired=lowest`) and needs no admin rights. It registers no protocol or file association. The app writes its own Start Menu shortcut. That shortcut carries the AppUserModelID `com.gpui-starter.app`, and Windows drops toasts without it. The app registers `gpui-starter://` under HKCU only when built with `platform-pack`, so release builds do not.

The installer AppId is `uuid5(DNS, "com.gpui-starter.app")`, which is `0DCC0A2C-DA4B-5462-97E5-882EB5929259`. Never change it. A new GUID makes Inno treat the install as a different app, so upgrades would install side by side.

The portable zip holds `gpui-starter.exe`, `LICENSE` and `README.md`. The bare exe is its own asset because the update manifest points at it. `build.rs` embeds the exe icon through winresource.

The known updater gap on Windows, and the Azure Artifact Signing path, are described in [packaging/windows/README.md](../packaging/windows/README.md).

### Nix

`flake.nix` builds from source at any commit. Its `postFixup` adds the Vulkan loader and Wayland to the RUNPATH. The repo has no `flake.lock`, so run `nix flake lock` once before building.

## Runtime icon behavior

The icon sources are `assets/app-icon/` (the hicolor set, `.icns` and `.ico`), `resources/gpui-starter.png` and `wasm/icons/`.

- Linux notifications: the notify-rust backend sends the `desktop-entry` hint and an icon path. It uses the first existing file from `../share/icons/hicolor` (deb, rpm and AppImage layouts), `hicolor/` beside the binary (tarball), then `resources/gpui-starter.png`.
- Flatpak notifications: the `notifications-portal` feature sends them through the XDG portal.
- Linux tray: none. `src/shell/tray/` has macOS and Windows modules only.
- Linux windows: the window `app_id` is `gpui-starter`. It matches `StartupWMClass` and `Icon` in the desktop file.
- macOS tray (`platform-pack` builds): a template image, so macOS recolors it for light, dark and highlighted states.
- Windows tray (`platform-pack` builds): the embedded hicolor PNG. Toasts use the AppUserModelID shortcut described above.
- Web: `wasm/icons/` holds the branded SVG, 192, 512, maskable 512 and apple-touch renders.

## Open decisions

- Release builds bake in an update URL but do not enable `updater`. Either enable the feature in the release build or drop the URL.
- On Windows an update swap would fail. `rename_binary` in `src/services/updater/apply.rs` renames onto the running exe, which Windows refuses. The fix plan is in [packaging/windows/README.md](../packaging/windows/README.md).
- CI never runs `scripts/gen-icons.sh`, and its real-tool path is untested. Releases use the committed icon files.
- Flathub needs a different app id. Renaming `com.gpui-starter.app` is a project decision, not a packaging detail.
- `resources/com.gpui-starter.app.metainfo.xml` has no screenshots. Flathub expects them.
- The `linux-native` keyring backend (kernel keyutils) has not been checked inside the Flatpak sandbox.
- Snap is not built.
- winget is not submitted. The steps are in [packaging/windows/README.md](../packaging/windows/README.md).
- The AppImage update information points at the `hmziqagent` fork's latest release. Override `APPIMAGE_UPDATE_INFORMATION` if releases move.
- The glibc floor is the ubuntu-24.04 host's glibc 2.39. Lowering it needs a different build host.
- The version is out of step. `Cargo.toml` and the metainfo say 0.2.1, and `CHANGELOG.md` goes from 0.2.0 to Unreleased, with no 0.2.1 entry. Reconcile before tagging.
- The Inno `AppPublisherURL` and support URL point at `freeoxide/gpui-starter`, but releases run from the fork.
- `flatpak-cargo-generator` is installed unpinned in `scripts/build-flatpak.sh` (`release.yml` pins `0.1.5`).
