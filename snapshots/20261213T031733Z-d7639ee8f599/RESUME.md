# Resume: cryptanalysis @ research/s4-grid-gap-20261212

## Goal
Prove a sharp quadratic positive-defect gap for exact quartics on cubic multiset grids and classify maximal configurations.
## Lead / hypothesis
After peeling H(d) for d in the grid, bound the remaining ordered zero fibers. Separate the repeated-root locus in characteristic two. Seek 3δ ≥ w(w−12) for every positive defect.
## Spec
suite/research/s4_grid_gap_20261212/protocol.txt frozen at 276a502fd for Rust mathematical correctness tests. No timing or arithmetic benchmark here.
## State
PR #2737 on #2734. Lean 4.35.0 checked the four counting lemmas. Initial tests at 7e9fbe5b5 over-applied the linear bound to fourth domain factors. The revised controls check all three ordered counts exactly in this case. #2734 merged at 0b27cc6bf. Pending formal registration, written proof, tests and PR update.
## Next steps
Run suite/research/s4_grid_gap_20261212/verify.sh then review the written proof and register Lean project inputs.
## Runs in flight
Rust tests only through exp build.
## Stop and success conditions
All comparisons with direct enumeration must agree. Report any counterexample and preserve it.
## Open questions
Which positive-defect classes can be solved in quartic cost?
