default:
    @just --list

# Pinned to CI's RUST_TOOLCHAIN; floating nightlies regress in gpui-pre-macros.
nightly := "nightly-2026-10-31"

mac *args='':
  ./scripts/run-macos-dev-app.sh {{args}}

fmt:
    cargo sort-derives
    cargo fmt
    taplo fmt
    rumdl fmt .

clippy:
    cargo clippy --workspace --all-features

check:
    cargo check --workspace --all-features

# Web (wasm32-unknown-unknown) support. NIGHTLY is required: the locked
# wasm_thread 0.3.3 (via the gpui web backend) uses
# `#![feature(stdarch_wasm_atomic_wait)]`, rejected on stable.
# Deps are manifest-gated per target in Cargo.toml; the lib source fences
# are the platform-stubbing work's concern. The env script supplies the
# tree-sitter C headers and archiver.
wasm-check:
    bash -c 'source ./scripts/wasm-cc-env.sh && cargo +{{nightly}} check --target wasm32-unknown-unknown -p gpui-starter --lib'

# Build the web artifact (lib cdylib) for wasm-bindgen post-processing.
wasm-build:
    bash -c 'source ./scripts/wasm-cc-env.sh && cargo +{{nightly}} build --target wasm32-unknown-unknown --lib'

# Release web artifact + wasm-bindgen glue into wasm/pkg/ (small .wasm;
# the full release build of the gpui graph takes tens of minutes).
# wasm-opt (binaryen) runs inside build.sh when present; precompress then
# writes .gz/.br siblings + pkg/version.json (drives the SW update cycle).
wasm-release:
    ./wasm/build.sh --release
    node wasm/precompress.mjs

# Build (debug) and serve the wasm harness at http://127.0.0.1:8642/ with the
# COOP/COEP headers the wasm_thread backend needs. Stop with Ctrl-C.
wasm-serve:
    ./wasm/build.sh && ./wasm/serve.sh

test:
    cargo test --workspace --all-features

# Opt-in wall-clock perf lane: the pan-frame budget test is #[ignore]d in the
# default gates because loaded runners fail it on timing, not on code bugs.
perf:
    cargo test -p gpui-starter --lib infinite_canvas::perf -- --ignored --nocapture

test-publish:
    cargo publish --workspace --dry-run --allow-dirty

# Regenerate THIRD-PARTY-NOTICES: crate licenses via cargo-about over
# Cargo.lock plus the assets/ license texts, every input SHA-256-stamped
# so a review shows which licenses ship. Requires cargo-about 0.9.3
# (cargo install cargo-about --version 0.9.3 --locked).
notices:
    ./scripts/notices.sh

# Use local path checkout for gpui-query (for active development of gpui-query;
# branch gpui-pre-0.6 there mirrors the default git rev).
gpui-query-local:
    ./scripts/toggle-gpui-query.sh local

# Use the default git rev of gpui-query (run before committing). Named for
# symmetry; the registry has neither the release fix nor gpui-pre support.
gpui-query-cratesio:
    ./scripts/toggle-gpui-query.sh cratesio

# Show whether gpui-query is using the local path or crates.io.
gpui-query-status:
    ./scripts/toggle-gpui-query.sh status

# ---------------------------------------------------------------------------
# Release operations.
#
# CI runs on the FORK hmziqagent/gpui-starter (remote `fork`), tag-triggered:
# pushing a v* tag fires .github/workflows/release.yml from the tagged commit.
# publish-release uses softprops/action-gh-release@v3, which UPSERTS the GitHub
# Release (replaces assets, regenerates notes) — so a re-trigger updates the
# already-published release in place; no manual release deletion required.
# ---------------------------------------------------------------------------
release-repo    := "hmziqagent/gpui-starter"
release-remote  := "fork"
release-workflow := "release.yml"
# Latest vX.Y.Z tag reachable from HEAD, as a bare version (no leading 'v').
latest-version  := `git describe --tags --abbrev=0 2>/dev/null | sed 's/^v//'`

# Force re-release a version (default: latest tag) built from the current HEAD.
#
# Moves the tag to HEAD, then deletes + re-pushes it to the fork — the reliable
# way to re-fire a tag-push Release event (a bare force-push is not always
# delivered by GitHub). The published release for that version is updated in
# place by action-gh-release.
#
# A tag marks a COMMIT, not your working tree — commit what you want shipped
# BEFORE running this, otherwise it just re-builds the last commit unchanged.
force-release version=latest-version:
    #!/usr/bin/env bash
    set -euo pipefail
    v="$(./scripts/normalize-version.sh "{{version}}")"
    tag="v${v}"
    old="$(git rev-list -n 1 "${tag}" 2>/dev/null || true)"
    echo "==> Force re-release ${tag} on {{release-repo}}"
    echo "    HEAD : $(git rev-parse --short HEAD)  $(git log -1 --format=%s HEAD)"
    if [ -n "${old}" ] && [ "${old}" != "$(git rev-parse HEAD)" ]; then
        echo "    was : $(git rev-parse --short "${old}")  (moving tag -> HEAD)"
        git log --oneline "${old}..HEAD" | sed 's/^/      /'
    fi
    # Point the tag at HEAD (local), then delete + recreate it on the remote so
    # GitHub delivers a fresh tag-push event.
    git tag -f "${tag}" HEAD
    git push {{release-remote}} ":refs/tags/${tag}" 2>/dev/null || true
    git push {{release-remote}} "refs/tags/${tag}"
    echo "==> Triggered. Watch: just watch-release"

# Fire the Release workflow via workflow_dispatch on a ref (default
# feat/linux-infra) for a version, WITHOUT moving any tag. The release is
# UPSERTED. Use this to rebuild from a branch tip when you don't want to
# mutate tags.
dispatch-release version=latest-version ref='feat/linux-infra':
    #!/usr/bin/env bash
    set -euo pipefail
    v="$(./scripts/normalize-version.sh "{{version}}")"
    echo "==> Dispatch {{release-workflow}} (version=${v}, ref={{ref}}) on {{release-repo}}"
    gh workflow run {{release-workflow}} -R {{release-repo}} --ref "{{ref}}" -f version="${v}"
    echo "==> Triggered. Watch: just watch-release"

# Watch the most recent Release run (or a specific run id) to completion.
# Exits non-zero if the run fails.
watch-release runid='':
    #!/usr/bin/env bash
    set -euo pipefail
    runid="{{runid}}"
    if [ -z "${runid}" ]; then
      runid="$(gh run list -R {{release-repo}} --workflow={{release-workflow}} --limit 1 --json databaseId --jq '.[0].databaseId')"
    fi
    echo "==> Watching Release run ${runid} on {{release-repo}}"
    gh run watch "${runid}" -R {{release-repo}} --exit-status

# List recent Release runs on the fork.
release-runs limit='8':
    gh run list -R {{release-repo}} --workflow={{release-workflow}} --limit {{limit}}

# Build the .deb (bundled-libs layout via scripts/build-deb.sh). Requires
# cargo-deb (`cargo install cargo-deb --locked`) and patchelf.
deb:
    ./scripts/build-deb.sh

# Build the .rpm (bundled-libs layout via scripts/build-rpm.sh). Requires
# cargo-generate-rpm (`cargo install cargo-generate-rpm --locked`) and patchelf.
rpm:
    ./scripts/build-rpm.sh

# Build the AppImage (linuxdeploy over the tarball layout via
# scripts/build-appimage.sh). Requires GPUI_UPDATE_MANIFEST_URL in the env
# plus patchelf, curl, file, desktop-file-utils, and zsync (appimagetool
# needs the last three).
appimage:
    ./scripts/build-appimage.sh

# Build the local .flatpak bundle (scripts/build-flatpak.sh; flathub runtimes
# install on first run). Requires flatpak, flatpak-builder, and
# flatpak-cargo-generator (pipx install flatpak-cargo-generator).
flatpak:
    ./scripts/build-flatpak.sh

# Build the portable Windows artifacts (bare .exe + .zip in target/release
# via scripts/build-windows-portable.sh). Git Bash on a Windows host only
# (GHA windows-2025 runner); needs GPUI_UPDATE_MANIFEST_URL in the env.
win-portable:
    ./scripts/build-windows-portable.sh

# Build the Inno Setup setup .exe (scripts/build-windows-installer.sh) into
# target/release. Git Bash on a Windows host with ISCC in PATH (preinstalled
# on GHA windows-2025); run win-portable first, this recipe needs the exe.
win-installer:
    ./scripts/build-windows-installer.sh

# Run the socket.io relay the Shared Canvas page connects to.
collab-server:
    cargo run -p collab-server
