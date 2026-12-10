#!/usr/bin/env bash
#
# Source this before a wasm32-unknown-unknown cargo command:
#   . ./scripts/wasm-cc-env.sh
#
# tree-sitter grammars are C. The wasm target has no libc headers, so clang
# needs the minimal headers shipped by tree-sitter-language. Prefer llvm-ar
# for the archive; GNU ar works on Linux.
set -euo pipefail

if [[ -z "${CC_wasm32_unknown_unknown:-}" ]]; then
  if ! command -v clang >/dev/null 2>&1; then
    echo "wasm-cc-env: clang not found (install clang)" >&2
    return 1
  fi
  if ! clang --print-targets 2>/dev/null | grep -q wasm32; then
    echo "wasm-cc-env: $(command -v clang) has no wasm32 target" >&2
    return 1
  fi
  export CC_wasm32_unknown_unknown=clang
fi

if [[ -z "${AR_wasm32_unknown_unknown:-}" ]]; then
  host=$(rustc -vV | sed -n 's/^host: //p')
  llvm_ar="$(rustc --print sysroot)/lib/rustlib/$host/bin/llvm-ar"
  if [[ -x "$llvm_ar" ]]; then
    export AR_wasm32_unknown_unknown="$llvm_ar"
  elif command -v llvm-ar >/dev/null 2>&1; then
    export AR_wasm32_unknown_unknown=llvm-ar
  elif command -v ar >/dev/null 2>&1; then
    export AR_wasm32_unknown_unknown=ar
  else
    echo "wasm-cc-env: no llvm-ar or ar found" >&2
    return 1
  fi
fi

if ! command -v jq >/dev/null 2>&1; then
  echo "wasm-cc-env: jq not found (install jq)" >&2
  return 1
fi

manifest=$(cargo metadata --format-version 1 --locked --filter-platform wasm32-unknown-unknown |
  jq -r 'first(.packages[] | select(.name == "tree-sitter-language") | .manifest_path) // empty')
if [[ -z "$manifest" ]]; then
  echo "wasm-cc-env: tree-sitter-language is not in the wasm graph" >&2
  return 1
fi

headers="${manifest%/Cargo.toml}/wasm/include"
case " ${CFLAGS_wasm32_unknown_unknown:-} " in
  *" -I$headers "*) ;;
  *) export CFLAGS_wasm32_unknown_unknown="${CFLAGS_wasm32_unknown_unknown:+$CFLAGS_wasm32_unknown_unknown }-I$headers" ;;
esac
