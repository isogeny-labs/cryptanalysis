# Pre-Registered Predictions (`PRIME-FIELD-BASE-RELATIONS-20261214`)

Frozen before any measurement on branch `research/prime-base-relations-20261214` `[pcc:unverified]`.

- **P1 (Abel relation):** In every one of the `12` cells the sum of all `2d` base points `(x_i, h(x_i))` equals the identity, which is the relation from the divisor of `y - h(x)` `[pcc:unverified]`.
- **P2 (no structured excess):** Pooled over all cells and all sizes `k < 2d`, the observed number of identity-summing signed subset pairs divided by the expected number `2^(k-1) * C(2d, k) / r` lies in `[0.8, 1.25]`, so there is no relation excess beyond Abel `[pcc:unverified]`.
- **P3 (no excess at large `k`):** The pooled observed-over-expected ratio for `k` in `{2d-2, 2d-1}` also lies in `[0.5, 2.0]` (wide, because the counts are small). This checks the sizes closest to the Abel relation, where a function with a few zeros removed would show up `[pcc:unverified]`.

## Kill criteria

- If P2 fails, report the size `k` and the cells carrying the excess and test whether the excess is reproduced across independent graphs of the same `(p, d)`.
- If P1 fails in any cell, report the degree and sign convention of the failing cell before drawing any conclusion.
