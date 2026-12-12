# Resume polynomial evaluator selection on PR #2622

## Goal
Test a cheap choice between exact compiled Horner and factored Taylor before setup on held-out ordinary integer polynomials.
## Lead / hypothesis
The previous break-even sweep favors Taylor only for sufficiently large batches in the unit box. See experiments/walk-free-algebra/break-even/REPORT.md.
## Spec
experiments/walk-free-algebra/selector/PROTOCOL.md at d310b629a. Rust 1.87.0, CPython 3.12.14. Use no external compute. CPU-only, one worker at a time, 128 MiB address limit, 45 s per worker.
## State
Frozen protocol, new batch worker and driver written. No held-out timings yet. Store local evidence in /workspace/scratch/walk-free-rust-evidence/selector. No S3 admission or claim of independently certified performance.
## Next steps
Set d=experiments/walk-free-algebra/selector and out=/workspace/scratch/walk-free-rust-evidence/selector. Run python3 "$d/panel.py" generate "$out/fixtures" and pin its printed digest in "$d/FIXTURES.sha256". Test and build offline release with cargo --manifest-path crates/walk-free-algebra/Cargo.toml. Freeze and checkpoint before python3 "$d/panel.py" run "$out/fixtures" "$CARGO_TARGET_DIR/release/break_even" "$out/raw.jsonl" followed by python3 "$d/panel.py" summarize "$out/fixtures" "$out/raw.jsonl" "$out/summary.csv".
## Runs in flight
None. Freeze the manifest before launching any timed comparisons.
## Stop and success conditions
Keep all failures and reject incomplete comparisons. Check every answer, total and peak memory across all 672 workloads, report the fixed-method gaps, wrong choices and limitations. Validate the replay.
