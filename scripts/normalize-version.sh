#!/usr/bin/env bash
set -euo pipefail

if [ "$#" -lt 1 ] || [ -z "${1:-}" ]; then
  echo "Usage: $0 <raw-version>" >&2
  exit 1
fi

RAW="$1"
VALUE="${RAW#v}"

if ! printf '%s' "$VALUE" | grep -qE '^[0-9]+\.[0-9]+\.[0-9]+$'; then
  echo "Error: invalid version '$VALUE' (expected X.Y.Z)" >&2
  exit 1
fi

printf '%s' "$VALUE"
