#!/usr/bin/env bash
# why: the wasm-bindgen CLI must match the crate's pin (=0.2.129) or post-processing fails with schema errors.
set -euo pipefail

cd "$(dirname "$0")/.."

source ./scripts/wasm-cc-env.sh

TOOLCHAIN="${RUST_TOOLCHAIN:-nightly-2026-10-31}"

usage() {
    echo "usage: $0 [--release] [--all-features | --standard | --minimal | --no-default-features | --features <csv>] [-p <package>] [--manifest-path <path>]" >&2
}

PROFILE_DIR="debug"
PROFILE_FLAG=""
PACKAGE="gpui-starter"
MANIFEST_PATH=""
FEATURE_ARGS=(--features full)
while [[ $# -gt 0 ]]; do
    case "$1" in
        --release)
            PROFILE_DIR="release"
            PROFILE_FLAG="--release"
            ;;
        --all-features|--standard|--minimal|--no-default-features)
            case "$1" in
                --all-features) FEATURE_ARGS=(--all-features) ;;
                --standard) FEATURE_ARGS=(--features standard) ;;
                --minimal|--no-default-features) FEATURE_ARGS=(--no-default-features) ;;
            esac
            ;;
        --features)
            [[ $# -ge 2 ]] || { usage; exit 2; }
            FEATURE_ARGS=(--features "$2")
            shift
            ;;
        -p|--package)
            [[ $# -ge 2 ]] || { usage; exit 2; }
            PACKAGE="$2"
            shift
            ;;
        --manifest-path)
            [[ $# -ge 2 ]] || { usage; exit 2; }
            MANIFEST_PATH="$2"
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            usage
            exit 2
            ;;
    esac
    shift
done

CARGO_PACKAGE_ARGS=(-p "${PACKAGE}")
if [[ -n "${MANIFEST_PATH}" ]]; then
    CARGO_PACKAGE_ARGS=(--manifest-path "${MANIFEST_PATH}" -p "${PACKAGE}")
fi
MANIFEST_ARG="${MANIFEST_PATH:-Cargo.toml}"

# why: ~/.cargo/config.toml can redirect the target dir, so the artifact may not be under ./target/.
if [[ -n "${CARGO_TARGET_DIR:-}" ]]; then
    TARGET_DIR="${CARGO_TARGET_DIR}"
else
    TARGET_DIR="$(GPMANIFEST="${MANIFEST_ARG}" GPTOOLCHAIN="${TOOLCHAIN}" python3 -c '
import json, os, subprocess
meta = json.loads(subprocess.check_output(
    ["cargo", "+" + os.environ["GPTOOLCHAIN"], "metadata", "--format-version", "1", "--no-deps",
     "--manifest-path", os.environ["GPMANIFEST"]]))
print(meta["target_directory"])
')"
fi

echo "==> cargo +${TOOLCHAIN} build --target wasm32-unknown-unknown --lib ${PROFILE_FLAG} ${FEATURE_ARGS[*]:-} ${CARGO_PACKAGE_ARGS[*]}"
cargo +"${TOOLCHAIN}" build --target wasm32-unknown-unknown --lib ${PROFILE_FLAG} "${FEATURE_ARGS[@]}" "${CARGO_PACKAGE_ARGS[@]}"

WASM="${TARGET_DIR}/wasm32-unknown-unknown/${PROFILE_DIR}/${PACKAGE//-/_}.wasm"
if [[ ! -f "${WASM}" ]]; then
    echo "error: cdylib artifact not found at ${WASM}" >&2
    exit 1
fi

BINDGEN="${WASM_BINDGEN:-wasm-bindgen}"
if ! command -v "${BINDGEN}" >/dev/null 2>&1; then
    echo "error: wasm-bindgen CLI not found (need exactly 0.2.129)" >&2
    echo "  install: see the URL in this script's header comment" >&2
    exit 1
fi
VERSION="$("${BINDGEN}" --version | awk '{print $NF}')"
if [[ "${VERSION}" != "0.2.129" ]]; then
    echo "error: wasm-bindgen ${VERSION} found, but Cargo.toml pins =0.2.129" >&2
    echo "  (set WASM_BINDGEN=/path/to/wasm-bindgen to override)" >&2
    exit 1
fi

echo "==> wasm-bindgen ${VERSION} --target web -> wasm/pkg/"
rm -rf wasm/pkg
mkdir -p wasm/pkg
"${BINDGEN}" "${WASM}" \
    --target web \
    --out-dir wasm/pkg \
    --out-name gpui_starter

if [[ "${PROFILE_DIR}" == "release" ]]; then
    OPT="${WASM_OPT:-wasm-opt}"
    if command -v "${OPT}" >/dev/null 2>&1; then
        OUT="wasm/pkg/gpui_starter_bg.opt.wasm"
        BEFORE="$(stat -c%s wasm/pkg/gpui_starter_bg.wasm)"
        echo "==> ${OPT} -O3 (this can take a few minutes)"
        "${OPT}" -O3 \
            --enable-bulk-memory --enable-mutable-globals \
            --strip-debug \
            -o "${OUT}" wasm/pkg/gpui_starter_bg.wasm
        mv "${OUT}" wasm/pkg/gpui_starter_bg.wasm
        AFTER="$(stat -c%s wasm/pkg/gpui_starter_bg.wasm)"
        echo "    wasm-opt: ${BEFORE} -> ${AFTER} bytes"
    else
        echo "==> WARNING: wasm-opt not found — keeping unoptimized artifact" >&2
        echo "    install: see the binaryen URL in this script's header" >&2
    fi
fi

# why: version stays null so serve_http.py does not inject it and sw.js stays in its dev no-op.
printf '{"version":null,"generated":"%s"}\n' \
    "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > wasm/pkg/version.json
echo "==> wrote wasm/pkg/version.json (version: null — dev no-op SW)"
echo "    precompress (release flow) replaces it with the real content hash"

echo "==> done: wasm/pkg/gpui_starter.js + wasm/pkg/gpui_starter_bg.wasm"
if [[ "${PROFILE_DIR}" == "release" ]]; then
    echo "    precompress for serving (gzip/brotli + version.json):"
    echo "      node wasm/precompress.mjs   (or: just wasm-release)"
fi
echo "    serve with: just wasm-serve  (or bash wasm/serve.sh)"
