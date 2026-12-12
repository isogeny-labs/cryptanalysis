# Targeted integer polynomial crossover refinement

## Goal
Narrow the measured crossover bracket on the strongest two dense regimes in the held-out sweep.

## Lead / hypothesis
The dense three-variable degree-11 and four-variable degree-eight radius-one cases both favored Horner at 64 queries and Taylor at 1,024 in both seed replicates.

## Spec
See experiments/walk-free-algebra/break-even/REFINEMENT.md and PROTOCOL.md. Use the same frozen manifest SHA-256 47f1fede1aa5ef0ee1bd6e6011676aefe1024622e2575b3318033b65a68a4c1e.

## State
The broad run verified 524288 queries and completed every timing process. Raw and summary outputs are already retained. Refinement source commit decf37df5f220fcba797805ba49aed6847afb629 passed Clippy, formatting, and fourteen Rust tests. The broad summary and regenerated fixture bytes reproduced exactly.

## Next steps
Run the release break_even worker through study.py run with --refine and write new raw-refinement.jsonl. Then summarize separately and record the crossover brackets and peak-memory comparisons.

## Runs in flight
No refinement run in flight. All evidence is in /workspace/scratch/walk-free-rust-evidence/break-even.

## Stop and success conditions
Both arms match exact answers on every query and all independent timing pairs close. Keep the primary held-out and follow-up results distinct. Record the measured crossovers and exceptions.
