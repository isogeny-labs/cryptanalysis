#!/usr/bin/env bash
# Build and verify the deterministic experiment without depending on old raw files.
set -euo pipefail

if [[ $# -gt 1 ]]; then
    echo "usage: bash verify.sh [output-parent]" >&2
    exit 2
fi

experiment="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
root="$(cd -- "$experiment/../.." && pwd)"
manifest="$root/crates/walk-free-algebra/Cargo.toml"
output_parent="${1:-${TMPDIR:-/tmp}}"
mkdir -p -- "$output_parent"
run_dir="$(mktemp -d -- "$output_parent/walk-free-replay.XXXXXXXX")"
run_dir="$(cd -- "$run_dir" && pwd)"
printf 'Replay artifacts: %s\n' "$run_dir"

export PYTHONDONTWRITEBYTECODE=1
export CARGO_TARGET_DIR="$run_dir/target"
python3 --version
rustc --version
python3 -m unittest discover -v -s "$experiment/python"
python3 "$experiment/python/export_fixtures.py" "$run_dir/fixtures.tsv"
(cd -- "$run_dir" && sha256sum --check --ignore-missing "$experiment/REPLAY.sha256")

cargo fmt --manifest-path "$manifest" --check
cargo clippy --locked --offline --manifest-path "$manifest" --all-targets -- -D warnings
cargo test --locked --offline --manifest-path "$manifest" --all-targets
cargo test --locked --offline --manifest-path "$manifest" --doc
cargo build --locked --offline --release --manifest-path "$manifest" --bin replay
"$CARGO_TARGET_DIR/release/replay" "$run_dir/fixtures.tsv" "$run_dir/exact.tsv"
"$CARGO_TARGET_DIR/release/replay" "$run_dir/fixtures.tsv" "$run_dir/exact-replay.tsv"
cmp "$run_dir/exact.tsv" "$run_dir/exact-replay.tsv"
(cd -- "$run_dir" && sha256sum --check "$experiment/REPLAY.sha256")
