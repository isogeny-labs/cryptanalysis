# Resume research/s4-border-20261213 after #2832
## Goal
Compute all quadratic normal forms and compare field costs.
## Lead / hypothesis
Divide quartic multiples, shift labelled pivots by ordered axes and reuse scaled tails.
## Spec
suite/research/s4_border_20261213/protocol.txt defines fixed inputs and checks.
## State
Use /tmp/T742 for reproduction and per-input counts.
## Next steps
In the research directory replay ./replay.sh once available. Use exp build and exp compute for Rust screens.
## Runs in flight
No outstanding local jobs at this checkpoint. Check PR #2834.
## Stop and success conditions
Check ideal equality and quadratic rank on all fixed cases and compare matrix sizes and construction costs. Diagnose discrepancies.
