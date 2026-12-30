#!/usr/bin/env bash
# why: Git Bash's /usr/bin/link.exe (coreutils) shadows MSVC's linker.
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
XWIN_SPLAT="${XWIN_SPLAT:-$REPO_ROOT/../.xwin/splat}"
XWIN_SHA256="96e83665ef5c1406aabd0be603a8d08e67e604f36fda630b6807ee948a614e26"
BUILDTOOLS_SHA512="6346ef1d9fa7f9d0438c991d1e3ca964790800916a25b9e398982d64874ecae4ade93fefdc86a2391b5fb65e8866fd7a4cd52da7bab0a26cb527d93ab1c8b03e"
VSWHERE="/c/Program Files (x86)/Microsoft Visual Studio/Installer/vswhere.exe"

fail() { echo "windows-dev-env: $*" >&2; exit 1; }

msvc_toolset_dir() {
  [ -x "$VSWHERE" ] || fail "vswhere not found; install VS 2022 Build Tools with the C++ workload"
  local root
  root="$("$VSWHERE" -latest -products '*' -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 \
    -property installationPath | tr -d '\r')" || true
  [ -n "$root" ] || fail "no MSVC toolset (VC.Tools.x86.x64) found by vswhere"
  local best="" d
  for d in "$root/VC/Tools/MSVC"/*/; do
    [ -d "$d" ] || continue
    best="$d"
  done
  [ -n "$best" ] || fail "no VC/Tools/MSVC/*/ directory in $root"
  printf '%s' "${best%/}"
}

installed_sdk() {
  local root="/c/Program Files (x86)/Windows Kits/10" lib
  [ -d "$root/Lib" ] || return 0
  for lib in "$root/Lib"/*/; do
    [ -d "${lib}um/x64" ] || continue
    cygpath -w "${lib}" | sed 's|\\Lib\\.*||'
    return 0
  done
}

if [ "${1:-}" = "--setup" ]; then
  if [ -n "$(installed_sdk)" ]; then
    echo "Installed Windows SDK found; nothing to do. Source the script to build:"
    echo "  . scripts/windows-dev-env.sh"
    exit 0
  fi
  command -v xwin >/dev/null 2>&1 || {
    echo "==> Downloading xwin (prebuilt) to ~/.local-tools"
    mkdir -p "$HOME/.local-tools"
    curl -fsSL -o "$HOME/.local-tools/xwin.tar.gz" \
      "https://github.com/Jake-Shadle/xwin/releases/download/0.10.0/xwin-0.10.0-x86_64-pc-windows-msvc.tar.gz" \
      || fail "xwin download failed; check network or install xwin via cargo"
    echo "$XWIN_SHA256  $HOME/.local-tools/xwin.tar.gz" | sha256sum -c - >/dev/null \
      || fail "xwin checksum mismatch"
    tar xzf "$HOME/.local-tools/xwin.tar.gz" -C "$HOME/.local-tools" --strip-components=1 \
      xwin-*-x86_64-pc-windows-msvc/xwin.exe
    rm "$HOME/.local-tools/xwin.tar.gz"
  }
  CACHE="$REPO_ROOT/../.xwin-cache"
  echo "==> Splatting Windows SDK (x86_64) into $XWIN_SPLAT (~700 MB download, one-time)"
  # why: xwin's splat renames files, so cache and output must share a drive.
  xwin --accept-license --cache-dir "$(cygpath -w "$CACHE")" \
    splat --output "$(cygpath -w "$XWIN_SPLAT")"

  # why: the xwin splat omits rc.exe, which gpui's build script needs for its app manifest.
  RC_DIR="$XWIN_SPLAT/../sdktools"
  if [ ! -x "$RC_DIR/rc.exe" ]; then
    echo "==> Fetching rc.exe from the Windows SDK BuildTools package"
    mkdir -p "$RC_DIR"
    curl -fsSL -o "$RC_DIR/buildtools.nupkg" \
      "https://api.nuget.org/v3-flatcontainer/microsoft.windows.sdk.buildtools/10.0.26100.1742/microsoft.windows.sdk.buildtools.10.0.26100.1742.nupkg" \
      || fail "SDK BuildTools download failed"
    echo "$BUILDTOOLS_SHA512  $RC_DIR/buildtools.nupkg" | sha512sum -c - >/dev/null \
      || fail "SDK BuildTools checksum mismatch"
    unzip -o -q "$RC_DIR/buildtools.nupkg" "bin/*/x64/rc.exe" "bin/*/x64/rcdll.dll" -d "$RC_DIR"
    mv "$RC_DIR"/bin/*/x64/{rc.exe,rcdll.dll} "$RC_DIR/" && rm -r "$RC_DIR/bin" "$RC_DIR/buildtools.nupkg"
  fi
  echo "==> Done. Source the script and build:"
  echo "  . scripts/windows-dev-env.sh"
  exit 0
fi

if [ "${1:-}" = "--cargo-config" ]; then
  MSVC_DIR="$(msvc_toolset_dir)"
  MSVC_WIN="$(cygpath -w "$MSVC_DIR")"
  BIN_WIN="$MSVC_WIN\\bin\\Hostx64\\x64"
  SDK_ROOT="$(installed_sdk)"
  if [ -n "$SDK_ROOT" ]; then
    SDK_VER="$(ls "$SDK_ROOT/Lib" | tail -1)"
    INC="$(cygpath -w "$SDK_ROOT/Include/$SDK_VER")"
    LIBS="$(cygpath -w "$SDK_ROOT/Lib/$SDK_VER")"
    INCLUDE="$(cygpath -w "$MSVC_DIR/include");$INC\\um;$INC\\shared;$INC\\ucrt;$INC\\winrt;$INC\\cppwinrt"
    LIB="$(cygpath -w "$MSVC_DIR/lib/x64");$LIBS\\um\\x64;$LIBS\\ucrt\\x64"
    RC_WIN="$(cygpath -w "$SDK_ROOT/bin/$SDK_VER/x64/rc.exe")"
  else
    [ -d "$XWIN_SPLAT/sdk/lib" ] || fail "no installed SDK and no splat at $XWIN_SPLAT; run: scripts/windows-dev-env.sh --setup"
    SDK_INC="$(cygpath -w "$XWIN_SPLAT/sdk/include")"
    SDK_LIB="$(cygpath -w "$XWIN_SPLAT/sdk/lib")"
    CRT_INC="$(cygpath -w "$XWIN_SPLAT/crt/include")"
    CRT_LIB="$(cygpath -w "$XWIN_SPLAT/crt/lib/x86_64")"
    RC_DIR="$XWIN_SPLAT/../sdktools"
    [ -x "$RC_DIR/rc.exe" ] || fail "rc.exe missing at $RC_DIR; run: scripts/windows-dev-env.sh --setup"
    INCLUDE="$CRT_INC;$SDK_INC\\um;$SDK_INC\\shared;$SDK_INC\\ucrt;$SDK_INC\\winrt;$SDK_INC\\cppwinrt"
    LIB="$CRT_LIB;$SDK_LIB\\um\\x86_64;$SDK_LIB\\ucrt\\x86_64"
    RC_WIN="$(cygpath -w "$RC_DIR/rc.exe")"
  fi

  mkdir -p "$REPO_ROOT/.cargo"
  CONFIG="$REPO_ROOT/.cargo/config.toml"
  cat > "$CONFIG" <<EOF
[target.x86_64-pc-windows-msvc]
linker = '$BIN_WIN\\link.exe'

[env]
RUST_MIN_STACK = "8388608"
INCLUDE = '$INCLUDE'
LIB = '$LIB'
CC_x86_64_pc_windows_msvc = '$BIN_WIN\\cl.exe'
CXX_x86_64_pc_windows_msvc = '$BIN_WIN\\cl.exe'
AR_x86_64_pc_windows_msvc = '$BIN_WIN\\lib.exe'
RC = '$RC_WIN'
EOF
  echo "==> Wrote $CONFIG"
  echo "    Plain cargo build/run/test now works in every shell. Git tracks this file: do not commit the change."
  exit 0
fi

MSVC_DIR="$(msvc_toolset_dir)"
MSVC_BIN="$(cygpath -u "$(cygpath -w "$MSVC_DIR")/bin/Hostx64/x64")"
[ -x "$MSVC_BIN/cl.exe" ] || fail "cl.exe missing under $MSVC_DIR (partial toolset install?)"

export PATH="$MSVC_BIN:$PATH"
INCLUDE="$(cygpath -w "$MSVC_DIR/include")"
LIB="$(cygpath -w "$MSVC_DIR/lib/x64")"

SDK_ROOT="$(installed_sdk)"
if [ -n "$SDK_ROOT" ]; then
  SDK_VER="$(ls "$SDK_ROOT/Lib" 2>/dev/null | tail -1)"
  INC="$SDK_ROOT/Include/$SDK_VER"; LIBS="$SDK_ROOT/Lib/$SDK_VER"
  INCLUDE+=";$INC/um;$INC/shared;$INC/ucrt;$INC/winrt;$INC/cppwinrt"
  LIB+=";$LIBS/um/x64;$LIBS/ucrt/x64"
  export PATH="$SDK_ROOT/bin/$SDK_VER/x64:$PATH"
else
  [ -d "$XWIN_SPLAT/sdk/lib" ] || fail "no installed SDK and no splat at $XWIN_SPLAT; run: scripts/windows-dev-env.sh --setup"
  SDK_INC="$(cygpath -w "$XWIN_SPLAT/sdk/include")"
  SDK_LIB="$(cygpath -w "$XWIN_SPLAT/sdk/lib")"
  CRT_INC="$(cygpath -w "$XWIN_SPLAT/crt/include")"
  CRT_LIB="$(cygpath -w "$XWIN_SPLAT/crt/lib/x86_64")"
  INCLUDE="$CRT_INC;$SDK_INC/um;$SDK_INC/shared;$SDK_INC/ucrt;$SDK_INC/winrt;$SDK_INC/cppwinrt"
  LIB="$CRT_LIB;$SDK_LIB/um/x86_64;$SDK_LIB/ucrt/x86_64"
  RC_DIR="$XWIN_SPLAT/../sdktools"
  [ -x "$RC_DIR/rc.exe" ] || fail "rc.exe missing at $RC_DIR; run: scripts/windows-dev-env.sh --setup"
  export PATH="$RC_DIR:$PATH"
fi
export INCLUDE LIB

echo "windows-dev-env: MSVC $(basename "$MSVC_DIR") + $([ -n "$SDK_ROOT" ] && echo "installed SDK $SDK_VER" || echo "xwin splat")"
echo "windows-dev-env: PATH/INCLUDE/LIB exported; cargo build away"
