#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP_NAME="@APP_NAME@"
APP_ID="@APP_ID@"
CRATE_NAME="@CRATE_NAME@"
PREFIX="${PREFIX:-$HOME/.local}"

cd "$ROOT_DIR"
cargo build --release -p "$CRATE_NAME"

TARGET_DIR="${CARGO_TARGET_DIR:-$ROOT_DIR/target}/release"
APPLICATIONS_DIR="$PREFIX/share/applications"
ICONS_DIR="$PREFIX/share/icons"

mkdir -p "$PREFIX/bin" "$APPLICATIONS_DIR" "$ICONS_DIR"
cp "$TARGET_DIR/$CRATE_NAME" "$PREFIX/bin/$CRATE_NAME"
cp -R assets/app-icon/hicolor "$ICONS_DIR/"

cat > "$APPLICATIONS_DIR/$APP_ID.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=$APP_NAME
Exec="$PREFIX/bin/$CRATE_NAME" %u
Icon=$CRATE_NAME
StartupWMClass=$CRATE_NAME
MimeType=x-scheme-handler/$CRATE_NAME;
Categories=Utility;
DESKTOP

if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$APPLICATIONS_DIR"
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -f -t "$ICONS_DIR/hicolor"
fi
echo "$PREFIX/bin/$CRATE_NAME"
