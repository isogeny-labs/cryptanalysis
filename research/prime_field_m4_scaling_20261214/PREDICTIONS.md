# Pre-Registered Predictions (`PRIME-FIELD-M4-SCALING-20261214`)

Frozen before any measurement of the extended cell list on branch `research/prime-m4-scaling-20261214` `[pcc:unverified]`. From the four cells already measured I expect the algebraic cost to track the number of signed tuples; these predictions test whether that holds out to `d=6`.

- **P1 (algebraic scaling):** The log-log slope of median pruned pair-shift ops per target against `d` over `d = 3..6` lies in `[4.0, 5.5]` `[pcc:unverified]`.
- **P2 (generic scaling):** The same slope for the generic pair-table reference lies in `[1.8, 2.8]` `[pcc:unverified]`.
- **P3 (flat cost per tuple):** Pruned ops per signed tuple lie in `[15, 40]` for every included cell with `d >= 4`, and their log-log slope against `d` has absolute value below `0.4`. This is the statement that the algebraic solver costs about as much per tuple as enumerating tuples would `[pcc:unverified]`.
- **P4 (gap widens):** At `d=6` the pruned-to-generic ops ratio is at least `60x` per cell (it was `39x` at `d=5`, `probe-p4099-d5`) `[pcc:unverified]`.
- **P5 (relation yield):** For cells with `p >= 1009`, unique relations per target lie within `[0.6, 1.6]` times `16 * C(2d,4) / r`. Small-prime cells are excluded because relations saturate `[pcc:unverified]`.

## Kill criteria

- Any solver failing exact bijection on an included cell: report the mismatch and stop.
- Fewer than two included cells at any `d` in `3..6`: report that the fit is not supported at that `d` rather than fitting through it.
