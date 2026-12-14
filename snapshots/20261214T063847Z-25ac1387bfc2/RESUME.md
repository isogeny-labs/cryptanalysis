# Resume research/s4-widepair-20261213 after #2831
## Goal
Uniform width-12/13 regularity two and three-round closure.
## Lead / hypothesis
Seek degree-eight pair coverage with interpolation on the largest grid and verify ordered shifts.
## Spec
suite/research/s4_widepair_20261213/protocol.txt defines fixed inputs and checks.
## State
Use /tmp/T743 for reproduction and per-input counts.
## Next steps
In the research directory replay ./replay.sh once available. Use exp build and exp compute for Rust screens.
## Runs in flight
No outstanding local jobs at this checkpoint. Check PR #2835.
## Stop and success conditions
Check ideal equality and quadratic rank on all fixed cases and compare matrix sizes and construction costs. Diagnose discrepancies.
