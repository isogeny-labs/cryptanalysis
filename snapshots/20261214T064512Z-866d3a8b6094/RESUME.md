# Resume research/s4-homogeneous-20261213 after #2835
## Goal
Sparse emission of 1643 quadratic equations with all 57 slots.
## Lead / hypothesis
Homogeneous slots split the section into independent degree layers.
## Spec
suite/research/s4_homogeneous_20261213/protocol.txt defines fixed inputs and checks.
## State
Use /tmp/T744 for reproduction and per-input counts.
## Next steps
In the research directory replay ./replay.sh once available. Use exp build and exp compute for Rust screens.
## Runs in flight
No outstanding local jobs at this checkpoint. Check PR #2840.
## Stop and success conditions
Check ideal equality and quadratic rank on all fixed cases and compare matrix sizes and construction costs. Diagnose discrepancies.
