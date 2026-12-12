# Resume polynomial evaluator selection on PR #2622

## Goal
Test a cheap choice between exact compiled Horner and factored Taylor before setup on held-out ordinary integer polynomials.
## Lead / hypothesis
The previous break-even sweep favors Taylor only for sufficiently large batches in the unit box. See experiments/walk-free-algebra/break-even/REPORT.md.
## Spec
experiments/walk-free-algebra/selector/PROTOCOL.md at d310b629a. Rust 1.87.0, CPython 3.12.14. Use no external compute. CPU-only, one worker at a time, 128 MiB address limit, 45 s per worker.
## State
Frozen revision 2a8048901a1bcdaef8ca899081341faf699e550b, worker 0d771980b8f78e096097245805ef7e543785954ac38810e09895affcce7637ff, manifest in selector/FIXTURES.sha256. Rust and analysis unit tests passed. All 14,784 workers returned success. Raw SHA-256 bca48770d2f0a6e6cb4bcd1d28d9fc6cb03eacb471fc0a9b02767585efdd6bb5. Sums in ms for selector, Horner and Taylor are 2788.927, 4254.169 and 6346.844 with 40 median misses [pcc:unverified]. Store local evidence in /workspace/scratch/walk-free-rust-evidence/selector. No S3 admission or claim of independently certified performance.
## Next steps
Set d=experiments/walk-free-algebra/selector and out=/workspace/scratch/walk-free-rust-evidence/selector. Run python3 "$d/panel.py" generate "$out/fixtures" and pin its printed digest in "$d/FIXTURES.sha256". Test and build offline release with cargo --manifest-path crates/walk-free-algebra/Cargo.toml. Freeze and checkpoint before python3 "$d/panel.py" run "$out/fixtures" "$CARGO_TARGET_DIR/release/break_even" "$out/raw.jsonl" followed by python3 "$d/panel.py" summarize "$out/fixtures" "$out/raw.jsonl" "$out/summary.csv".
## Runs in flight
Full timing and replay finished on this AMD EPYC 9V74 executor, CPU 0. Keep raw.jsonl and run.txt. Do not overwrite the timing data. Completed verification with a second fixture set at "$out/replayed" and run python3 "$d/replay.py" "$out/replayed" "$CARGO_TARGET_DIR/release/break_even" "$out/replayed.tsv". Compare both analysis tables from raw.jsonl. Run selector tests with POLYNOMIAL_WORKER set and check the parent's verify.sh before reporting.
## Stop and success conditions
Keep all failures and reject incomplete comparisons. Check every answer, total and peak memory across all 672 workloads, report the fixed-method gaps, wrong choices and limitations. Replay complete. The 2,926,368 outputs were checked, no routing differences, both CSV files regenerated identically. Negative checks detected canceling errors. Local exploratory CPU observations and commands in experiments/walk-free-algebra/selector/REPORT.md. Shared task-list conflict with main resolved, no changes to main-only files. Draft PR #2622 remains a draft.
