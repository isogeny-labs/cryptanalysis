# Signed Pair-Shift Arity-4 Solver (`m4-all16-pairshift-qq`) vs the Cubic-Quotient All-16 Solver

**Study ID:** `PRIME-FIELD-M4-PAIRSHIFT-20261214` · **Tracking PR:** `#2890` · **Problem Series:** `ic:prime-split-graph-secant-lane1` · **Benchmark Record:** `20261214T1843Z-prime-m4-pairshift-r1` `[pcc:unverified]`

> **Scope:** Public toy prime-field curves ($p \le 16381$) only. Every count and ratio below is `[pcc:unverified]` pending independent replay. Instances, curves, split-graphs and evaluator-only scalar streams are the frozen ones from PR `#2822` (`SEEDS.json` sha256 `18f5485c...`), so both arms run on identical inputs.

## 1. Question and Method

PR `#2822` covered all 16 sign patterns of a 4-term relation with `10` one-point branches (cubic-quotient `m=3` solver) and `6` pair-shift branches `[pcc:unverified]`. Its tiered DLP arm bought a lower cold group-step count $S$ at a large field-op price (`4.21M` vs `0.63M` for the `m<=3` hybrid on `probe-p4099-d5`). The hypothesis here was that the cubic quotients were the dominant cost, because the same shift trick cut `m=3` cost `24x-282x` in `#2822` Track 1.

The candidate uses no cubic quotient. Every sign pattern of four points contains an equal-sign pair $(c,d)$. The other two points carry signs $(s_a,s_b)$. Shifting the target to $R - s_a P_a - s_b P_b$, for all $\binom{2d}{2}$ pairs and all four sign choices, leaves a same-sign `m=2` problem. One shared `qq-horner-pseudogcd` division then yields both the $(+,+)$ and $(-,-)$ pairs. All $2\binom{2d}{2}$ shifted abscissa differences share one Montgomery batch inversion per target, and the signed pair table is built once with one more batch inversion. The method uses no F4 matrices `[pcc:unverified]`.

## 2. Results

Host: `AMD Ryzen Threadripper PRO 9975WX 32-Cores`, single-threaded (`RAYON_NUM_THREADS=1`), exact charged field-op counts `[pcc:unverified]`.

### Track A — Relation solver (exhaustive `16*C(2d,4)` ground truth)

| Cell ($p, d$) | Targets | Unique rels | Baseline ops/target | Pair-shift ops/target | Ratio | Shift stage ops/target | `qq` divisions/target | Non-IC MITM ref ops/target |
| :--- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `fresh-p131-d3` (`131, 3`) | `138` | `238` | `7,816` | `11,723` | **`0.67x`** | `639` | `60` | `650` `[pcc:unverified]` |
| `fresh-p137-d4` (`137, 4`) | `64` | `443` | `64,575` | `47,403` | **`1.36x`** | `1,191` | `112` | `1,240` `[pcc:unverified]` |
| `fresh-p157-d5` (`157, 5`) | `32` | `625` | `396,675` | `130,250` | **`3.05x`** | `1,909` | `180` | `2,070` `[pcc:unverified]` |
| `probe-p4099-d5` (`4099, 5`) | `32` | `37` | `373,906` | `121,605` | **`3.07x`** | `1,903` | `180` | `2,075` `[pcc:unverified]` |

All four cells return exactly the exhaustive ground-truth relation set, identical to the baseline's, with `0` F4 matrices. The MITM $m=4$ reference uses the same shifts with a pair-sum table in place of `qq`; it is a generic non-IC control and is not ranked `[pcc:unverified]`.

**Op profile.** The shift stage is `1.5%` of pair-shift ops at $d=5$ (`1,909` of `130,250`). About `98%` is the `180` `qq-horner-pseudogcd` divisions with their gcds and root extractions, roughly `710` ops per division at $d=5$ (`413` at $d=4`, `185` at $d=3$). The cubic quotients were therefore the dominant baseline cost, but removing them moves the bottleneck onto the `qq` evaluations rather than eliminating it `[pcc:unverified]`.

### Track B — Coordinate-only `eval_point(E, G, Q)` DLP

| Panel ($p, d$, targets) | Arm | Exact | Mean trials | Mean $S$ | Mean field ops |
| :--- | :--- | ---: | ---: | ---: | ---: |
| `fresh-p131-d3` (`138` exh.) | `m4pairshift` / `m4all16` / hybrid `m<=3` | `138/138` each | `6.38` / `6.38` / `7.12` | `3.4579` / `3.4579` / `3.4610` | `42,712` / `29,833` / `15,079` `[pcc:unverified]` |
| `probe-p1009-d5` (`16`) | `m4pairshift` / `m4all16` / hybrid | `16/16` each | `6.25` / `6.25` / `11.31` | `2.1912` / `2.1912` / `2.1298` | `353,490` / `815,839` / `176,543` `[pcc:unverified]` |
| `probe-p4099-d5` (`16`) | `m4pairshift` / `m4all16` / hybrid | `16/16` each | `13.50` / `13.50` / `43.19` | `1.1896` / `1.1896` / `1.5815` | `1,510,460` / `4,205,486` / `625,234` `[pcc:unverified]` |
| `probe-p16381-d6` (`16`) | `m4pairshift` / `m4all16` / hybrid | `16/16` each | `22.19` / `22.19` / `82.38` | `0.7032` / `0.7032` / `1.1383` | `5,920,907` / `36,546,558` / `2,288,985` `[pcc:unverified]` |

Walk trials and $S$ are identical to the baseline on every target (`0.00%` drift), as they must be for identical relation sets. Field-op reduction against the baseline: `0.70x` ($p=131$), `2.31x` ($p=1009$), `2.78x` ($p=4099$), `6.17x` ($p=16381$). The pair-shift arm stays `2.00x`, `2.42x` and `2.59x` above the `m<=3` hybrid on the three larger panels. Matched Pollard $\rho$ stays far cheaper in field ops (`2,440`, `2,993`, `8,416` on the three larger panels) `[pcc:unverified]`.

## 3. Scoring Against `PREDICTIONS.md`

- **P1.1 exactness: confirmed.** Candidate, baseline, MITM reference and ground truth agree on every target of all four cells `[pcc:unverified]`.
- **P1.2 cost: partly missed.** At $d=3$ the predicted non-gain held (`0.67x`). The $d=4$ gain was `1.36x` against the predicted `>= 1.5x`, and the $d=5$ gains were `3.05x` and `3.07x` against the predicted `>= 4.0x`. Both thresholds were missed. The kill criterion asked for the real driver, given above: the `qq` divisions `[pcc:unverified]`.
- **P1.3 ceiling: confirmed.** The MITM reference is `18x`-`63x` cheaper per target at every cell `[pcc:unverified]`.
- **P2.1 zero drift: confirmed.** `0.00%` $S$ and trial drift, full recovery `[pcc:unverified]`.
- **P2.2 field ops: partly missed.** The cut was `6.17x` at $p=16381$ (predicted `>= 3.0x`) but `2.78x` at $p=4099$ (missed). The `>= 1.5x` gap above the hybrid held (`2.42x`, `2.59x`) `[pcc:unverified]`.

## 4. Conclusion and Next Step

Pair shifts make arity-4 relation solving `1.4x`-`3.1x` cheaper at $d \ge 4$ and cut the tiered DLP arm's field ops by `2.3x`-`6.2x` at $d=5,6$, with relations and $S$ unchanged. They do not close the gap to the `m<=3` hybrid, which stays `2.0x`-`2.6x` cheaper, and they lose at $d=3$. The tiered arm's lower $S$ is still a group-step win paid for in field work.

Next discriminating step: cut the `qq` division count. Each 4-tuple is currently found from several (shift, sign) combinations, so a canonical choice of the equal-sign pair should let some combinations be skipped. How many is untested. The measured `710` ops per division at $d=5$ bounds what that can save `[pcc:unverified]`. Checked `benchmarks/progress/PROGRESS.md` for the `ic:prime-split-graph-secant-lane1` series `[pcc:unverified]`.
