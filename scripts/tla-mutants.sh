#!/usr/bin/env bash
set -euo pipefail

version="${TLA2TOOLS_VERSION:-1.8.0}"
jar="${TLA2TOOLS_JAR:-target/tla2tools.jar}"
workers="${TLA_WORKERS:-4}"

if [ ! -f "$jar" ]; then
    mkdir -p "$(dirname "$jar")"
    curl -fsSL "https://github.com/tlaplus/tlaplus/releases/download/v${version}/tla2tools.jar" -o "$jar"
fi

jar="$(cd "$(dirname "$jar")" && pwd)/$(basename "$jar")"

work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT

apply_mutation() {
    python3 - "$1" "$2" <<'PYEOF'
import pathlib
import sys

path = pathlib.Path(sys.argv[1])
name = sys.argv[2]
text = path.read_text()


def rep(old, new, count=1):
    global text
    found = text.count(old)
    if found != count:
        print(f"pattern mismatch for {name}: expected {count}, found {found}: {old[:120]!r}", file=sys.stderr)
        sys.exit(2)
    text = text.replace(old, new)


def rep_segment(start, end, old, new, count=1):
    global text
    i = text.index(start)
    j = text.index(end, i)
    seg = text[i:j]
    found = seg.count(old)
    if found != count:
        print(f"pattern mismatch for {name}: expected {count}, found {found}: {old[:120]!r}", file=sys.stderr)
        sys.exit(2)
    text = text[:i] + seg.replace(old, new) + text[j:]


if name == "closure-prune":
    rep("targetSelected' = ResolveClosure(requested \\ {m})", "targetSelected' = selected \\ {m}")
elif name == "conflict-guard":
    rep("WellSelected(S) == (\\A m \\in S : ClosureOf[m] \\subseteq S) /\\ (\\A m \\in S : ConflictWith[m] \\cap S = {})", "WellSelected(S) == (\\A m \\in S : ClosureOf[m] \\subseteq S)")
elif name == "core-removal":
    rep("    /\\ m \\notin CoreModules\n", "", 2)
elif name == "rollback-skip":
    rep("selected' = snapSelected", "selected' = selected")
    rep("requested' = snapRequested", "requested' = requested")
    rep("presentFiles' = snapPresentFiles", "presentFiles' = presentFiles")
    rep("owner' = snapOwner", "owner' = owner")
    rep("hashOK' = snapHashOK", "hashOK' = hashOK")
    rep("wiredItems' = snapWiredItems", "wiredItems' = wiredItems")
    rep("migTomb' = snapMigTomb", "migTomb' = targetMigTomb")
    rep("modState' = snapModState", "modState' = modState")
elif name == "platform-wasm":
    rep("    /\\ PlatformOK(ResolveClosure(requested \\union {m}))\n", "")
elif name == "state-before-commit":
    rep_segment("BeginAdd(m, force) ==", "BeginRemove(m, force) ==", "    /\\ snapModState' = modState\n", "    /\\ snapModState' = modState\n    /\\ modState' = [x \\in Modules |-> IF x \\in ResolveClosure(requested \\union {m}) THEN \"set\" ELSE \"none\"]\n")
    rep_segment("BeginAdd(m, force) ==", "BeginRemove(m, force) ==", "migTomb, modState>>", "migTomb>>")
elif name == "state-after-failure":
    rep("    /\\ modState' = snapModState\n", "    /\\ modState' = [x \\in Modules |-> IF x \\in targetSelected THEN \"set\" ELSE \"none\"]\n")
elif name == "force-add-drop":
    rep("    /\\ (force \\/ ((DerFiles(selected \\union ResolveClosure(requested \\union {m})) \\ {\"fUser\"}) \\cap EditedFiles) = {})\n", "")
elif name == "snaphash-add":
    rep_segment("BeginAdd(m, force) ==", "BeginRemove(m, force) ==", "    /\\ snapHashOK' = hashOK\n", "    /\\ snapHashOK' = {}\n")
elif name == "stage-skip":
    rep("    /\\ StageMatches(applyStage)\n", "")
elif name == "tomb-remove-omit":
    rep_segment("BeginRemove(m, force) ==", "BeginRemoveWithDependents(m, force) ==", "    /\\ targetMigTomb' = migTomb \\union UNION {MigOf[x] : x \\in selected \\ ResolveClosure(requested \\ {m})}", "    /\\ targetMigTomb' = migTomb")
else:
    print(f"unknown mutant {name}", file=sys.stderr)
    sys.exit(2)

path.write_text(text)
PYEOF
}

failures=0
count=0

run_mutant() {
    name="$1"
    cfg="$2"
    count=$((count + 1))
    dir="$work/$name"
    mkdir -p "$dir"
    cp docs/tla/StarterModules.tla "$dir/StarterModules.tla"
    cp "docs/tla/$cfg" "$dir/StarterModules.cfg"
    if ! apply_mutation "$dir/StarterModules.tla" "$name"; then
        echo "SETUP-FAILED $name" >&2
        failures=$((failures + 1))
        return
    fi
    out="$work/$name.out"
    status=0
    (cd "$dir" && timeout "${TLC_TIMEOUT:-600}" java -XX:+UseParallelGC -cp "$jar" tlc2.TLC -config StarterModules.cfg -workers "$workers" StarterModules.tla) >"$out" 2>&1 || status=$?
    if [ "$status" -eq 0 ]; then
        echo "SURVIVED $name ($cfg)" >&2
        failures=$((failures + 1))
        return
    fi
    if ! grep -Eiq "is violated|Deadlock reached|equal to FALSE" "$out"; then
        echo "NO-COUNTEREXAMPLE $name ($cfg)" >&2
        cat "$out" >&2
        failures=$((failures + 1))
        return
    fi
    violation="$(grep -Ei "is violated|Deadlock reached|equal to FALSE" "$out" | head -n 1 || true)"
    echo "KILLED $name ($cfg): $violation"
}

run_mutant closure-prune StarterModules.cfg
run_mutant conflict-guard StarterModules.cfg
run_mutant core-removal StarterModules.cfg
run_mutant rollback-skip StarterModules.cfg
run_mutant platform-wasm StarterModulesWasm.cfg
run_mutant state-before-commit StarterModules.cfg
run_mutant state-after-failure StarterModules.cfg
run_mutant force-add-drop StarterModules.cfg
run_mutant snaphash-add StarterModules.cfg
run_mutant tomb-remove-omit StarterModules.cfg
run_mutant stage-skip StarterModules.cfg

if [ "$failures" -ne 0 ]; then
    echo "surviving mutants: ${failures}" >&2
    exit 1
fi

echo "all ${count} mutants killed"
