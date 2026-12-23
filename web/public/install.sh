#!/bin/sh
# Installs the gpui-starter CLI.
#   curl -fsSL https://gpui-starter.freeoxide.com/install.sh | sh
# Options (environment):
#   CGS_VERSION      version to install, for example 0.1.0 (default: latest)
#   CGS_INSTALL_DIR  target directory (default: ~/.local/bin)
set -eu

main() {
  bin="gpui-starter"
  repo="https://github.com/freeoxide/gpui-starter"
  dir="${CGS_INSTALL_DIR:-$HOME/.local/bin}"
  base="${CGS_BASE_URL:-$repo/releases/download}"
  if [ -n "${CGS_VERSION:-}" ]; then
    tag="cli-v${CGS_VERSION#v}"
  else
    tag="cli-latest"
  fi

  case "$(uname -s)" in
    Darwin) os="apple-darwin" ;;
    Linux) os="unknown-linux-gnu" ;;
    *) fail "unsupported system: $(uname -s). On Windows, run: irm https://gpui-starter.freeoxide.com/install.ps1 | iex" ;;
  esac
  case "$(uname -m)" in
    arm64 | aarch64) arch="aarch64" ;;
    x86_64 | amd64) arch="x86_64" ;;
    *) fail "unsupported CPU: $(uname -m)" ;;
  esac
  # why: under Rosetta, uname reports x86_64 on Apple Silicon.
  if [ "$os" = "apple-darwin" ] && [ "$(sysctl -n sysctl.proc_translated 2>/dev/null || true)" = "1" ]; then
    arch="aarch64"
  fi

  file="$bin-$arch-$os.tar.gz"
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT

  echo "Downloading $file ($tag)"
  fetch "$base/$tag/$file" "$tmp/$file" || fail "could not download $base/$tag/$file"
  fetch "$base/$tag/$file.sha256" "$tmp/$file.sha256" || fail "could not download the checksum"

  want="$(cut -d ' ' -f 1 "$tmp/$file.sha256")"
  got="$(sha256 "$tmp/$file")"
  [ -n "$want" ] && [ "$want" = "$got" ] || fail "checksum mismatch for $file"

  tar -xzf "$tmp/$file" -C "$tmp"
  mkdir -p "$dir"
  chmod 755 "$tmp/$bin"
  mv -f "$tmp/$bin" "$dir/$bin"
  echo "Installed $dir/$bin"
  if [ "$os" = "unknown-linux-gnu" ] && ! "$dir/$bin" --version >/dev/null 2>&1; then
    echo "$bin needs GTK 4.14 and glibc 2.39 or later. On Ubuntu 24.04: sudo apt install libgtk-4-1"
  fi

  case ":$PATH:" in
    *":$dir:"*) echo "Run: $bin new my-app" ;;
    *)
      echo "$dir is not on your PATH. Add this line to your shell profile:"
      echo "  export PATH=\"$dir:\$PATH\""
      ;;
  esac
}

fetch() {
  if command -v curl >/dev/null 2>&1; then
    curl -fsSL --retry 3 -o "$2" "$1"
  elif command -v wget >/dev/null 2>&1; then
    wget -q -O "$2" "$1"
  else
    fail "curl or wget is required"
  fi
}

sha256() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d ' ' -f 1
  else
    shasum -a 256 "$1" | cut -d ' ' -f 1
  fi
}

fail() {
  echo "error: $1" >&2
  echo "With Rust installed you can build it instead:" >&2
  echo "  cargo install gpui-starter --locked" >&2
  exit 1
}

main
