#!/bin/sh
# pqbias generator driver (see ../README.md): info | gen <ALG> <N> | probe <ALG>
set -e
cd "$(dirname "$0")"
BIN=target/release/pqbias-gen-boringssl
command -v cargo >/dev/null 2>&1 || { echo "boringssl: cargo not found" >&2; exit 1; }
if [ ! -x "$BIN" ] || [ src/main.rs -nt "$BIN" ] || [ Cargo.toml -nt "$BIN" ]; then
  cargo build --release --quiet --locked >&2 || { echo "boringssl: cargo build failed" >&2; exit 1; }
fi
exec "$BIN" "$@"
