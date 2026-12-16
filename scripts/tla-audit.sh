#!/usr/bin/env bash
set -euo pipefail

version="${TLA2TOOLS_VERSION:-1.8.0}"
jar="${TLA2TOOLS_JAR:-target/tla2tools.jar}"
workers="${TLA_WORKERS:-4}"

if [ ! -f "$jar" ]; then
    mkdir -p "$(dirname "$jar")"
    curl -fsSL "https://github.com/tlaplus/tlaplus/releases/download/v${version}/tla2tools.jar" -o "$jar"
fi

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

check_coverage() {
    file="$1"
    grep -q "Model checking completed. No error has been found." "$file"
    grep -q "The coverage statistics at" "$file"
    grep -q "End of statistics." "$file"
    for spec in "phase 3" "opKind 4" "probePhase 3" "probeBPhase 3" "npPhase 2" "modState 3" "opForce 2"; do
        set -- $spec
        name="$1"
        minimum="$2"
        line="$(grep -E "^<${name} line [0-9]+, col [0-9]+ to line [0-9]+, col [0-9]+ of module StarterModules>: [0-9]+$" "$file" | head -n 1 || true)"
        if [ -z "$line" ]; then
            echo "missing coverage for ${name}" >&2
            exit 1
        fi
        count="$(printf "%s" "$line" | sed "s/.*: //")"
        if [ "$count" -lt "$minimum" ]; then
            echo "coverage for ${name} is ${count}, expected at least ${minimum}" >&2
            exit 1
        fi
    done
    for op in BeginRemoveWithDependents RewriteTouchedFile; do
        line="$(grep -E "^<${op} line [0-9]+, col [0-9]+ to line [0-9]+, col [0-9]+ of module StarterModules[^>]*>: [0-9]+:[0-9]+$" "$file" | head -n 1 || true)"
        if [ -z "$line" ]; then
            echo "missing operator coverage for ${op}" >&2
            exit 1
        fi
        count="$(printf "%s" "$line" | sed "s/.*>: //; s/:.*//")"
        case "$count" in
            ''|*[!0-9]*)
                echo "non-numeric operator coverage for ${op}: ${count}" >&2
                exit 1
                ;;
        esac
        if [ "$count" -lt 1 ]; then
            echo "operator ${op} was never evaluated" >&2
            exit 1
        fi
    done
}

summary() {
    grep -E "Model checking completed|states generated|depth of the complete state graph|Finished in" "$1" || true
}

run_starter() {
    label="$1"
    cfg="$2"
    out="$work/${label}.txt"
    echo "==> StarterModules (${label})"
    # why: parallel TLC coverage counting is lossy, so coverage gates need single-worker counts.
    if ! timeout "${TLC_TIMEOUT:-600}" java -XX:+UseParallelGC -cp "$jar" tlc2.TLC -config "$cfg" -workers 1 -coverage 1 docs/tla/StarterModules.tla >"$out" 2>&1; then
        cat "$out"
        exit 1
    fi
    summary "$out"
    check_coverage "$out"
}

echo "==> ModuleCatalog drift check"
python3 ./scripts/gen-tla-catalog.py --check

run_starter native docs/tla/StarterModules.cfg
run_starter wasm docs/tla/StarterModulesWasm.cfg

echo "==> ModuleCatalog"
out="$work/catalog.txt"
if ! timeout "${TLC_TIMEOUT:-600}" java -XX:+UseParallelGC -cp "$jar" tlc2.TLC -nowarning -config docs/tla/ModuleCatalog.cfg -workers "$workers" docs/tla/ModuleCatalog.tla >"$out" 2>&1; then
    cat "$out"
    exit 1
fi
summary "$out"
grep -q "Model checking completed. No error has been found." "$out"
