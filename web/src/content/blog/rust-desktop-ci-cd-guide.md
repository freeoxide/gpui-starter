---
title: "CI/CD for Rust Desktop Apps with GitHub Actions"
description: "Set up GitHub Actions for a Rust desktop app: check and test on three platforms, cache builds, sign and notarize macOS releases, and publish a manifest."
date: 2026-06-05
updated: 2026-12-22
tags: [Rust, CI/CD, guide]
draft: false
---

A CI/CD setup for a Rust desktop app needs two GitHub Actions workflows. The first checks and tests each push on macOS, Linux and Windows. The second runs on a version tag, builds and signs the packages, and publishes a release. This post shows both, based on `.github/workflows/ci.yml` and `release.yml` in GPUI Starter.

For what goes into each package, and how signing works, read [Rust desktop app distribution](/blog/rust-desktop-app-distribution/).

## Check on all three platforms

Platform code sits behind `cfg(target_os = ...)`, so a check on Linux never compiles your macOS or Windows code. Run at least `cargo check` on each one:

```yaml
name: CI

on:
  push:
    branches: [main]
  pull_request:

permissions:
  contents: read

env:
  CARGO_TERM_COLOR: always

jobs:
  check:
    strategy:
      fail-fast: false
      matrix:
        os: [macos-latest, ubuntu-24.04, windows-latest]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v7
      - if: runner.os == 'Linux'
        run: ./scripts/install-linux-deps.sh
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: clippy
      - uses: Swatinem/rust-cache@v2
        with:
          save-if: ${{ github.ref == 'refs/heads/main' }}
      - run: cargo clippy --all-features --locked -- -D warnings
      - run: cargo test --locked

  fmt:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@v7
      - uses: dtolnay/rust-toolchain@stable
        with:
          components: rustfmt
      - run: cargo fmt --check
```

`--locked` fails the build if `Cargo.lock` is out of date. `fail-fast: false` lets the other platforms finish when one fails, so you see every problem in one run.

GPUI needs development libraries on Linux for windowing, fonts and input. `scripts/install-linux-deps.sh` in the template installs them on Ubuntu.

### What GPUI Starter checks

The template splits this into separate jobs: `check`, `clippy` and `test` variants per platform, plus `fmt`, `check-wasm`, `check-minimal` and `check-demo`. `check-minimal` builds with `--no-default-features`, which finds code that forgot to declare its feature.

It pins the toolchain to `nightly-2026-10-31`, because the browser build needs a nightly feature. If you use nightly, pin a date. A floating nightly can break the build on a day when you changed nothing. The template's `release.yml` still uses unpinned nightly, so pin that too if you copy it.

## Cache dependencies

A GPUI app has a large dependency tree, and a cold build takes far longer than one with a warm cache. `Swatinem/rust-cache` stores dependency builds and leaves out your own crate.

GitHub [limits caches](https://docs.github.com/en/actions/reference/workflows-and-actions/dependency-caching) to 10 GB per repository by default. It evicts the least recently used entries over that limit, and anything unused for 7 days. Two settings help:

- **Save from the main branch only.** Pull requests can read the main branch's cache, but other branches cannot read theirs. `save-if` stops them from filling the quota.
- **Use separate keys for debug and release.** Their build outputs cannot be shared.

If a job runs out of memory, lower `CARGO_BUILD_JOBS`. The template sets it to 2 for its heavy jobs, which is slower but stable. `CARGO_INCREMENTAL=0` makes the cache smaller.

On Windows, long paths under the default Cargo directory can exceed the path limit. The template moves `CARGO_HOME` to `C:\cargo` in that job.

## Start a release from a tag

```yaml
on:
  push:
    tags: ["v*"]
  workflow_dispatch:
    inputs:
      version:
        description: "Version to release"
        required: true
        type: string

permissions:
  contents: write
```

Compare the tag with `Cargo.toml` first, and stop if they differ. Otherwise the file name and the version shown in the app can disagree:

```sh
TAG_VERSION="${GITHUB_REF_NAME#v}"
CARGO_VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"
[ "$TAG_VERSION" = "$CARGO_VERSION" ] || {
  echo "Tag $TAG_VERSION does not match Cargo.toml $CARGO_VERSION" >&2
  exit 1
}
```

Build each platform in its own job on its own runner, and upload the results as artifacts. One last job downloads them all and creates the release. That way a failed Windows build cannot leave a release with only macOS files.

## Import the macOS certificate

Store the certificate as a base64 secret. On the runner, import it into a temporary keychain:

```yaml
- name: Import signing certificate
  env:
    CERT_P12: ${{ secrets.APPLE_DEV_CERT_P12 }}
    CERT_PASSWORD: ${{ secrets.APPLE_DEV_CERT_PASSWORD }}
  run: |
    CERT="$RUNNER_TEMP/cert.p12"
    KEYCHAIN="$RUNNER_TEMP/signing.keychain-db"
    KEYCHAIN_PASSWORD="$(openssl rand -hex 16)"
    echo "$CERT_P12" | base64 --decode > "$CERT"

    security create-keychain -p "$KEYCHAIN_PASSWORD" "$KEYCHAIN"
    security set-keychain-settings -lut 21600 "$KEYCHAIN"
    security unlock-keychain -p "$KEYCHAIN_PASSWORD" "$KEYCHAIN"
    security import "$CERT" -P "$CERT_PASSWORD" -A -t cert -f pkcs12 -k "$KEYCHAIN"
    security set-key-partition-list -S apple-tool:,apple: \
      -k "$KEYCHAIN_PASSWORD" "$KEYCHAIN"
    security list-keychains -d user -s "$KEYCHAIN" login.keychain-db
    rm "$CERT"
```

Two lines are easy to leave out. Without `set-key-partition-list`, `codesign` waits for a password prompt that nobody can answer. Without `list-keychains`, it cannot find the certificate.

Then sign, build the DMG, and notarize it with `xcrun notarytool submit --wait` and `xcrun stapler staple`. The [distribution guide](/blog/rust-desktop-app-distribution/) has those commands. Set a job timeout, because `--wait` depends on Apple's queue.

## Secrets in the template's release workflow

| Secret | Used for | If missing |
|---|---|---|
| `APPLE_DEV_CERT_P12`, `APPLE_DEV_CERT_PASSWORD` | Signing | The app is ad-hoc signed |
| `APPLE_SIGNING_IDENTITY` | Choosing the certificate | Uses `Developer ID Application` |
| `APPLE_ID`, `APPLE_APP_PASSWORD`, `APPLE_TEAM_ID` | Notarization | Skipped when `APPLE_ID` is not set |
| `UPDATE_SIGNING_KEY` | Update manifest | The last step fails, after the release is already public |

Set `UPDATE_SIGNING_KEY` before your first tag, or remove the manifest step. It is an Ed25519 private key in base64, and its public half is compiled into the app from `src/services/updater_public_key.bin`. Replace that file with your own key.

GitHub does not pass secrets to workflows started by pull requests from forks. Keep signing in the tag workflow.

## Publish the release and manifest

The final job in the template writes `SHA256SUMS.txt`, creates the release with `softprops/action-gh-release`, then runs `scripts/generate-manifest.sh`. That script signs the hash of each update file and writes `manifest.json`, which the job pushes to the `gh-pages` branch. GitHub Pages must be enabled for the app to reach it.

The manifest is published last on purpose. Installed apps should not hear about a version before its files exist. [Auto-updater](/docs/auto-updater/) explains how the app reads it.

The workflow is set up to produce macOS, Linux and Windows packages. So far the only published release is v0.2.0, with one Apple Silicon DMG.

## Test the pipeline safely

- Build debug packages for pull requests, so reviewers can run a change. The template does this in `pr-builds.yml`.
- Try the release workflow in a fork or a private copy before the first real tag.
- Download the finished file and open it on a clean machine. A green workflow does not prove that Gatekeeper accepts the app.
- Pin third-party actions to a commit in workflows that handle signing keys.
- Never move a tag that people may have downloaded. Release a new patch version.

## Related pages

- [Testing](/docs/testing/)
- [Rust desktop testing strategies](/blog/testing-gpui-applications/)
- [Auto-updater](/docs/auto-updater/)
