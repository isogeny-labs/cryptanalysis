# Matched exponent spacing study on draft PR #2622

## Goal
Test whether counting Horner exponent gaps pays for itself against the original metadata rule and a threshold-only alternative for ordinary integer polynomials.
## Lead / hypothesis
Two sparse unit-box shapes dominated choice loss in experiments/walk-free-algebra/selector/REPORT.md. Larger gaps might favor Taylor, or lower cutoffs alone may suffice.
## Spec
experiments/walk-free-algebra/gaps/PROTOCOL.md including pre-timing batch count correction. Use three new seeds, 66 cases and five batch sizes, one logical CPU, 128 MiB address space and 45 seconds per process, CPython 3.12.14 and Rust 1.87.0, offline release.
## State
Timing completed at 3df7634a2498ff09fd35984cd2c4774484f628d3. All 17,160 workers completed. Primary sums in ms B 1108.928, C 1015.500, G 931.109. Raw digest 9d0b66492a1da1ecea2301d30f0cc6a8a959f518391863c50ac60763278a8466 [pcc:unverified]. Frozen 66-case manifest 5fead0c1beabefb06387cf8d282044cf28b47971b2933e608b7bd2ec865b0bc9 and worker 445c550f1741ff271c9ad610ab8fd3f3481a09d11c50511204b484aa1748a96a. Five runner tests passed. First generation stopped before writing a fixture due to a list concatenation typo in the compact layout. Corrected to append a one-element list of the final corner. No change to protocol. Selector counter passed all 512 small support checks. Keep local evidence at /workspace/scratch/walk-free-rust-evidence/gaps. S3 timing series not used.
## Next steps
From the repository root d=experiments/walk-free-algebra/gaps and out=/workspace/scratch/walk-free-rust-evidence/gaps. Build with cargo build --locked --offline --release --manifest-path crates/walk-free-algebra/Cargo.toml --bin break_even. Generate with python3 "$d/fixtures.py" "$out/fixtures" "$CARGO_TARGET_DIR/release/break_even" and commit the printed manifest digest before timing. Freeze the analysis and checkpoint the source.
## Runs in flight
Completed on the current AMD EPYC 9V74 host with python3 "$d/compare.py" run "$out/fixtures" "$CARGO_TARGET_DIR/release/break_even" "$out/raw.jsonl" piped to tee "$out/run.txt". Preserve failures. Analyze with python3 "$d/compare.py" summarize "$out/fixtures" "$out/raw.jsonl" "$out/tables". Completed fresh generation into $out/regenerated. Run python3 "$d/compare.py" replay "$out/regenerated" "$CARGO_TARGET_DIR/release/break_even" "$out/replay.jsonl". Rebuild tables, run the previous selector/replay.py against its frozen 96 cases, and run the parent verify.sh. Finished. Both CSVs reproduced byte-for-byte, 3,801,930 gap replay answers and 2,926,368 previous selector answers checked. Diagnostic script and report in experiments/walk-free-algebra/gaps/. No active processes.
## Stop and success conditions
Compare both policies and the cutoff control to both fixed arms, check every result against the independent oracle, retain all failures, reproduce all fixtures and outputs and report observed total time, cost of wrong choices and peak memory. All criteria for the local goal were met. Timings are exploratory, with sensitivity to layout. The task list includes a completed entry under draft PR #2622.
