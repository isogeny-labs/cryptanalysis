# Targeted integer polynomial crossover refinement

## Goal
Narrow the measured crossover bracket on the strongest two dense regimes in the held-out sweep.

## Lead / hypothesis
The dense three-variable degree-11 and four-variable degree-eight radius-one cases both favored Horner at 64 queries and Taylor at 1,024 in both seed replicates.

## Spec
See experiments/walk-free-algebra/break-even/REFINEMENT.md and PROTOCOL.md. Use the same frozen manifest SHA-256 47f1fede1aa5ef0ee1bd6e6011676aefe1024622e2575b3318033b65a68a4c1e.

## State
The broad run verified 524288 queries and completed every timing process. The fresh refinement resolved both seed replicates: three variables have a clear 64-to-96 query bracket and four variables an 80-to-112 bracket. Both summaries and the regenerated fixture bytes reproduced exactly. Clippy, formatting, and fourteen Rust tests passed. Report and evidence digests are in experiments/walk-free-algebra/break-even/REPORT.md.

## Next steps
The experiment is complete. Use the report commands to replay it, and compare artifacts to the recorded digests.

## Runs in flight
No runs remain in flight. All evidence is in /workspace/scratch/walk-free-rust-evidence/break-even.

## Stop and success conditions
Both arms match exact answers on every query and all independent timing pairs close. Keep the primary held-out and follow-up results distinct. Record the measured crossovers and exceptions.
