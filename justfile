default:
    @just --list

# why: nightlies from 2026-11-01 on fail to build GPUI with E0391.
nightly := "nightly-2026-10-31"

mac *args='':
  ./scripts/run-macos-dev-app.sh {{args}}

fmt:
    cargo sort-derives
    cargo fmt -p gpui-starter -p gpui-auth -p collab-protocol -p collab-server -p gpui-starter-full -p gpui-starter-simple
    @for manifest in tools/cli/Cargo.toml; do if [ -f "$$manifest" ]; then cargo fmt --manifest-path "$$manifest"; fi; done
    taplo fmt
    rumdl fmt .

check:
    cargo check -p gpui-starter
    cargo check -p gpui-auth
    cargo check -p collab-protocol
    cargo check -p collab-server

check-minimal:
    cargo check -p gpui-starter --no-default-features

check-standard:
    cargo check -p gpui-starter

check-full:
    cargo check -p gpui-starter --all-features

clippy:
    cargo clippy -p gpui-starter --all-features -- -D warnings
    cargo clippy -p gpui-auth -- -D warnings
    cargo clippy -p collab-protocol -- -D warnings
    cargo clippy -p collab-server -- -D warnings

tree-minimal:
    cargo tree -p gpui-starter --no-default-features

tree-standard:
    cargo tree -p gpui-starter

# why: wasm_thread uses a nightly-only feature.
wasm-check:
    bash -c 'source ./scripts/wasm-cc-env.sh && cargo +{{nightly}} check --target wasm32-unknown-unknown -p gpui-starter --lib --no-default-features'
    bash -c 'source ./scripts/wasm-cc-env.sh && cargo +{{nightly}} check --target wasm32-unknown-unknown -p gpui-starter --lib'

wasm-check-showcase:
    bash -c 'source ./scripts/wasm-cc-env.sh && cargo +{{nightly}} check --target wasm32-unknown-unknown -p gpui-starter --lib --features full'

wasm-build:
    bash -c 'source ./scripts/wasm-cc-env.sh && cargo +{{nightly}} build --target wasm32-unknown-unknown -p gpui-starter --lib --features full'

wasm-release:
    ./wasm/build.sh --release
    node wasm/precompress.mjs

wasm-serve:
    ./wasm/build.sh && ./wasm/serve.sh

test:
    cargo test -p gpui-starter --all-features
    cargo test -p gpui-auth
    cargo test -p collab-protocol
    cargo test -p collab-server

perf:
    cargo test -p gpui-starter --all-features --lib infinite_canvas::perf -- --ignored --nocapture

test-publish:
    cargo publish --workspace --dry-run --allow-dirty

demo-full:
    cargo run -p gpui-starter-full

demo-simple:
    cargo run -p gpui-starter-simple

demo-wasm:
    ./wasm/build.sh --features full && ./wasm/serve.sh

docs-check:
    python3 scripts/check-docs.py

gen-screen:
    cd tools/cli/ui && nsh check && nsh build --release && cp .nsh/out/bundle.js bundle.js

gen-check:
    cargo check --manifest-path tools/cli/Cargo.toml -p gpui-starter
    cargo check --manifest-path tools/cli/Cargo.toml -p gpui-starter --no-default-features

gen-test:
    cargo test --manifest-path tools/cli/Cargo.toml -p gpui-starter
    cargo test --manifest-path tools/cli/Cargo.toml -p gpui-starter --no-default-features

tla-audit:
    ./scripts/tla-audit.sh

tla-mutants:
    ./scripts/tla-mutants.sh

tla-catalog:
    python3 ./scripts/gen-tla-catalog.py

tla-catalog-check:
    python3 ./scripts/gen-tla-catalog.py --check

notices:
    ./scripts/notices.sh

gpui-query-local:
    ./scripts/toggle-gpui-query.sh local

gpui-query-cratesio:
    ./scripts/toggle-gpui-query.sh cratesio

gpui-query-status:
    ./scripts/toggle-gpui-query.sh status

release-repo    := "hmziqagent/gpui-starter"
release-remote  := "fork"
release-workflow := "release.yml"
latest-version  := `git describe --tags --abbrev=0 2>/dev/null | sed 's/^v//'`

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
    git tag -f "${tag}" HEAD
    git push {{release-remote}} ":refs/tags/${tag}" 2>/dev/null || true
    git push {{release-remote}} "refs/tags/${tag}"
    echo "==> Triggered. Watch: just watch-release"

dispatch-release version=latest-version ref='feat/linux-infra':
    #!/usr/bin/env bash
    set -euo pipefail
    v="$(./scripts/normalize-version.sh "{{version}}")"
    echo "==> Dispatch {{release-workflow}} (version=${v}, ref={{ref}}) on {{release-repo}}"
    gh workflow run {{release-workflow}} -R {{release-repo}} --ref "{{ref}}" -f version="${v}"
    echo "==> Triggered. Watch: just watch-release"

watch-release runid='':
    #!/usr/bin/env bash
    set -euo pipefail
    runid="{{runid}}"
    if [ -z "${runid}" ]; then
      runid="$(gh run list -R {{release-repo}} --workflow={{release-workflow}} --limit 1 --json databaseId --jq '.[0].databaseId')"
    fi
    echo "==> Watching Release run ${runid} on {{release-repo}}"
    gh run watch "${runid}" -R {{release-repo}} --exit-status

release-runs limit='8':
    gh run list -R {{release-repo}} --workflow={{release-workflow}} --limit {{limit}}

deb:
    ./scripts/build-deb.sh

rpm:
    ./scripts/build-rpm.sh

appimage:
    ./scripts/build-appimage.sh

flatpak:
    ./scripts/build-flatpak.sh

win-portable:
    ./scripts/build-windows-portable.sh

win-installer:
    ./scripts/build-windows-installer.sh

collab-server:
    cargo run --manifest-path demo/collab-server/Cargo.toml -p collab-server
