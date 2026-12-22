#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -ne 1 ]; then
  echo "usage: $0 <folder with the release archives and .sha256 files>" >&2
  exit 2
fi
dist="$1"
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
version="$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/tools/create-gpui-starter/Cargo.toml" | head -1)"
base="https://github.com/freeoxide/gpui-starter/releases/download/cli-v$version"

checksum() {
  local name="create-gpui-starter-$1.tar.gz" sum
  if [ ! -f "$dist/$name" ] || [ ! -f "$dist/$name.sha256" ]; then
    echo "Error: $dist needs $name and $name.sha256" >&2
    return 1
  fi
  sum="$(awk 'NR == 1 { print $1 }' "$dist/$name.sha256")"
  if ! [[ "$sum" =~ ^[0-9a-f]{64}$ ]]; then
    echo "Error: $name.sha256 does not start with a SHA-256" >&2
    return 1
  fi
  printf '%s' "$sum"
}

mac_arm="$(checksum aarch64-apple-darwin)"
mac_intel="$(checksum x86_64-apple-darwin)"
linux_arm="$(checksum aarch64-unknown-linux-musl)"
linux_intel="$(checksum x86_64-unknown-linux-musl)"

cat <<FORMULA
class CreateGpuiStarter < Formula
  desc "Generate a GPUI desktop app with the gpui-starter modules you pick"
  homepage "https://gpui-starter.freeoxide.com/docs/cli/"
  version "$version"
  license "MIT"

  on_macos do
    on_arm do
      url "$base/create-gpui-starter-aarch64-apple-darwin.tar.gz"
      sha256 "$mac_arm"
    end
    on_intel do
      url "$base/create-gpui-starter-x86_64-apple-darwin.tar.gz"
      sha256 "$mac_intel"
    end
  end

  on_linux do
    on_arm do
      url "$base/create-gpui-starter-aarch64-unknown-linux-musl.tar.gz"
      sha256 "$linux_arm"
    end
    on_intel do
      url "$base/create-gpui-starter-x86_64-unknown-linux-musl.tar.gz"
      sha256 "$linux_intel"
    end
  end

  def install
    bin.install "create-gpui-starter"
  end

  test do
    assert_match "create-gpui-starter #{version}", shell_output("#{bin}/create-gpui-starter --version")
  end
end
FORMULA
