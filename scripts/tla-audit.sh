#!/usr/bin/env bash
set -euo pipefail

EVERYSTATE_VERSION="0.4.14"

os="$(uname -s)"
arch="$(uname -m)"

case "${os}-${arch}" in
    Darwin-arm64)
        asset="everystate-darwin-arm64.tar.gz"
        expected_sha256="add05a1632a573fd7b93a1b1e070fc1b9599831146fa3ee2b0ab0a573329d9ff"
        bin_name="everystate"
        ;;
    Darwin-x86_64)
        asset="everystate-darwin-x64.tar.gz"
        expected_sha256="856fbb62f983933bd91bedbd42a7e4933b9a8f111352f7fd96e7609579d80981"
        bin_name="everystate"
        ;;
    Linux-aarch64|Linux-arm64)
        asset="everystate-linux-arm64.tar.gz"
        expected_sha256="0cedff4c1bf5a1e8aa1476937c176260637018f1984640fbf2c4fedb18041869"
        bin_name="everystate"
        ;;
    Linux-x86_64)
        asset="everystate-linux-x64.tar.gz"
        expected_sha256="ea859928a337615de7eb28498c0788bdbe705238134728af9c25c62d435dcb6e"
        bin_name="everystate"
        ;;
    MINGW*-x86_64|MSYS*-x86_64|CYGWIN*-x86_64)
        asset="everystate-win32-x64.tar.gz"
        expected_sha256="9953e9603066e108024988271ee40d3c327479ae1b686d6b0c5daf83c52246d7"
        bin_name="everystate.exe"
        ;;
    *)
        echo "unsupported platform: ${os}-${arch}" >&2
        exit 1
        ;;
esac

cache_dir="target/everystate-${EVERYSTATE_VERSION}"
bin="${cache_dir}/${bin_name}"

verify_sha256() {
    local file="$1"
    local expected="$2"
    local actual=""
    if command -v sha256sum >/dev/null 2>&1; then
        actual="$(sha256sum "$file" | awk '{print $1}')"
    elif command -v shasum >/dev/null 2>&1; then
        actual="$(shasum -a 256 "$file" | awk '{print $1}')"
    else
        echo "missing sha256sum or shasum" >&2
        exit 1
    fi
    if [ "$actual" != "$expected" ]; then
        echo "sha256 mismatch for ${file}: expected ${expected}, got ${actual}" >&2
        exit 1
    fi
}

if [ ! -x "$bin" ]; then
    mkdir -p "$cache_dir"
    tmp="$(mktemp -d "${cache_dir}/.tmp.XXXXXX")"
    trap 'rm -rf "$tmp"' EXIT
    curl -fsSL "https://github.com/mattzcarey/everystate/releases/download/v${EVERYSTATE_VERSION}/${asset}" -o "${tmp}/${asset}"
    verify_sha256 "${tmp}/${asset}" "$expected_sha256"
    tar -xzf "${tmp}/${asset}" -C "$tmp"
    chmod +x "${tmp}/${bin_name}"
    mv -f "${tmp}/${bin_name}" "$bin"
    rm -rf "$tmp"
    trap - EXIT
fi

echo "==> StarterModules (native)"
"$bin" -workers auto -config docs/tla/StarterModules.cfg docs/tla/StarterModules.tla

echo "==> StarterModules (wasm)"
"$bin" -workers auto -config docs/tla/StarterModulesWasm.cfg docs/tla/StarterModules.tla
