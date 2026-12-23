#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP_NAME="@APP_NAME@"
APP_ID="@APP_ID@"
CRATE_NAME="@CRATE_NAME@"
PROFILE=debug
OPEN=false

for arg in "$@"; do
  case "$arg" in
    --release) PROFILE=release ;;
    --open) OPEN=true ;;
    *) echo "usage: $0 [--release] [--open]" >&2; exit 2 ;;
  esac
done

cd "$ROOT_DIR"
if [ "$PROFILE" = release ]; then
  cargo build --release -p "$CRATE_NAME"
else
  cargo build -p "$CRATE_NAME"
fi

VERSION="$(sed -n 's/^version = "\(.*\)"$/\1/p' Cargo.toml | head -n 1)"
TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT_DIR/target}/$PROFILE"
APP_DIR="$TARGET_DIR/$APP_NAME.app"
CONTENTS_DIR="$APP_DIR/Contents"

rm -rf "$APP_DIR"
mkdir -p "$CONTENTS_DIR/MacOS" "$CONTENTS_DIR/Resources"
cp "$TARGET_DIR/$CRATE_NAME" "$CONTENTS_DIR/MacOS/$CRATE_NAME"
cp "assets/app-icon/$CRATE_NAME.icns" "$CONTENTS_DIR/Resources/AppIcon.icns"

cat > "$CONTENTS_DIR/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleDevelopmentRegion</key>
  <string>en</string>
  <key>CFBundleDisplayName</key>
  <string>$APP_NAME</string>
  <key>CFBundleExecutable</key>
  <string>$CRATE_NAME</string>
  <key>CFBundleIconFile</key>
  <string>AppIcon</string>
  <key>CFBundleIdentifier</key>
  <string>$APP_ID</string>
  <key>CFBundleName</key>
  <string>$APP_NAME</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleShortVersionString</key>
  <string>$VERSION</string>
  <key>CFBundleURLTypes</key>
  <array>
    <dict>
      <key>CFBundleURLName</key>
      <string>$APP_ID</string>
      <key>CFBundleURLSchemes</key>
      <array>
        <string>$CRATE_NAME</string>
      </array>
    </dict>
  </array>
  <key>CFBundleVersion</key>
  <string>$VERSION</string>
  <key>NSHighResolutionCapable</key>
  <true/>
@USAGE_DESCRIPTIONS@
</dict>
</plist>
PLIST

codesign --force --sign - "$APP_DIR"
echo "$APP_DIR"
if [ "$OPEN" = true ]; then
  open "$APP_DIR"
fi
