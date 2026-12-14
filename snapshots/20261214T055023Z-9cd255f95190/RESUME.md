# Resume research/s4-pair-20261213 after #2825
## Goal
Give input-only quadratic presentations with complete affine quadratic span.
## Lead / hypothesis
Use additive monomial pair, pair coverage and linear interpolation and shifted grid and quartic rows.
## Spec
suite/research/s4_pair_20261213/protocol.txt defines fixed inputs and checks.
## State
Use /tmp/T740 for the fixed degree-seven search and structural certificates.
## Next steps
In the research directory replay ./verify.sh once available. Use exp build and exp compute for Rust screens.
## Runs in flight
No outstanding local jobs at this checkpoint. Check PR after #2825.
## Stop and success conditions
Check ideal equality and quadratic rank on all fixed cases and compare matrix sizes and construction costs. Diagnose discrepancies.
