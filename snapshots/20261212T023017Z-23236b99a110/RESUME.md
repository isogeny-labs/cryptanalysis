# Walk-free algebra Rust controls

## Goal
Run the complete Python-to-Rust replay plus the deterministic degree, arity, product-sharing and memory extensions for PR #2622.

## Lead / hypothesis
The prior review identifies signed-shell collisions, exact CRT width, and claims about online evaluation, product circuits, and cold scratch memory. The protocol tests these components independently.

## Spec
Read experiments/walk-free-algebra/PROTOCOL.md and INPUTS.md for the fixtures, hash, work plan, and reference arithmetic. The source commit is bfca06ea9a3d4e5854d65c99cb96f36038e17da0.

## State
Rust 1.87.0 unit tests and Clippy passed. The canonical fixture hashes to 727e3f1be5cb363d4014fa1accefd332563ae0a256a3ea51531937adc8c435d6. All native and Python exact tests and replays passed. See experiments/walk-free-algebra/REPORT.md for measured outcomes and artifact hashes.

## Next steps
Review PR #2622. The exact replay commands remain in experiments/walk-free-algebra/RESUME.md. S3 publication was unavailable on the executor.

## Runs in flight
No live runs remain. Raw results are in /workspace/scratch/walk-free-rust-evidence on this executor.

## Stop and success conditions
Stop and preserve evidence on any mismatch or overflow. Completion requires replay parity, all deterministic extensions, reviewed timing samples, and a clean diff.
