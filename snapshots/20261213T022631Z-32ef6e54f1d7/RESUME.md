# Resume: cryptanalysis @ research/s4-grid-boundary-20261212

## Goal
Compute the exact reduced grevlex basis at maximal grid rank via an O(w^4) boundary construction and study positive defect separately. PR #2733, depends on #2730.
## Lead / hypothesis
Only four slices of the degree-w triangle can supply minimal heads. For a diagonal, replace B by u-T using TB=r and cancel an exact factor r before quartic reduction. This holds over the polynomial ring without requiring a nonzero field value.
## Spec
suite/research/s4_grid_boundary_20261212/protocol.txt at ee11b2d35, fixed Rust baseline c0b929087. All 18 old and 20 held-out inputs frozen in inputs.sha256. No random data.
## State
Boundary prototype implemented. All three tests pass at 32ef6e54f. The first compile needed the original ten branch-choice replay because an imported helper was unused. No panel results yet. Tests cover all 15 possible leading monomials, small characteristic algebra and scalar comparison on the maximal cases.
## Next steps
Run suite/research/s4_grid_boundary_20261212/verify.sh --test, then --record under tools/benchrec.py. Replay with verify.sh without flags once results.tsv and stages.tsv exist. Review counts and write the proof before submitting the maximal case.
## Runs in flight
Launching the 38-input panel via verify.sh --record with exp build and exp compute. Its benchmark path is recorded in suite/target/boundary/record-name.
## Stop and success conditions
Require exact coefficients and full stage replay. Report every regression on both panels and separate the maximal specialization from any general claim.
## Open questions
Can the generator recurrence for arbitrary rank be applied in blocks below w^5?
