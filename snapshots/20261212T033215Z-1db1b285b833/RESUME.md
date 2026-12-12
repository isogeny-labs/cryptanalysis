# Held-out integer polynomial break-even

## Goal
Locate measured break-even intervals for compiled Horner versus factored Hasse–Taylor evaluation under matched time and memory accounting.

## Lead / hypothesis
The prior dense degree-six experiment favored compiled Horner online. Larger dense tensors may favor Taylor reuse after amortizing setup.

## Spec
See experiments/walk-free-algebra/break-even/PROTOCOL.md and FIXTURES.sha256. The generator produced 64 held-out cases. The frozen manifest hash is 47f1fede1aa5ef0ee1bd6e6011676aefe1024622e2575b3318033b65a68a4c1e.

## State
Source commit 1db1b285b passed Clippy, formatting, and fourteen Rust tests. Only the fixture oracle has run. Both timing arms remain unmeasured.

## Next steps
From the checkout use Python 3.12.14 to call experiments/walk-free-algebra/break-even/study.py run with the release break_even worker, the frozen fixtures, the manifest hash, and a new raw JSONL path. Then call summarize with that directory and raw file.

## Runs in flight
No timed run in flight. Evidence will reside in /workspace/scratch/walk-free-rust-evidence/break-even.

## Stop and success conditions
Validate both evaluator outputs against exact answers on every query, retain failed and successful pairs, compare total and peak memory at four query counts, and record the measured regimes in a report.
