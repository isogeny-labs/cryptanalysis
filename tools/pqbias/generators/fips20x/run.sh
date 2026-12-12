#!/bin/sh
# pqbias generator: integritychain fips203 + fips204. See ../README.md.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
bin="$here/target/release/pqbias-gen-fips20x"
if ! command -v cargo >/dev/null 2>&1; then
    echo "fips20x generator: cargo not found" >&2
    exit 3
fi
if [ ! -x "$bin" ] || [ "$here/src/main.rs" -nt "$bin" ] || [ "$here/Cargo.toml" -nt "$bin" ]; then
    if ! (cd "$here" && cargo build --release --quiet --target-dir "$here/target" >/dev/null 2>"$here/target-build.err"); then
        echo "fips20x generator: cargo build failed: $(tail -n 1 "$here/target-build.err" 2>/dev/null)" >&2
        exit 3
    fi
    rm -f "$here/target-build.err"
fi
exec "$bin" "$@"
