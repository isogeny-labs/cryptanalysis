# Product-circuit schedule follow-up

## Goal
Verify and measure a last-use value-slot allocation for the exact Rust product circuit.

## Lead / hypothesis
Full-retention evaluation kept one value per DAG node. A liveness schedule can lower transient storage without changing the arithmetic program.

## Spec
Follow experiments/walk-free-algebra/FOLLOWUP.md. Use the frozen input from INPUTS.md, both historical degree-64 families and the degree-128 extensions.

## State
Commit aedafab passed eleven unit tests and Clippy. The prior factored construction control finished and is recorded in FACTORED-RESULTS.md.

## Next steps
Build the release replay binary. Run the ordinary timed and exact-only replays. Compare both exact outputs and filter the new schedule rows to compare with the previous exact result.

## Runs in flight
No run in flight. Use /workspace/scratch/walk-free-rust-evidence/scheduled for raw output.

## Stop and success conditions
Stop on any arithmetic or replay discrepancy. Success requires every circuit output to match, new value-slot counts, timed comparisons with controls, and retained digests.
