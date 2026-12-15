# Pre-Registered Predictions (`PRIME-FIELD-TABLE-IC-WIDE-20261214`)

Frozen before any run on branch `research/prime-table-ic-wide-20261214` `[pcc:unverified]`. The previous window (`r = 10^3` to `10^6`, PR `#2922`) gave a table exponent `0.573` and sub-range slopes rising from `0.53` to `0.62`; the derived asymptotic values are `0.67` (sparse elimination) and `0.75` (dense).

- **P1 (new capability is correct):** The baby-step giant-step order search returns the same group order as a full point count on every small field tested in the unit test (`p` up to `2^14`), and every accepted curve in the study has a prime order with `N * P = O` verified `[pcc:unverified]`.
- **P2 (all recovered):** Every instance of every cell at its best `n` recovers the scalar within the target cap `[pcc:unverified]`.
- **P3 (upper-window exponent):** The table solver's log-log slope of total ops against `r` over the cells with `k >= 22` lies in `[0.62, 0.85]` `[pcc:unverified]`.
- **P4 (rho exponent):** Matched rho's slope over all thirteen cells lies in `[0.47, 0.56]` `[pcc:unverified]`.
- **P5 (gap widens):** The table-over-rho ratio at `k = 34` is at least `1.5x` the ratio at `k = 20` `[pcc:unverified]`.
- **P6 (elimination share at the top):** At the best `n` of the `k = 34` cell, elimination is between `5%` and `25%` of total ops `[pcc:unverified]`.

## Kill criteria

- The table solver returning a wrong scalar, or the BSGS order disagreeing with a point count: report the instance and stop.
- A cell where no curve is found within `4096` attempts: report the cell and exclude it from the fit with the reason.
- The table solver beating matched rho at any cell: report the crossover cell and repeat it on independent seeds before any claim.
- If P3 fails on either side, report that the `r^(2/3)`-`r^(3/4)` model is not supported over this window and give the measured slope with its interval.
