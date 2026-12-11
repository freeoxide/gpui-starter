#!/usr/bin/env bash
set -euo pipefail

version="${TLA2TOOLS_VERSION:-1.8.0}"
jar="${TLA2TOOLS_JAR:-target/tla2tools.jar}"
workers="${TLA_WORKERS:-4}"

if [ ! -f "$jar" ]; then
    mkdir -p "$(dirname "$jar")"
    curl -fsSL "https://github.com/tlaplus/tlaplus/releases/download/v${version}/tla2tools.jar" -o "$jar"
fi

java -XX:+UseParallelGC -cp "$jar" tlc2.TLC \
    -config docs/tla/StarterModules.cfg \
    -workers "$workers" \
    docs/tla/StarterModules.tla