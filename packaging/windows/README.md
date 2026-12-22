# Windows packaging

Three release artifacts. Each is built on a Windows host with Git Bash, as the `build-windows` job does on the `windows-2025` runner in `.github/workflows/release.yml`.

| Artifact | Builder | Name |
|---|---|---|
| Portable zip | `scripts/build-windows-portable.sh` | `GPUI-Starter-<ver>-x86_64-windows.zip` |
| Bare exe (updater target) | `scripts/build-windows-portable.sh` | `GPUI-Starter-<ver>-x86_64-windows.exe` |
| Installer | `scripts/build-windows-installer.sh` | `GPUI-Starter-<ver>-x86_64-windows-setup.exe` |

Outputs land in `target/release/`, each with a `.sha256` sidecar. Run the portable script first: the installer script packages the exe it builds.

The portable zip holds `gpui-starter.exe`, `LICENSE`, and the repo root `README.md`. The bare exe must stay a release asset of its own. The in-app updater swaps single files, not archives, and the `windows-x86_64` entry in the update manifest points at it.

Both scripts require Git Bash on Windows and do not run on Linux. `build-windows-portable.sh` exits unless `GPUI_UPDATE_MANIFEST_URL` is set, because the updater needs the URL compiled in. `build-windows-installer.sh` exits unless the exe exists and expects Inno Setup 6 (`ISCC.exe`). The `win-portable` and `win-installer` justfile recipes wrap the two scripts.

## Installer design

`packaging/windows/gpui-starter.iss` is modeled on Zed's `zed.iss`.

- Per-user install: `PrivilegesRequired=lowest` with `{autopf}`, which resolves to `%LOCALAPPDATA%\Programs`. The updater can replace files there without elevation. A Program Files install would break it.
- The optional desktop icon task is unchecked by default.
- `SignTool` is active only when `/DSignToolName` is passed (see [Code signing](#code-signing)).

The `AppId` GUID is `uuid5(DNS, "com.gpui-starter.app")`. Never change it. Inno treats a new GUID as a different app, so an upgrade would install side by side.

The installer registers no protocols or file associations. The app does that itself on launch:

- `src/platform/toast_identity.rs` writes `gpui-starter.lnk` to the Start Menu Programs folder with `System.AppUserModel.ID = com.gpui-starter.app`. Windows drops toasts from an AUMID without a matching shortcut. The installer's Start Menu shortcut uses the same file name and AUMID, so the app rewrites that file instead of adding a second entry.
- `src/platform/deep_link_registration.rs` (with the `platform-pack` feature) registers `gpui-starter://` under `HKCU\Software\Classes` for the running exe. The uninstaller does not remove that key, so after uninstall the key can point at a missing exe.

The exe icon comes from `build.rs`, which embeds `assets/app-icon/gpui-starter.ico` through `winresource` when the target is Windows. MSVC builds need `rc.exe` from the Windows SDK. The GHA image has it. On a dev machine without it, `scripts/windows-dev-env.sh --setup` fetches the SDK with xwin.

## Updater on Windows: known gap

`src/services/updater/apply.rs` swaps the new binary in with `std::fs::rename`. Only the macOS path has its own branch. Windows does not allow replacing a running exe, so on Windows the updater verifies a staged build, then fails at the swap. It never downloads the build itself. Treat Windows updates as check-and-verify only until this is fixed.

The fix belongs in `src/`. Rename the running `gpui-starter.exe` to `gpui-starter.exe.old`, move the new exe into place, and delete the `.old` file on the next launch.

## Code signing

Release builds are unsigned. The release also publishes `SHA256SUMS.txt` and a `manifest.json` with an Ed25519 signature for each file. Unsigned exes show a SmartScreen warning until the download builds reputation.

To turn signing on, pass `/DSignToolName=<name>` and `/S<name>=<sign command>` to ISCC. Options:

- Azure Artifact Signing (formerly Trusted Signing): Microsoft-trusted certificates that build SmartScreen reputation. Check current pricing and onboarding rules before you commit. Gate the CI step on the `AZURE_*` secrets.
- A self-made certificate (osslsigncode) adds warnings and builds no reputation. Do not use it.

## winget

Submit after the first stable tagged release and a stable download URL exist. The listing is a PR to `microsoft/winget-pkgs` with `PackageIdentifier` (`Publisher.Package`), `InstallerUrl`, and `InstallerSha256`. winget accepts ZIP portable packages, so point `InstallerUrl` at the portable zip. The hash must match the hosted zip byte for byte. Take it from the release's `.sha256` sidecar.
