#!/bin/sh
# Generator contract entry point (see ../README.md): info | gen <ALG> <N> | probe <ALG>.
# Builds into ./target on first use.
set -e
cd "$(dirname "$0")"
BIN=target/release/pqbias-gen-liboqs
if [ ! -x "$BIN" ] || [ src/main.rs -nt "$BIN" ] || [ Cargo.toml -nt "$BIN" ]; then
    PATH="$PATH:/opt/homebrew/bin"  # cmake for the vendored liboqs build
    command -v cmake >/dev/null 2>&1 || { echo "liboqs: cmake not found" >&2; exit 1; }
    command -v cargo >/dev/null 2>&1 || { echo "liboqs: cargo not found" >&2; exit 1; }
    cargo build --release --quiet --locked >&2 || { echo "liboqs: cargo build failed" >&2; exit 1; }
fi
exec "$BIN" "$@"
