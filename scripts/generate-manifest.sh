#!/usr/bin/env bash
set -euo pipefail

if [ $# -lt 2 ]; then
    echo "Usage: $0 <VERSION> <GITHUB_REPO> [OUTPUT_FILE]" >&2
    exit 1
fi

VERSION="$1"
GITHUB_REPO="$2"
OUTPUT_FILE="${3:-}"
ARTIFACTS_DIR="${ARTIFACTS_DIR:-artifacts}"

if [ -z "${UPDATE_SIGNING_KEY:-}" ]; then
    echo "Error: UPDATE_SIGNING_KEY is not set; refusing to generate an unsigned manifest" >&2
    exit 1
fi

API_URL="https://api.github.com/repos/${GITHUB_REPO}/releases/tags/v${VERSION}"

# why: anonymous GitHub API calls are limited to 60 req/hr per shared IP.
gh_curl() {
    if [ -n "${GH_TOKEN:-}" ]; then
        curl -H "Authorization: Bearer ${GH_TOKEN}" -H "Accept: application/vnd.github+json" "$@"
    else
        curl "$@"
    fi
}

RELEASE_JSON="$(gh_curl -sf "$API_URL")"

if [ -z "$RELEASE_JSON" ]; then
    echo "Error: Failed to fetch release for v${VERSION} from ${GITHUB_REPO}" >&2
    exit 1
fi

# why: jq -n --arg below does the JSON escaping; pre-escaping turned "\n" into a literal "\\n".
RELEASE_NOTES="$(echo "$RELEASE_JSON" | jq -r '.body // ""')"

DMG_NAME="GPUI-Starter-${VERSION}.dmg"
EXE_NAME="GPUI-Starter-${VERSION}-x86_64-windows.exe"

find_asset() {
    echo "$RELEASE_JSON" | jq -r --arg name "$1" '.assets[] | select(.name == $name)'
}

DMG_ASSET="$(find_asset "$DMG_NAME")"
if [ -z "$DMG_ASSET" ]; then
    echo "Error: Asset '$DMG_NAME' not found in release v${VERSION}" >&2
    exit 1
fi

EXE_ASSET="$(find_asset "$EXE_NAME")"
if [ -z "$EXE_ASSET" ]; then
    echo "Error: Asset '$EXE_NAME' not found in release v${VERSION}" >&2
    exit 1
fi

DMG_URL="$(echo "$DMG_ASSET" | jq -r '.browser_download_url')"
DMG_SIZE="$(echo "$DMG_ASSET" | jq -r '.size')"
EXE_URL="$(echo "$EXE_ASSET" | jq -r '.browser_download_url')"
EXE_SIZE="$(echo "$EXE_ASSET" | jq -r '.size')"

sign_sha256() {
    FILE_HASH="$1" python3 -c '
import base64, os, sys

try:
    from cryptography.hazmat.primitives.asymmetric.ed25519 import Ed25519PrivateKey
    signing_key_b64 = os.environ.get("UPDATE_SIGNING_KEY", "")
    if not signing_key_b64:
        print("", end="")
        sys.exit(0)
    hexhash = os.environ.get("FILE_HASH", "")
    if len(hexhash) != 64:
        raise ValueError(f"bad sha256 length: {len(hexhash)}")
    key_bytes = base64.b64decode(signing_key_b64)
    private_key = Ed25519PrivateKey.from_private_bytes(key_bytes[:32])
    sig = private_key.sign(bytes.fromhex(hexhash))
    print(base64.b64encode(sig).decode(), end="")
except Exception as e:
    print(f"signing failed: {e}", file=sys.stderr)
    print("", end="")
'
}

sign_local_asset() {
    if [ ! -f "$1" ]; then
        echo "Error: Asset '$1' not found; cannot sign the manifest" >&2
        exit 1
    fi
    SIGNATURE="$(sign_sha256 "$(shasum -a 256 "$1" | awk '{print $1}')")"
    if [ -z "$SIGNATURE" ]; then
        echo "Error: Ed25519 signing produced an empty signature for '$1'" >&2
        exit 1
    fi
    echo "Ed25519 signature generated: ${SIGNATURE:0:20}..." >&2
    printf '%s' "$SIGNATURE"
}

echo "Signing manifest with Ed25519..." >&2

DMG_SIGNATURE="$(sign_local_asset "${ARTIFACTS_DIR}/${DMG_NAME}")"
EXE_SIGNATURE="$(sign_local_asset "${ARTIFACTS_DIR}/${EXE_NAME}")"

MANIFEST="$(jq -n \
    --arg version "$VERSION" \
    --arg notes "$RELEASE_NOTES" \
    --arg dmg_url "$DMG_URL" \
    --argjson dmg_size "$DMG_SIZE" \
    --arg dmg_signature "$DMG_SIGNATURE" \
    --arg exe_url "$EXE_URL" \
    --argjson exe_size "$EXE_SIZE" \
    --arg exe_signature "$EXE_SIGNATURE" \
    '{
        "version": $version,
        "release_notes": $notes,
        "platforms": {
            "macos-aarch64": {
                "url": $dmg_url,
                "signature": $dmg_signature,
                "size": $dmg_size
            },
            "macos-x86_64": {
                "url": $dmg_url,
                "signature": $dmg_signature,
                "size": $dmg_size
            },
            "windows-x86_64": {
                "url": $exe_url,
                "signature": $exe_signature,
                "size": $exe_size
            }
        }
    }')"

if [ -n "$OUTPUT_FILE" ]; then
    echo "$MANIFEST" > "$OUTPUT_FILE"
    echo "Manifest written to $OUTPUT_FILE" >&2
else
    echo "$MANIFEST"
fi
