# Compiled Horner baseline follow-up

## Goal
Test gap-aware multivariate Horner evaluation against exact monomial evaluation and Taylor tables.

## Lead / hypothesis
Factored construction reduced setup substantially, while warm Taylor remained near the existing direct baseline on the largest grid. A stronger direct evaluator may change that comparison.

## Spec
Use experiments/walk-free-algebra/FOLLOWUP.md and INPUTS.md. The Horner goal replays the historical corpora, nine original dense cases, and two frozen sparse cases.

## State
Commit a6b077e passed twelve Rust unit tests and Clippy. The preceding exact schedule output and raw timing digests are in SCHEDULE-RESULTS.md.

## Next steps
Build the release replay binary. Run a timed and untimed replay and compare exact outputs. Remove only horner_sparse records to compare to the prior exact output.

## Runs in flight
No run in flight. Write raw output to /workspace/scratch/walk-free-rust-evidence/horner.

## Stop and success conditions
Stop on any discrepancy. Success requires exact parity, full dense and sparse paired comparisons, and a recorded replay digest.
