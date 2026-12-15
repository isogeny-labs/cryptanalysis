# Pre-Registered Predictions & Kill Criteria (`PRIME-FIELD-M4-PAIRSHIFT-20261214`)

Frozen before any measurement of the candidate on branch `research/prime-m4-prescreen-20261214` `[pcc:unverified]`. Baseline numbers are from PR `#2822` record `20261214T1640Z-prime-m4-all16-shifted-ratchet-r1`.

## P1 — Pair-shift relation solver (`m4-all16-pairshift-qq`)

- **P1.1 (exactness):** The candidate returns exactly the same signed distinct-abscissa 4-tuple set as `m4-all16-pigeonhole-horner` and the exhaustive `16*C(2d,4)` ground truth on all four cells, with `0` F4 matrices `[pcc:unverified]`. Any mismatch kills the candidate.
- **P1.2 (cost, with an expected crossover):** Charged field ops per target, including setup amortised over the cell's targets, fall by at least `1.5x` on `fresh-p137-d4`, at least `4.0x` on `fresh-p157-d5`, and at least `4.0x` on `probe-p4099-d5` against the baseline (`64,575`, `396,675`, `373,906` ops per target). On `fresh-p131-d3` (`7,816` ops per target) I expect no gain, a ratio at or below `1.0x`, because `60` shifts cost more than `12` cubic-quotient calls at `d=3` `[pcc:unverified]`.
- **P1.3 (honest ceiling):** Even the candidate stays above `mitm-pair-table-generic-reference` per target at every cell; the reference is a non-IC control and is not ranked `[pcc:unverified]`.

## P2 — Coordinate-only DLP with the pair-shift tier

- **P2.1 (zero drift):** `ic-stage3-tiered-m2-m3-m4pairshift` recovers every target (`138/138` on `fresh-p131-d3`, `16/16` on each probe) with walk trials and mean `S` identical to `ic-stage3-tiered-m2-m3-m4all16` (`0.00%` drift), because the relation sets are identical `[pcc:unverified]`.
- **P2.2 (field ops):** Mean charged field ops fall by at least `3.0x` on `probe-p4099-d5` (`4.21M` baseline) and on `probe-p16381-d6` (`36.5M` baseline), but stay at least `1.5x` above `ic-stage3-hybrid-m2-m3shifted-samewalk` on both, so the `S` gain from arity 4 is still bought with extra field work `[pcc:unverified]`.

## Kill criteria

- P1.1 fails on any target: report the candidate as incorrect and stop.
- P1.2 misses its `4.0x` thresholds at `d=5`: report that the cubic-quotient calls were not the dominant cost and name the real driver from the op profile.
