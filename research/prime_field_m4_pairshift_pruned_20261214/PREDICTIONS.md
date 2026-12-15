# Pre-Registered Predictions & Kill Criteria (`PRIME-FIELD-M4-PAIRSHIFT-PRUNED-20261214`)

Frozen before any measurement of the pruned solver on branch `research/prime-m4-pruned-20261214` `[pcc:unverified]`. Reference numbers are from PR `#2890` (`20261214T1843Z-prime-m4-pairshift-r1`) and PR `#2822`.

The retention rule keeps `209` of the `360` `qq` extractions per target at `d=5` (`122` of `224` at `d=4`, `57` of `120` at `d=3`, `318` of `528` at `d=6`; counted by script from the rule in `PROTOCOL.json`, giving `141` of `180` divisions at `d=5`) `[pcc:unverified]`.

## P1 — Pruned relation solver

- **P1.1 (exactness):** The pruned solver returns exactly the exhaustive ground-truth relation set, identical to PR `#2822`'s and PR `#2890`'s, on all four cells with `0` F4 matrices `[pcc:unverified]`. A single missed tuple kills the candidate, because the retention rule is a coverage argument that exhaustive testing must confirm.
- **P1.2 (cost against PR `#2890`):** Ops per target fall by at least `1.4x` at `d=4`, `1.4x` at `d=5` (both cells) and `1.3x` at `d=3` against PR `#2890`'s unpruned pair shifts (`47,403`, `130,250`, `121,605`, `11,723` ops per target). Fixed overhead (shift stage, setup, witness checks) is why I do not predict the `1.7x` implied by the extraction counts alone `[pcc:unverified]`.
- **P1.3 (cost against the cubic-quotient baseline):** Against PR `#2822`'s solver (`7,816`, `64,575`, `396,675`, `373,906` ops per target) the pruned solver is at least `1.0x` at `d=3` (uncertain, the Stage-4 ratio there was `0.67x`), at least `2.0x` at `d=4`, and at least `4.0x` at both `d=5` cells, which re-tests the threshold PR `#2890` missed `[pcc:unverified]`.

## P2 — Coordinate-only DLP with the pruned tier

- **P2.1 (zero drift):** `ic-stage3-tiered-m2-m3-m4pairshift-pruned` recovers every target with trials and `S` identical to PR `#2822`'s tiered arm (`0.00%` drift) `[pcc:unverified]`.
- **P2.2 (field ops):** Mean field ops fall against PR `#2822`'s tiered arm by at least `3.5x` on `probe-p4099-d5` and at least `8.0x` on `probe-p16381-d6` (PR `#2890` reached `2.78x` and `6.17x`), and stay at least `1.2x` above `ic-stage3-hybrid-m2-m3shifted-samewalk` on both `[pcc:unverified]`.

## Kill criteria

- P1.1 fails on any target: report the pruning rule as unsound, name the uncovered tuple class, and stop.
- P1.3 misses `4.0x` at `d=5`: report the remaining per-division cost (the `qq` evaluation itself) as the next bottleneck with its measured share.
