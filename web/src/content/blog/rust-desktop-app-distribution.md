---
title: "Rust desktop app distribution: sign and package"
description: "Package a Rust desktop app for macOS, Windows and Linux: Developer ID signing, notarized DMGs, Inno Setup installers, deb, AppImage and signed updates."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, distribution, guide]
draft: false
---

To distribute a Rust desktop app, ship a signed and notarized DMG on macOS, a signed installer on Windows, and a `.deb` or AppImage on Linux. `cargo build --release` gives you only the executable. Icons, metadata, signatures and install steps come from platform tools.

This post walks through each platform with the scripts in GPUI Starter. The latest published release of the template, v0.2.0, contains one file: a DMG for Apple Silicon. The other formats are produced by the scripts and by `.github/workflows/release.yml`, but have not been published yet. For automating all of this, see [CI/CD for Rust desktop apps](/blog/rust-desktop-ci-cd-guide/).

## Formats and scripts

| Platform | Format | Script in `scripts/` |
|---|---|---|
| macOS | `.app` bundle | `create-release-app.sh` |
| macOS | DMG | `create-dmg.sh` |
| Windows | `.exe` and zip | `build-windows-portable.sh` |
| Windows | Inno Setup installer | `build-windows-installer.sh` |
| Debian, Ubuntu | `.deb` | `build-deb.sh` |
| Fedora, RHEL | `.rpm` | `build-rpm.sh` |
| Any Linux | AppImage | `build-appimage.sh` |
| Any Linux | Flatpak | `build-flatpak.sh` |

## Build a macOS app bundle

A bundle is a folder with a fixed layout:

```tree
My App.app/
  Contents/
    Info.plist
    MacOS/My App
    Resources/my-app.icns
```

`Info.plist` needs at least the bundle identifier, executable name, version and icon. Add a usage string for each protected resource, such as `NSMicrophoneUsageDescription`, or macOS ends the app when it asks for access.

To support both Mac architectures with one file, build twice and join the results:

```sh
cargo build --release --target aarch64-apple-darwin
cargo build --release --target x86_64-apple-darwin
lipo -create \
  target/aarch64-apple-darwin/release/my-app \
  target/x86_64-apple-darwin/release/my-app \
  -output "My App.app/Contents/MacOS/My App"
```

## Sign and notarize on macOS

Apple requires [notarization](https://developer.apple.com/documentation/security/notarizing-macos-software-before-distribution) for Developer ID software from macOS 10.15 on. You need a paid Apple Developer Program membership and a Developer ID Application certificate.

Sign with the hardened runtime and a timestamp. Notarization rejects builds without them:

```sh
codesign --force --options runtime --timestamp \
  --sign "Developer ID Application: Your Company (TEAMID)" \
  "My App.app"
codesign --verify --deep --strict --verbose=2 "My App.app"
```

If the bundle contains frameworks or helper programs, sign those first and the outer app last. GPUI Starter's workflow signs with `--deep`, which is enough for its single executable. Apple advises against `--deep` for signing nested code, because it applies the same options to everything.

Build the DMG from the signed app, submit it, and attach the ticket:

```sh
hdiutil create -volname "My App" -srcfolder staging -ov -format UDZO MyApp.dmg
xcrun notarytool submit MyApp.dmg \
  --apple-id "$APPLE_ID" --team-id "$APPLE_TEAM_ID" \
  --password "$APPLE_APP_PASSWORD" --wait
xcrun stapler staple MyApp.dmg
```

`APPLE_APP_PASSWORD` is an app-specific password, not your account password. Stapling lets Gatekeeper check the DMG without a network connection. If Apple rejects the build, `xcrun notarytool log <submission-id>` with the same credentials lists each problem.

An ad-hoc signature (`codesign --sign -`) lets the app run on the machine that built it. Users who download it still see a Gatekeeper block.

## Sign on Windows

SmartScreen warns about downloads it does not recognize. Signing gives the file a publisher and lets reputation carry over between releases. It does not remove the warning on day one. Microsoft states that [EV certificates no longer give instant reputation](https://learn.microsoft.com/en-us/windows/apps/package-and-deploy/distribution-feature-status), so do not pay for one for that reason alone.

Publicly trusted code signing certificates issued since 1 March 2026 last [at most 460 days](https://cabforum.org/working-groups/code-signing/requirements/). Plan for renewals. A cloud service such as Azure Artifact Signing avoids handling a hardware token in CI.

With `signtool` from the Windows SDK, in PowerShell:

```powershell
signtool sign /fd SHA256 /tr http://timestamp.digicert.com /td SHA256 /a my-app.exe
signtool verify /pa /v my-app.exe
```

The timestamp keeps the signature valid after the certificate expires. Sign the program before you package it, then sign the installer.

GPUI Starter's Windows builds are unsigned. Its installer script supports signing if you pass `/DSignToolName` to Inno Setup. `packaging/windows/README.md` explains how.

## Make a Windows installer

The template uses [Inno Setup](https://jrsoftware.org/isinfo.php) with `packaging/windows/gpui-starter.iss`. It installs per user, under `%LOCALAPPDATA%\Programs`, so it needs no administrator rights.

When you copy that file, generate your own `AppId` and never change it. Windows treats a new id as a different app, and an upgrade would install next to the old version.

A `build.rs` step embeds the icon in the `.exe`. Also set `windows_subsystem = "windows"` in release builds, or a console window opens with the app.

## Package for Linux

The oldest system you support decides where you build. A binary built on Ubuntu 24.04 needs glibc 2.39 or later. Build on an older image if you need to support older distributions.

**Debian package.** `cargo-deb` reads metadata from `Cargo.toml`:

```toml
[package.metadata.deb]
maintainer = "Your Company <packages@example.com>"
depends = "$auto"
assets = [
    ["target/release/my-app", "usr/bin/my-app", "755"],
    ["resources/my-app.desktop", "usr/share/applications/my-app.desktop", "644"],
]
```

`$auto` works out library dependencies from the binary. The template bundles non-glibc libraries, so run its `scripts/build-deb.sh` instead of calling `cargo deb` directly.

**AppImage.** One file that runs on many distributions. Most AppImages need FUSE 2, which newer systems do not install by default. On Ubuntu 24.04, install `libfuse2t64`, or run the file with `--appimage-extract-and-run`.

**Flatpak.** Apps run in a sandbox and use portals for files and notifications. Test those paths separately.

For each format, install a `.desktop` file and icons in several sizes, or the app will not show up properly in menus.

## Deliver updates

An update check downloads a small manifest and compares versions. This is the format the template uses:

```json
{
  "version": "1.2.0",
  "release_notes": "Fixes a crash when opening large files.",
  "platforms": {
    "macos-aarch64": {
      "url": "https://example.com/MyApp-1.2.0.dmg",
      "signature": "<base64 Ed25519 signature>",
      "size": 12345678
    }
  }
}
```

The signature covers the SHA-256 of the download, not the manifest. HTTPS protects the manifest in transit, but someone who controls the host could still point clients at an older signed file. Refuse any version that is not newer than the running one.

GPUI Starter covers only parts of this. With the opt-in `updater` feature, the app checks the manifest and tells the user about a new version. It does not download the file. At startup it can apply a swap that something else has staged, after checking the Ed25519 signature and that the version is newer. See [auto-updater](/docs/auto-updater/) before you rely on it.

If you publish through Homebrew, winget, a Flatpak repository or an apt repository, let that channel handle updates.

## Check before you publish

- Test the downloaded file, not the one on your build machine. macOS and Windows treat downloads differently.
- Use a clean virtual machine for each platform, without Rust or developer tools.
- Upgrade from the previous version, and check that settings survive.
- Publish SHA-256 checksums.
- Keep signing keys out of the repository, and back up the update key. If you lose it, installed apps cannot accept another update.

## Related pages

- [Auto-updater](/docs/auto-updater/)
- [Rust desktop security guide](/blog/rust-desktop-security-guide/)
- [Getting started](/docs/getting-started/)
