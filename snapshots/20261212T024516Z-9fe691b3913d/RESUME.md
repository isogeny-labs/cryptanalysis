# Mixed-radix interval packing

## Goal
Check exact per-lane interval reconstruction and compare the packed range with a single shared lane bound.

## Lead / hypothesis
Uniform padding uses the largest interval for every lane. Per-lane width can reduce the product of the digit ranges.

## Spec
Read experiments/walk-free-algebra/FOLLOWUP.md and INPUTS.md. Replay the 576 four-value words from the frozen prior corpus.

## State
Commit 9fe691b passed fourteen unit tests and Clippy. Prior exact replay is the completed Horner control.

## Next steps
Build the release binary and run the exact replay twice. Compare new exact outputs and filter mixed_packed rows to reproduce prior output. Summarize word widths and required 30-adic modular product powers.

## Runs in flight
No run in flight. Preserve files under /workspace/scratch/walk-free-rust-evidence/mixed.

## Stop and success conditions
Stop on any parity mismatch or malformed fixture. Success requires all lane recoveries and exact, reproducible size comparisons.
