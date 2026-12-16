# The shifted-m2 hybrid at the lab's M31 and M61 curves: measured cost, first real solves at M31, and the ratio to rho

Retrospective addendum to PR isogeny-labs/cryptanalysis#2947 (which follows up #2795), 2026-12-16. Public lab curves only (`experiments/ic-candidate-catalog/curves.yaml`: M31 lab curve `y^2 = x^3 + 2x + 14` over `p = 2^31 - 1`, prime order 2,147,505,293; M61 lab curve `y^2 = x^3 + 3` over `p = 2^61 - 1`, prime-order subgroup of order 157,632,877,033 inside a group of cofactor 14,627,932). Every number is an unverified assertion tagged `[pcc:unverified]`; no `PCC-*` id is minted; no speed or sub-rho claim is made.

## Question
What does the split-graph hybrid (PR #2795's decomposition arm with the shifted-m2 all-8 fallback) cost at the lab's M31 and M61 field sizes, per trial and per solve, against Pollard rho on the same curve?

## Measured per trial (`trial-drift bench`, 20,000 trials, one fixture, one thread)

| cell | d | us per trial | mul-eq field ops per trial (adds + muls + 10 invs) | rows in 20,000 trials |
|---|---|---:|---:|---:|
| m31 | 6 | 64.2 | 25196 | 0 |
| m31 | 7 | 99.2 | 41555 | 0 |
| m31 | 8 | 145.4 | 64066 | 0 |
| m61 | 6 | 68.3 | 25151 | 0 |
| m61 | 7 | 108.1 | 41070 | 0 |
| m61 | 8 | 154.6 | 65296 | 0 |

Zero relations in 20,000 trials at either size, as the counting model predicts: with `4d` signed base points the number of distinct signed triples is `C(4d, 3)` (`lean/YieldModel.lean`, `choose_three`, core Lean), so the yield per trial is about `C(4d, 3) / n`, i.e. `9.4e-7` at M31 with `d = 6` and `2.3e-6` with `d = 8`.

## Real solves at M31 (eight solves, every recovered logarithm asserted equal to the planted scalar)

| d | configuration | fixture | trials | rows | stopped | wall (s, 1 thread) | field ops (from bench) | ratio to rho at M31 (mul-eq; rho at 14 field ops per group op) |
|---|---|---:|---:|---:|---|---:|---:|---:|
| 6 | `t8|a1|diso|m3none` | 0 | 14,002,768 | 12 | log Q isolated | 779.6 | 3.53e+11 | 6.1e+05 |
| 6 | `t8|a1|diso|m3none` | 1 | 13,145,510 | 12 | log Q isolated | 713.7 | 3.31e+11 | 5.8e+05 |
| 6 | `w4|full|m3new` | 0 | 10,385,126 | 13 | full rank | 570.3 | 2.62e+11 | 4.6e+05 |
| 6 | `w4|full|m3new` | 1 | 7,979,955 | 13 | full rank | 434.3 | 2.01e+11 | 3.5e+05 |
| 8 | `t8|a1|diso|m3none` | 0 | 7,453,997 | 16 | log Q isolated | 948.6 | 4.78e+11 | 8.3e+05 |
| 8 | `t8|a1|diso|m3none` | 1 | 10,597,236 | 15 | log Q isolated | 1359.0 | 6.79e+11 | 1.2e+06 |
| 8 | `w4|full|m3new` | 0 | 11,451,017 | 28 | full rank | 1454.6 | 7.34e+11 | 1.3e+06 |
| 8 | `w4|full|m3new` | 1 | 7,170,157 | 17 | full rank | 913.1 | 4.59e+11 | 8.0e+05 |

Reading `[pcc:unverified]`:
- Trials to a solve land at 7.2 to 14.0 million, in the range the counting model gives (about 13–17 independent rows divided by the yield: 1.4e7 / 5.6e6 for d = 6 / 8 at 13 rows), with a between-fixture spread of about ±30 % that the two-configuration comparison at M31 cannot separate: at this size the toy-cell ordering of trial semantics (walk and stop effects of 20–30 %) is within the spread of two fixtures.
- **Ratio to rho.** At M31 rho needs about 41,069 group operations (`sqrt(pi n / 4)`), about 5.75e+05 field operations at 14 per group operation; the hybrid needs 2.0e11 to 7.3e11 field operations per solve, i.e. **3.5e5 to 1.3e6 times rho**, and 434 to 1455 s on one thread against well under a second for rho.
- **M61.** A split-graph base cannot be placed inside the target subgroup of the lab's M61 curve (a random curve point lies in it with probability 1/14,627,932, and the construction needs `2d` such points simultaneously), so no solve exists for this arm there. Even if a subgroup base existed, the counting model gives about 1.5e16 trials for 13 rows at `d = 6`, which at the measured 68 us per trial is about 32,051 years on one thread, against 351,859 group operations for rho on the subgroup.

## Decision
**Obstructed at lab sizes, as the toy cells predicted.** The decomposition arm is exact at M31 (eight of eight logs recovered), and its cost there is a factor of 3.5e5 to 1.3e6 above rho because the split-graph base is bounded by the complete-splitting probability (about `1/(d-1)!`, so `|V| <= 20` in practice) while the relation yield falls as `|V|^3 / n`. This is the measured form of the barrier-map statement that the exponent lives in the per-query oracle cost; it closes the question "does the toy hybrid scale to the lab curves" for this arm.

## What this does not say
Not a statement about other index-calculus arms (larger structured bases, precomputation regimes) at M31 or M61; not a timing claim for a production implementation (the crate is a zero-dependency reference counter; rho's wall time here is an estimate from its operation count). The counting model is a heuristic validated at toy sizes and at M31 by these eight solves, not a theorem about the walk.

## Artifacts
Crate change (in the #2947 crate): `trial-drift bench <m31|m61> <d> <n_trials> [seed]` and `trial-drift drift-one <m31|m61> <d> <n_fixtures> <n_targets> [cfg ...]`, with the registry check (generator on the curve and of the recorded order) at startup; `data/bench.jsonl`, `data/solves.jsonl` (committed; small); `lean/YieldModel.lean` (`leanprover/lean4:v4.35.0`, core only, `0 sorry`, `lean/axioms.txt`).
