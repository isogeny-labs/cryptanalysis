# Coverage-Preserving Pruning of the Signed Pair-Shift Arity-4 Solver

**Study ID:** `PRIME-FIELD-M4-PAIRSHIFT-PRUNED-20261214` · **Tracking PR:** `#2893` · **Problem Series:** `ic:prime-split-graph-secant-lane1` · **Benchmark Record:** `20261214T1920Z-prime-m4-pairshift-pruned-r1` `[pcc:unverified]`

> **Scope:** Public toy prime-field curves ($p \le 16381$) only. Every count and ratio is `[pcc:unverified]` pending independent replay. Instances, split-graphs and evaluator-only scalar streams are the frozen ones from PR `#2822` (`SEEDS.json` sha256 `18f5485c...`), reused unchanged by PR `#2890` and this study.

## 1. Question and Method

PR `#2890` replaced the cubic-quotient branches of the arity-4 solver with signed pair shifts and one same-sign `qq-horner-pseudogcd` division per shift. About `98%` of its remaining ops were those `qq` evaluations, and each 4-tuple was found from several (shifted pair, signs, remaining sign) combinations. This study keeps one covering combination per tuple type:

- **All-same-sign tuples:** any four indices contain two with equal `index mod 3`, so only shifted pairs `(a, b)` with `a mod 3 = b mod 3` are kept, for `(+,+)` with remaining `+` and for `(-,-)` with remaining `-`.
- **`(+,+,-,-)` tuples:** found by shifting their `+` pair with remaining `-`, so `(-,-)` with remaining `+` is dropped.
- **3+1 tuples with odd point `o`:** the shifted pair carries one same-sign point `s`. It is kept unless `s` is one of the two smallest indices other than `o`. Three same-sign points cannot all lie in a 2-set, so every such tuple keeps one pair.

The rule keeps `209` of `360` extractions and `141` of `180` divisions per target at $d=5$ (`122`/`224` and `85`/`112` at $d=4$, `57`/`120` and `42`/`60` at $d=3$). The exhaustive ground-truth comparison below is the soundness test `[pcc:unverified]`.

## 2. Results

Host: `AMD Ryzen Threadripper PRO 9975WX 32-Cores`, single-threaded, exact charged field-op counts `[pcc:unverified]`.

### Track A — Relation solver (exhaustive `16*C(2d,4)` ground truth)

| Cell ($p, d$) | Targets | Cubic-quotient ops/target (`#2822`) | Pair-shift ops/target (`#2890`) | **Pruned ops/target** | vs `#2822` | vs `#2890` | `qq` divisions pruned / unpruned | Extractions pruned / unpruned |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `fresh-p131-d3` | `138` | `7,816` | `11,723` | **`6,255`** | **`1.25x`** | **`1.87x`** | `42 / 60` | `57 / 120` `[pcc:unverified]` |
| `fresh-p137-d4` | `64` | `64,575` | `47,403` | **`28,113`** | **`2.30x`** | **`1.69x`** | `85 / 112` | `122 / 224` `[pcc:unverified]` |
| `fresh-p157-d5` | `32` | `396,675` | `130,250` | **`81,390`** | **`4.87x`** | **`1.60x`** | `141 / 180` | `209 / 360` `[pcc:unverified]` |
| `probe-p4099-d5` | `32` | `373,906` | `121,605` | **`75,741`** | **`4.94x`** | **`1.61x`** | `141 / 180` | `209 / 360` `[pcc:unverified]` |

All four cells return exactly the exhaustive ground-truth relation set, identical to both earlier solvers', with `0` F4 matrices. The shift stage stays at `639`, `1,191`, `1,909` and `1,903` ops per target, so the `qq` evaluations remain about `98%` of the pruned cost at $d=5$ `[pcc:unverified]`.

### Track B — Coordinate-only `eval_point(E, G, Q)` DLP

| Panel ($p, d$, targets) | Arm | Exact | Mean trials | Mean $S$ | Mean field ops |
| :--- | :--- | ---: | ---: | ---: | ---: |
| `fresh-p131-d3` (`138` exh.) | pruned / pair-shift / cubic-quotient / hybrid `m<=3` | `138/138` each | `6.38` / `6.38` / `6.38` / `7.12` | `3.4579` / `3.4579` / `3.4579` / `3.4610` | `29,325` / `42,712` / `29,833` / `15,079` `[pcc:unverified]` |
| `probe-p1009-d5` (`16`) | same | `16/16` each | `6.25` / `6.25` / `6.25` / `11.31` | `2.1912` / `2.1912` / `2.1912` / `2.1298` | `267,858` / `353,490` / `815,839` / `176,543` `[pcc:unverified]` |
| `probe-p4099-d5` (`16`) | same | `16/16` each | `13.50` / `13.50` / `13.50` / `43.19` | `1.1896` / `1.1896` / `1.1896` / `1.5815` | `1,020,837` / `1,510,460` / `4,205,486` / `625,234` `[pcc:unverified]` |
| `probe-p16381-d6` (`16`) | same | `16/16` each | `22.19` / `22.19` / `22.19` / `82.38` | `0.7032` / `0.7032` / `0.7032` / `1.1383` | `4,049,717` / `5,920,907` / `36,546,558` / `2,288,985` `[pcc:unverified]` |

Trials and $S$ are identical across the three tiered arms on every target (`0.00%` drift). Field-op reduction of the pruned arm: `1.02x`, `3.05x`, `4.12x`, `9.02x` against the cubic-quotient arm (`p = 131, 1009, 4099, 16381`) and `1.46x`, `1.32x`, `1.48x`, `1.46x` against PR `#2890`'s arm. It stays `1.94x`, `1.52x`, `1.63x`, `1.77x` above the `m<=3` hybrid. Matched Pollard $\rho$ remains far cheaper in field ops (`2,440`, `2,993`, `8,416` on the three larger panels) `[pcc:unverified]`.

## 3. Scoring Against `PREDICTIONS.md`

- **P1.1 exactness: confirmed.** No tuple was missed on any cell, so the retention rule's coverage argument held under exhaustive testing `[pcc:unverified]`.
- **P1.2 against `#2890`: confirmed.** `1.87x` (`>= 1.3x`), `1.69x` (`>= 1.4x`), `1.60x` and `1.61x` (`>= 1.4x`) `[pcc:unverified]`.
- **P1.3 against the cubic-quotient solver: confirmed.** `1.25x` at $d=3$ (`>= 1.0x`), `2.30x` at $d=4$ (`>= 2.0x`), `4.87x` and `4.94x` at $d=5$ (`>= 4.0x`), which recovers the threshold PR `#2890` missed `[pcc:unverified]`.
- **P2.1 zero drift: confirmed** `[pcc:unverified]`.
- **P2.2 field ops: confirmed.** `4.12x` at $p=4099$ (`>= 3.5x`) and `9.02x` at $p=16381$ (`>= 8.0x`), with `1.63x` and `1.77x` above the hybrid (`>= 1.2x`) `[pcc:unverified]`.

No preregistered prediction was missed. The thresholds were set before measurement from the extraction counts, with allowance for fixed overhead, and the measured gains (`1.60x`-`1.87x`) sit close to the `1.72x` that the extraction counts alone imply at $d=5$.

## 4. Conclusion and Next Step

Pruning keeps the relation set and $S$ exactly and makes the arity-4 tier `1.6x`-`1.9x` cheaper than PR `#2890`'s and up to `9.0x` cheaper than PR `#2822`'s in DLP field ops at $p=16381$. The tier still costs `1.5x`-`1.9x` the `m<=3` hybrid in field ops, so the lower $S$ is still paid for in field work, and matched Pollard $\rho$ is orders of magnitude cheaper in field ops.

Next discriminating step: the `qq` evaluation itself is about `98%` of the remaining cost. Measure how much of it is the gcd versus the Horner division and root extraction, and test whether an early inconsistency check on the two gcd inputs rejects most shifts before the gcd runs `[pcc:unverified]`. Checked `benchmarks/progress/PROGRESS.md` for the `ic:prime-split-graph-secant-lane1` series `[pcc:unverified]`.
