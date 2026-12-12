# Walk-free algebra Rust controls

## Goal
Run the complete Python-to-Rust replay plus the deterministic degree, arity, product-sharing and memory extensions for PR #2622.

## Lead / hypothesis
The prior review identifies signed-shell collisions, exact CRT width, and claims about online evaluation, product circuits, and cold scratch memory. The protocol tests these components independently.

## Spec
Read experiments/walk-free-algebra/PROTOCOL.md and INPUTS.md for the fixtures, hash, work plan, and reference arithmetic. The source commit is bfca06ea9a3d4e5854d65c99cb96f36038e17da0.

## State
Rust 1.87.0 unit tests and Clippy passed. The canonical fixture hashes to 727e3f1be5cb363d4014fa1accefd332563ae0a256a3ea51531937adc8c435d6. The timed native replay has not started.

## Next steps
Use the exact build and run commands in experiments/walk-free-algebra/RESUME.md. Replay the exact output without timing and compare both files.

## Runs in flight
No process has been launched. Store the next exact output and timing data under /workspace/scratch/walk-free-rust-evidence on this executor.

## Stop and success conditions
Stop and preserve evidence on any mismatch or overflow. Completion requires replay parity, all deterministic extensions, reviewed timing samples, and a clean diff.
