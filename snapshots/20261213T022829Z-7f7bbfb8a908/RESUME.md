# Resume: cryptanalysis @ research/s4-grid-boundary-20261212

## Goal
Compute the exact reduced grevlex basis at maximal grid rank via an O(w^4) boundary construction and study positive defect separately. PR #2733, depends on #2730.
## Lead / hypothesis
Only four slices of the degree-w triangle can supply minimal heads. For a diagonal, replace B by u-T using TB=r and cancel an exact factor r before quartic reduction. This holds over the polynomial ring without requiring a nonzero field value.
## Spec
suite/research/s4_grid_boundary_20261212/protocol.txt at ee11b2d35, fixed Rust baseline c0b929087. All 18 old and 20 held-out inputs frozen in inputs.sha256. No random data.
## State
Results recorded at a2e5d91bb. All 38 exact comparisons agree. Maximal width 20 improves from 4358999 to 2643742. The 24 non-maximal cases tie by construction.
## Next steps
Replay suite/research/s4_grid_boundary_20261212/verify.sh. Check Lean corpus, proof map and benchmark integrity, then finalize PR #2733.
## Runs in flight
Replaying tests and measurements through exp build and exp compute. No new measurements to record.
## Stop and success conditions
Require exact replay and written proof for every maximal quartic. At positive defect the algorithm is unchanged.
## Open questions
Can block displacement and two-stage recovery give sub-w^5 complexity at arbitrary defect?
