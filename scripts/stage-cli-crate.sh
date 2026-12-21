#!/usr/bin/env bash
# Stage a publishable copy of tools/create-gpui-starter, with the starter
# source it embeds, into an empty directory outside the repo.
set -euo pipefail

[ $# -eq 1 ] || { echo "usage: $0 <empty-output-dir>" >&2; exit 2; }
root="$(cd "$(dirname "$0")/.." && pwd)"
mkdir -p "$1"
out="$(cd "$1" && pwd)"
[ -z "$(ls -A "$out")" ] || { echo "Error: $out is not empty" >&2; exit 1; }
# Inside a git checkout Cargo would skip files that the repo ignores.
if git -C "$out" rev-parse --is-inside-work-tree >/dev/null 2>&1; then
  echo "Error: $out is inside a git checkout" >&2
  exit 1
fi

crate="$root/tools/create-gpui-starter"
cp -R "$crate/src" "$crate/build.rs" "$crate/Cargo.toml" "$crate/Cargo.lock" "$crate/README.md" "$root/LICENSE" "$out/"

(
  cd "$root"
  git ls-files -z -- \
    modules.toml Cargo.toml Cargo.lock LICENSE build.rs \
    src assets locales themes crates/gpui-auth demo/collab-protocol demo/collab-server
) | while IFS= read -r -d '' file; do
  mkdir -p "$out/template/$(dirname "$file")"
  cp "$root/$file" "$out/template/$file"
done
find "$out/template" -name Cargo.toml -exec sh -c 'mv "$1" "$1.packed"' _ {} \;
echo "$out"
