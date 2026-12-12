# Matched exponent spacing study on draft PR #2622

## Goal
Test whether counting Horner exponent gaps pays for itself against the original metadata rule and a threshold-only alternative for ordinary integer polynomials.
## Lead / hypothesis
Two sparse unit-box shapes dominated choice loss in experiments/walk-free-algebra/selector/REPORT.md. Larger gaps might favor Taylor, or lower cutoffs alone may suffice.
## Spec
experiments/walk-free-algebra/gaps/PROTOCOL.md including pre-timing batch count correction. Use three new seeds, 66 cases and five batch sizes, one logical CPU, 128 MiB address space and 45 seconds per process, CPython 3.12.14 and Rust 1.87.0, offline release.
## State
No timings yet. First generation stopped before writing a fixture due to a list concatenation typo in the compact layout. Corrected to append a one-element list of the final corner. No change to protocol. Selector counter passed all 512 small support checks. Keep local evidence at /workspace/scratch/walk-free-rust-evidence/gaps. S3 timing series not used.
## Next steps
From the repository root d=experiments/walk-free-algebra/gaps and out=/workspace/scratch/walk-free-rust-evidence/gaps. Build with cargo build --locked --offline --release --manifest-path crates/walk-free-algebra/Cargo.toml --bin break_even. Generate with python3 "$d/fixtures.py" "$out/fixtures" "$CARGO_TARGET_DIR/release/break_even" and commit the printed manifest digest before timing. Freeze the analysis and checkpoint the source.
## Runs in flight
None. Use fresh output paths. No timing until hashes are frozen.
## Stop and success conditions
Compare both policies and the cutoff control to both fixed arms, check every result against the independent oracle, retain all failures, reproduce all fixtures and outputs and report observed total time, cost of wrong choices and peak memory. Either positive or negative findings are valid.
