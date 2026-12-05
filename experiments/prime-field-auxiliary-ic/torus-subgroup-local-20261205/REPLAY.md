# Replay the finite comparison

Run from the repository checkout containing the native
`FactorBase::torus_subgroup` constructor from PR #2303. The original compiler
was Rust 1.100.1. Use a Linux CPU allowed by your process affinity. The
example uses CPU 2, as in the local run.

```sh
repo_root=$(git rev-parse --show-toplevel)
experiment="$repo_root/experiments/prime-field-auxiliary-ic/torus-subgroup-local-20261205"
replay_root=$(mktemp -d)
cpu=2

(cd "$experiment" && sha256sum -c input-source.sha256)
cargo build --locked --release --manifest-path "$experiment/Cargo.toml" \
  --target-dir "$replay_root/target"
runner="$replay_root/target/release/auxiliary-torus-local-comparison"

taskset -c "$cpu" "$runner" "$experiment/seeds.csv" "$replay_root/run-01"
taskset -c "$cpu" "$runner" "$experiment/seeds.csv" "$replay_root/replay"
(cd "$replay_root" && sha256sum -c "$experiment/replay.sha256")
python3 "$experiment/summarize.py" --input-dir "$replay_root" \
  --output "$replay_root/REPORT.md"
```

The checksums cover the deterministic fixture and signed-witness files.
The summary uses the new timing observations and keeps the original report
in the repository intact.
