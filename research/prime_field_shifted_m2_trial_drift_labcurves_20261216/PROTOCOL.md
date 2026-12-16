# Protocol — the shifted-m2 hybrid at the lab's M31 and M61 curves

Label: **retrospective** (written after the run; the run is one frozen execution of the committed crate, see `SEEDS.json`).

## Hypothesis
H1: the counting model of #2947 (trials ≈ rows needed / yield, yield ≈ C(4d,3)/n) predicts trials to a solve at M31 within a factor 2. H2: the hybrid's cost per solve at M31 is far above rho, and at M61 no solve exists for this arm.

## Frozen inputs
Cells: M31 lab curve at `d in {6, 8}` (two split-graph fixtures per `d`, seed rule in `SEEDS.json`, one target per fixture, planted scalar `k = 1 + ((fixture * 1000003 + 137) mod (r - 1))`); configurations `w4|full|m3new` and `t8|a1|diso|m3none` (the two trial semantics of #2947); M61 lab curve: per-trial bench only at `d in {6, 7, 8}` (20,000 trials).

## Predictions
P1: every solve recovers the planted logarithm. P2: trials at M31 lie within a factor 2 of the model (about 1.4e7 at `d = 6`, 5.6e6 at `d = 8`, for 13 rows). P3: zero relations in 20,000 bench trials at both sizes. P4: the per-solve field-operation count at M31 exceeds rho's by a factor above 1e5.

## Falsifiers
H1 fails if any M31 solve needs more than twice or less than half the modelled trials; H2 fails if a solve at M31 costs less than 100 times rho.

## Cost accounting
Counted unit: field operations (adds + muls + 10 invs) from the bench divided per trial, multiplied by the solve's trial count; wall time per solve measured on one thread. rho: `sqrt(pi n / 4)` group operations, 14 field operations each (an estimate, not a measurement).
