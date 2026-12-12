# Resume the Rust algebra study

The draft PR is #2622 on `codex/walk-free-algebra-rust-20261212`. The objective is to replay the previous synthetic study and extend its coverage, exact evaluation, implicit circuits, and batch memory controls. The protocol and input manifest in this directory define the frozen cases. The source entry point is `crates/walk-free-algebra/src/bin/replay.rs`.

Build with Rust 1.87.0. From the repository root:

```sh
python3 experiments/walk-free-algebra/python/export_fixtures.py /tmp/walk-free-fixtures.tsv
cargo test --offline --manifest-path crates/walk-free-algebra/Cargo.toml --all-targets
cargo run --locked --offline --release --manifest-path crates/walk-free-algebra/Cargo.toml --bin replay -- /tmp/walk-free-fixtures.tsv /tmp/walk-free-exact.tsv /tmp/walk-free-timings.tsv
```

Run again without the timing argument and compare the two exact files. The report records raw-file hashes and the path used to preserve them. At the source checkpoint no full native replay has been started. Terminate a run on any mismatch or overflow and save that output. Success requires Python parity, the complete deterministic extension, and clean native checks.
