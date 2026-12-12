# Polynomial construction follow-up

## Goal
Compare factored and scalar Hasse–Taylor table construction without changing exact residues or replay outputs.

## Lead / hypothesis
The previous Rust experiment measured 226 ms of setup on the largest fixture. Successive coefficient-axis contractions may reduce this cost.

## Spec
Read experiments/walk-free-algebra/FOLLOWUP.md and INPUTS.md. The historical fixture SHA-256 is 727e3f1be5cb363d4014fa1accefd332563ae0a256a3ea51531937adc8c435d6.

## State
The factored construction at 4a6bee5 passed ten unit tests and Clippy. No timed comparison is running.

## Next steps
Build the release replay binary on Rust 1.87.0. Run it on the frozen fixture input twice, once with paired timing output. Compare the exact output with the historical result and with the untimed output.

## Runs in flight
No run in flight. Use /workspace/scratch/walk-free-rust-evidence/factored for the new outputs.

## Stop and success conditions
Stop on any mismatch or crash. Success requires complete exact parity and a measured comparison of construction and warm evaluation.
