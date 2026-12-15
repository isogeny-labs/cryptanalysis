# Pre-Registered Predictions (`PRIME-FIELD-TABLE-IC-E2E-20261214`)

Frozen before any run of the table solver on branch `research/prime-table-ic-e2e-20261214` `[pcc:unverified]`. The reference model is `problems/prime-field-split-graph-ic-cost-per-relation-linear-in-order.md`.

- **P1 (correctness):** The table solver recovers the challenge scalar on every instance of every cell at its best `n`, within the target cap `[pcc:unverified]`.
- **P2 (IC exponent):** The log-log slope of the table solver's mean total charged ops at its best `n` against `r`, across the six cells, lies in `[0.65, 0.90]` (about `0.75` expected for dense elimination, `0.67` for sparse) `[pcc:unverified]`.
- **P3 (rho exponent):** The same slope for matched rho lies in `[0.45, 0.58]` `[pcc:unverified]`.
- **P4 (no crossover, widening gap):** The table solver's ops exceed matched rho's at every cell, and the ratio at the largest cell is at least `2.0x` the ratio at the smallest `[pcc:unverified]`.
- **P5 (dense elimination is visible):** At the best `n` of the two largest cells, elimination is at least `25%` of total charged ops `[pcc:unverified]`.

## Kill criteria

- A table-solver instance that recovers a wrong scalar: report the instance and stop.
- The table solver beating matched rho at any cell: report the crossover cell, then repeat that cell on fresh independent seeds before any claim.
- A cell where the target cap is hit on more than a quarter of instances at every grid point: report that cell as not supported and exclude it from the fit with the reason.
