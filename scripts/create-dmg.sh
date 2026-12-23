#!/usr/bin/env bash
set -euo pipefail

if [ $# -lt 2 ]; then
    echo "Usage: $0 <INPUT_APP_DIR> <OUTPUT_DMG>" >&2
    exit 1
fi

INPUT_APP_DIR="$1"
OUTPUT_DMG="$2"
VOLUME_NAME="GPUI Starter"

if [ ! -d "$INPUT_APP_DIR" ]; then
    echo "Error: App bundle not found at $INPUT_APP_DIR" >&2
    exit 1
fi

rm -f "$OUTPUT_DMG"

STAGING_DIR="$(mktemp -d)"
trap 'rm -rf "$STAGING_DIR"' EXIT

cp -R "$INPUT_APP_DIR" "$STAGING_DIR/"

# why: `hdiutil create -srcfolder` fails with "Resource busy" on GHA macOS when Spotlight races the source.
detach_built_volume() {
  for m in "/Volumes/${VOLUME_NAME}" "/Volumes/${VOLUME_NAME} 1"; do
    hdiutil detach "$m" -force >/dev/null 2>&1 || true
  done
}

attempt=0
until hdiutil create \
    -volname "$VOLUME_NAME" \
    -srcfolder "$STAGING_DIR" \
    -ov \
    -format UDZO \
    "$OUTPUT_DMG"; do
  attempt=$((attempt + 1))
  if [ "$attempt" -ge 5 ]; then
    echo "Error: hdiutil create failed after 5 attempts" >&2
    detach_built_volume
    exit 1
  fi
  echo "hdiutil attempt $attempt failed (likely Spotlight race); retrying in 10s..." >&2
  detach_built_volume
  rm -f "$OUTPUT_DMG"
  sleep 10
done

echo "DMG created: $OUTPUT_DMG"
