#!/bin/sh
set -eu
cd "$(dirname "$0")"
command -v cargo >/dev/null || { echo "cargo not found" >&2; exit 1; }
B=target/release/pqbias-gen-rust
[ -x "$B" ] && [ "$B" -nt src/main.rs ] || cargo build --release --quiet >&2
exec "$B" "$@"
