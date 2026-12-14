# Resume research/s4-reduce-20261213 after #2831
## Goal
Compute all quadratic normal forms and compare field costs.
## Lead / hypothesis
Coalesce pairs then schedule by grid degree with quartic pivots first.
## Spec
suite/research/s4_reduce_20261213/protocol.txt defines fixed inputs and checks.
## State
Use /tmp/T741 for reproduction and per-input counts.
## Next steps
In the research directory replay ./replay.sh once available. Use exp build and exp compute for Rust screens.
## Runs in flight
No outstanding local jobs at this checkpoint. Check PR #2832.
## Stop and success conditions
Check ideal equality and quadratic rank on all fixed cases and compare matrix sizes and construction costs. Diagnose discrepancies.
