#!/bin/sh
# Generator contract entry point (see ../README.md): info | gen <ALG> <N> | probe <ALG>.
# Builds into ./target on first use.
set -e
cd "$(dirname "$0")"
BIN=target/release/pqbias-gen-pqclean
if [ ! -x "$BIN" ] || [ src/main.rs -nt "$BIN" ] || [ Cargo.toml -nt "$BIN" ]; then
    command -v cargo >/dev/null 2>&1 || { echo "pqclean: cargo not found" >&2; exit 1; }
    cargo build --release --quiet --locked >&2 || { echo "pqclean: cargo build failed" >&2; exit 1; }
fi
exec "$BIN" "$@"
